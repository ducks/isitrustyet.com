import { chromium } from 'playwright';
import { spawn } from 'node:child_process';
import { mkdir, writeFile } from 'node:fs/promises';
import assert from 'node:assert/strict';
const base = process.env.TEST_BASE_URL || 'http://127.0.0.1:3091';
const server = process.env.TEST_BASE_URL ? null : spawn('target/debug/observatory', [], {
  env: {...process.env, OBSERVATORY_BIND:'127.0.0.1:3091', OBSERVATORY_BASE_URL:base}, stdio:['ignore','pipe','pipe']
});
let serverLog=''; server?.stderr.on('data', d => serverLog+=d);server?.stdout.on('data',d=>serverLog+=d);
let browser;
try {
  for(let i=0;i<80;i++) {
    if(server && server.exitCode !== null) throw new Error(`Server exited: ${serverLog}`);
    try { if((await fetch(base+'/healthz')).ok) break; } catch {}
    await new Promise(r=>setTimeout(r,100));
  }
  browser=await chromium.launch({headless:true,executablePath:process.env.BROWSER_EXECUTABLE || undefined});
  await mkdir('artifacts/screenshots',{recursive:true});
  const page=await browser.newPage({viewport:{width:1440,height:1050}});
  const errors=[];page.on('pageerror',e=>errors.push(e.message));
  page.on('console',m=>{if(m.type()==='error') errors.push(m.text());});
  await page.goto(base);
  assert.equal(await page.locator('html').getAttribute('data-theme'),'dark');
  await page.screenshot({caret:"initial",path:'artifacts/screenshots/home-dark.png',fullPage:true});
  await page.locator('#theme-toggle').click();await page.reload();
  assert.equal(await page.locator('html').getAttribute('data-theme'),'light');
  await page.screenshot({caret:"initial",path:'artifacts/screenshots/home-light.png',fullPage:true});
  await page.locator('#theme-toggle').click();
  await page.goto(base+'/migrations');
  const original=await page.locator('.record').count();assert.ok(original>0);
  await page.evaluate(()=>{window.filterProof='same-document';});
  await page.locator('#organization').selectOption('discord');
  await page.waitForURL('**organization=discord**');
  await page.waitForFunction(()=>document.querySelectorAll('.record').length===1);
  assert.equal(await page.evaluate(()=>window.filterProof),'same-document');
  assert.equal(await page.locator('.record h3').innerText(),'Read States service ↗');
  await page.screenshot({caret:"initial",path:'artifacts/screenshots/directory-filtered.png',fullPage:true});
  await page.goBack();await page.waitForFunction(n=>document.querySelectorAll('.record').length===n,original);
  await page.goto(base+'/migrations/discord-read-states');
  await page.screenshot({caret:"initial",path:'artifacts/screenshots/profile-dark.png',fullPage:true});
  const dataset=await (await fetch(base+'/api/v1/migrations')).json();
  for(const record of dataset.migrations) {
    const response=await page.goto(base+'/migrations/'+record.slug);assert.equal(response.status(),200);
    assert.equal(await page.locator('h1').innerText(),record.project);
    assert.ok(await page.locator('.sources li').count()>0);
  }
  for(const viewport of [{width:390,height:844},{width:1440,height:1050}]){
    await page.setViewportSize(viewport);
    for(const path of ['/','/community','/migrations','/analytics','/timeline','/migrations/shopify-storefront']){
      await page.goto(base+path);
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),`overflow ${path} at ${viewport.width}`);
      assert.equal(await page.locator('h1').count(),1);
      if(viewport.width===390) await page.screenshot({caret:"initial",path:`artifacts/screenshots/mobile-${path.replaceAll('/','-')||'home'}.png`,fullPage:true});
    }
  }
  await page.goto(base+'/timeline?ai=%3Cscript%3Ealert(1)%3C%2Fscript%3E');
  assert.equal(await page.locator('main script').count(),0);
  const plain=await browser.newContext({javaScriptEnabled:false});const nojs=await plain.newPage();
  await nojs.goto(base+'/migrations');await nojs.locator('#organization').selectOption('discord');await nojs.locator('button[type=submit]').click();
  await nojs.waitForURL('**organization=discord**');assert.equal(await nojs.locator('.record').count(),1);
  await plain.close();
  assert.deepEqual(errors,[]);
  console.log(`PASS: ${dataset.migrations.length} profiles, HTMX/history, no-JS forms, themes, mobile layouts, screenshots`);
} finally {
  await browser?.close();
  if(server && server.exitCode===null){server.kill('SIGTERM');await new Promise(resolve=>server.once('exit',resolve));}
  await writeFile('artifacts/browser-server.log',serverLog).catch(()=>{});
}
