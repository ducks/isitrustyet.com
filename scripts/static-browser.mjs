import { chromium } from 'playwright';
import { spawn,execFileSync } from 'node:child_process';
import { mkdtemp,rm,mkdir } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import assert from 'node:assert/strict';
const temp=await mkdtemp(join(tmpdir(),'isitrustyet-static-'));
const base='http://127.0.0.1:3092/observatory';
let server,browser;
try{
  execFileSync('target/debug/maintain',['build-site','--out',join(temp,'observatory')],{env:{...process.env,OBSERVATORY_BASE_URL:base},stdio:'inherit'});
  server=spawn('python3',['-m','http.server','3092','--bind','127.0.0.1','--directory',temp],{stdio:'ignore'});
  for(let i=0;i<60;i++){try{if((await fetch(base+'/')).ok)break;}catch{}await new Promise(r=>setTimeout(r,100));}
  browser=await chromium.launch({executablePath:process.env.BROWSER_EXECUTABLE||undefined});
  const page=await browser.newPage({viewport:{width:1440,height:1000}});const errors=[];page.on('pageerror',e=>errors.push(e.message));
  await page.goto(base+'/migrations/?organization=discord');
  await page.waitForFunction(()=>document.querySelectorAll('.record:not([hidden])').length===1);
  assert.ok((await page.locator('.record:not([hidden]) h3').innerText()).includes('Read States'));
  await page.locator('#organization').selectOption('');await page.locator('#language').selectOption('Go');
  await page.waitForFunction(()=>document.querySelectorAll('.record:not([hidden])').length>1);
  assert.ok(page.url().includes('language=Go'));
  await page.locator('#q').fill('impossible-query-98765');await page.locator('button[type=submit]').click();
  assert.equal(await page.locator('.record:not([hidden])').count(),0);
  await page.goBack();await page.waitForFunction(()=>document.querySelectorAll('.record:not([hidden])').length>1);
  await page.goto(base+'/timeline/?ai=Confirmed%20agent-assisted');
  await page.waitForFunction(()=>document.querySelector('.record[hidden]'));
  const data=await(await fetch(base+'/api/v1/migrations.json')).json();
  assert.equal(await page.locator('.record:not([hidden])').count(),data.migrations.filter(r=>r.ai==='Confirmed agent-assisted').length);
  for(const path of ['/','/community/','/migrations/','/analytics/','/timeline/','/data/','/methodology/','/languages/cpp/','/organizations/shopify/']){
    const response=await page.goto(base+path);assert.equal(response.status(),200,path);
    for(const link of await page.locator('a[href]').evaluateAll(els=>els.map(e=>e.href))){
      const u=new URL(link);if(u.origin!==new URL(base).origin || u.hash)continue;
      assert.ok((await fetch(link)).ok,link);
    }
  }
  await mkdir('artifacts/screenshots',{recursive:true});await page.goto(base+'/');
  await page.screenshot({caret:'initial',path:'artifacts/screenshots/pages-desktop.png',fullPage:true});
  await page.setViewportSize({width:390,height:844});await page.goto(base+'/migrations/?organization=discord');
  await page.waitForFunction(()=>document.querySelectorAll('.record:not([hidden])').length===1);
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  await page.screenshot({caret:'initial',path:'artifacts/screenshots/pages-mobile.png',fullPage:true});
  const plain=await browser.newContext({javaScriptEnabled:false});const p=await plain.newPage();await p.goto(base+'/migrations/');assert.equal(await p.locator('.record').count(),data.migrations.length);await plain.close();
  assert.deepEqual(errors,[]);console.log('PASS: static export, subpath assets/links, shared filters, history, timeline, downloads, no-JS readability');
}finally{await browser?.close();if(server&&server.exitCode===null){server.kill('SIGTERM');await new Promise(r=>server.once('exit',r));}await rm(temp,{recursive:true,force:true});}
