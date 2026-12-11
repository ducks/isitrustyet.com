// Static-host enhancement only. Axum uses the ordinary GET form + HTMX instead.
(async () => {
  const form = document.querySelector('.directory form');
  const timeline = /\/timeline\/?$/.test(location.pathname);
  if (!form && !timeline) return;
  const root = document.querySelector('meta[name="site-root"]').content;
  let records;
  try {
    const response = await fetch(`${root}/data/migrations.json`);
    if (!response.ok) throw new Error('Dataset unavailable');
    records = (await response.json()).migrations;
  } catch (_) {
    const note=document.createElement('p');note.role='status';note.textContent='Filters are unavailable. All records are shown; please reload to retry.';
    document.querySelector('main').prepend(note); return;
  }
  const bySlug = new Map(records.map(r => [r.slug,r]));
  const cards = [...document.querySelectorAll('.record')];
  const fields=['q','organization','language','year','status','scope','ai','industry','verification'];
  const eq=(a,b)=>!a || a.toLowerCase()===b.toLowerCase();
  const matches=(r,p)=>{
    const get=k=>p.get(k)||'';
    return (!get('q') || `${r.project} ${r.organization} ${r.description} ${r.rationale}`.toLowerCase().includes(get('q').toLowerCase()))
      && eq(get('organization'),r.organization_slug)
      && (!get('language') || r.original_languages.some(l=>eq(get('language'),l)))
      && eq(get('year'),r.announced==='unknown'?'Unknown':r.announced.slice(0,4))
      && ['status','scope','ai','industry'].every(k=>eq(get(k),r[k]))
      && (!get('verification') || r.verification.some(v=>eq(get('verification'),v)));
  };
  const empty=document.createElement('p');empty.textContent='No matching records. Try fewer filters.';empty.hidden=true;
  (document.querySelector('#results')||document.querySelector('main')).append(empty);
  const apply=()=>{
    const p=new URLSearchParams(location.search);let count=0;
    for(const card of cards){const r=bySlug.get(card.dataset.slug);const show=r && matches(r,p);card.hidden=!show;if(show)count++;}
    empty.hidden=count>0;
    const label=document.querySelector('.result-count');if(label)label.textContent=`${count} matching migrations`;
    if(form)for(const field of fields){form.elements[field].value=p.get(field)||'';}
    if(timeline){
      for(const heading of document.querySelectorAll('.year')){
        let el=heading.nextElementSibling,visible=false;
        while(el && !el.classList.contains('year')){if(el.querySelector('.record:not([hidden])'))visible=true;el=el.nextElementSibling;}
        heading.hidden=!visible;
      }
      const summary=document.querySelector('#timeline-count');if(summary)summary.textContent=`${count} records · ${p.get('ai')||'All AI classifications'}`;
    }
  };
  if(form){
    const submit=e=>{e.preventDefault();const p=new URLSearchParams(new FormData(form));for(const [k,v]of [...p])if(!v)p.delete(k);const next=location.pathname+(p.size?'?'+p:'');if(next!==location.pathname+location.search)history.pushState({},'',next);apply();};
    form.addEventListener('submit',submit);form.addEventListener('change',submit);
  }
  addEventListener('popstate',apply);apply();
})();
