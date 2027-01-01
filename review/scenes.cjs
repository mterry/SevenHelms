// Plays songs in a built page and reports what a player would read and see: node review/scenes.cjs <dist> <scenes.json> <picture prefix>
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path');
const [dist, scenes, out] = process.argv.slice(2), TYPES = { '.html': 'text/html', '.json': 'application/json', '.wasm': 'application/wasm' };
(async () => {
  const server = http.createServer((q, r) => {
    const f = path.join(dist, q.url === '/' ? 'index.html' : path.basename(q.url));
    if (!fs.existsSync(f)) return r.writeHead(404).end();
    r.writeHead(200, { 'content-type': TYPES[path.extname(f)] }).end(fs.readFileSync(f));
  }).listen(0);
  const browser = await chromium.launch();
  const done = await Promise.all(JSON.parse(fs.readFileSync(scenes)).map(async ({ steps }, i) => {
    const page = await (await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 2 })).newPage(), wrong = [], lines = [];
    page.on('pageerror', e => wrong.push(e.message));
    await page.addInitScript(() => { crypto.getRandomValues = a => a.fill(7); Date.now = () => 0; Math.random = () => 0 });
    await page.goto(`http://localhost:${server.address().port}/`);
    await page.waitForSelector('#faces button');
    for (const s of steps) {
      if (s) {
        const [face, song] = s;
        if (face) { const b = page.locator(`#faces [data-id="${face}"]`); if (!await b.count()) { lines.push({ song, gone: true }); continue } await b.click() }
        await page.fill('#song', song); await page.click('#sing');
      } else await page.click('#rest');
      const said = await page.$eval('#told p:last-child', p => { p = p.cloneNode(true); p.querySelectorAll('i,em,code,.song').forEach(x => x.remove()); return p.textContent.trim() });
      lines.push({ song: s ? s[1] : null, said });
    }
    await page.evaluate(() => scrollTo(0, 0));
    await page.locator('#scene').screenshot({ path: `${out}-${i}.jpg`, type: 'jpeg', quality: 80 });
    if (wrong.length) throw Error(wrong.join('; '));
    return { lines, here: await page.$$eval('#faces button', b => b.map(x => x.textContent)) };
  }));
  console.log(JSON.stringify(done));
  await browser.close(); server.close();
})().catch(e => { console.error(e); process.exit(1) });
