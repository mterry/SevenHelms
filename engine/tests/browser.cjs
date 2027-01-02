// Plays the page in a real browser. Run web/build.sh first, then: node tests/browser.cjs
const { chromium } = require('playwright'), http = require('http'), fs = require('fs'), path = require('path'), { execFileSync } = require('child_process'), assert = require('assert');
const dist = path.join(__dirname, '../web/dist'), TYPES = { '.html': 'text/html', '.json': 'application/json', '.wasm': 'application/wasm' };
const told = JSON.parse(fs.readFileSync(path.join(__dirname, '../rooms/throne.json'))).telling;
const PLAY = [[3, 'le lom mu peal mu'], [5, 'le lom mu leip pu'], null, [2, 'lo peal tu'], [2, 'pu pu'], [2, 'le lom mu leal pu'], null, [2, 'lo mom pu']];
(async () => {
  const server = http.createServer((q, r) => {
    const f = path.join(dist, q.url === '/' ? 'index.html' : path.basename(q.url));
    if (!fs.existsSync(f)) return r.writeHead(404).end();
    r.writeHead(200, { 'content-type': TYPES[path.extname(f)] }).end(fs.readFileSync(f));
  }).listen(0);
  const browser = await chromium.launch(), page = await browser.newPage({ viewport: { width: 390, height: 844 } }), wrong = [];
  page.on('pageerror', e => wrong.push(e.message));
  // a known key, so that the native engine can make the same world
  await page.addInitScript(() => { crypto.getRandomValues = a => a.fill(7); Date.now = () => 0; let n = 1; Math.random = () => (n = n * 16807 % 2147483647) / 2147483647 });
  await page.goto(`http://localhost:${server.address().port}/#throne`);
  await page.waitForSelector('#faces button');
  const state = () => page.evaluate(() => document.getElementById('state').textContent);
  const last = () => page.evaluate(() => document.querySelector('#told p:last-child').textContent);
  for (const p of PLAY) {
    if (!p) { await page.click('#rest'); continue }
    const face = page.locator(`#faces [data-id="${p[0]}"]`);
    if (await face.count()) await face.click();
    await page.fill('#song', p[1]);
    await page.click('#sing');
  }
  assert.ok((await last()).endsWith(told.left));
  const here = await state();
  const native = execFileSync('cargo', ['run', '-q', '--release', '--example', 'replay', '--', ...PLAY.map(p => p ? p.join(':') : 'rest')], { cwd: path.join(__dirname, '..') }).toString().trim();
  assert.strictEqual(here, native, 'the browser and the native engine came to different worlds');
  assert.match(await page.evaluate(() => document.getElementById('made').textContent), /a stone: leip/);
  await page.evaluate(() => document.getElementById('check').click());
  assert.match(await page.evaluate(() => document.getElementById('said').textContent), /came to the same world/);
  await page.reload();
  await page.waitForSelector('#faces button');
  assert.strictEqual(await state(), here, 'reloading lost something');
  // a room that was begun keeps the laws it was founded with, even when the file changes
  await page.route('**/throne.json', async r => { const j = await (await r.fetch()).json(); j.laws = j.laws.slice(0, 1); await r.fulfill({ json: j }) });
  await page.reload();
  await page.waitForSelector('#faces button');
  assert.strictEqual(await state(), here);
  assert.ok(await page.evaluate(() => document.querySelectorAll('#laws li').length) > 1, 'the page shows laws this room was not founded with');
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'the page is wider than a phone');
  // running out of breath is told as that, and not as turning into water
  await page.fill('#song', 'lo pe la pu');
  await page.click('#sing');
  assert.ok((await last()).endsWith(told['my breath'][0]));
  // a room from another engine is set aside, and the page says so
  await page.evaluate(() => { const k = 'seven-helms-throne-1', s = JSON.parse(localStorage.getItem(k)); s.log = '00000006' + 'x'; localStorage.setItem(k, JSON.stringify(s)) });
  await page.reload();
  await page.waitForSelector('#faces button');
  assert.match(await page.evaluate(() => document.getElementById('told').textContent), /set aside/);
  // inside a song: what the page shows before anything is sung is exactly what singing it then does, also for songs made up by chance
  const inside = () => page.locator('#inside').innerText(), world = async () => (await inside()).match(/world (?:would be|is now) ([0-9a-f]{16})/)[1];
  await page.unroute('**/throne.json');
  await page.reload();
  await page.waitForSelector('#faces button');
  const fresh = () => page.evaluate(() => { for (const _ of [0, 1]) document.getElementById('again').click() });
  await fresh();
  await page.click('#watch');
  for (let i = 0; i < 15; i++) {
    if (i === 3) await page.click('[data-go="case-1"]');      // three in the throne room, with its laws, and the rest in the dark
    const before = await state();
    await page.click('[data-wild]');
    const song = (await page.inputValue('#song')).trim(), foretold = await world(), came = await page.locator('#came').innerText();
    assert.match(await inside(), /would sing this/);
    assert.strictEqual(await state(), before, `looking inside ${song} changed the world`);
    await page.click('#sing');
    assert.match(await inside(), /engine sang this/);
    assert.strictEqual(await world(), foretold, `${song} did something else when it was sung`);
    assert.strictEqual((await state()).slice(0, 16), foretold);
    assert.strictEqual(await page.locator('#came').innerText(), came);
  }
  // the first song in the dark is too great for it, and the page says what stretching costs before and after
  await page.click('[data-go="case-1"]');
  await fresh();
  assert.match(await page.innerText('#room'), /room for 1 breath of song a turn/);
  await page.fill('#song', 'ma la leal pu');
  assert.match(await page.innerText('#sing'), /^Sing, for 4 breath, 2 of it to stretch the space$/);
  await page.click('#sing');
  assert.match(await page.innerText('#room'), /room for 3 breath of song a turn/);
  await page.waitForFunction(() => /stretched the space for good, by 2/.test(document.getElementById('inside').innerText));
  await page.fill('#song', 'pi peal ti mu mu leal leip pu mu mi mu');
  assert.match(await page.innerText('#sing'), /to stretch|^Sing, for \d+ breath$/);
  // every rune, every law and every step can be looked at
  await fresh();
  await page.click('[data-go="throne"]');
  await fresh();
  await page.click('#faces [data-id="2"]');
  await page.fill('#song', 'le lom mu leal pu');
  await page.waitForFunction(() => document.querySelector('#inside code')?.textContent === 'le lom mu leal pu');
  await page.click('[data-rune="2"]');
  assert.match(await page.locator('#built0').innerText(), /So far: what I face\./);
  assert.match(await page.locator('#came').innerText(), /When fire becomes water, a way opens/);
  await page.locator('#came li:has-text("wakes a law") [data-run]').click();
  assert.match(await page.locator('#run').innerText(), /This is a law\. When fire becomes water, a way opens/);
  await page.click('[data-by="look"]'); await page.click('[data-by="1"]');
  const end = await page.evaluate(() => { const s = document.getElementById('step'); s.value = s.max; s.oninput(); return +s.max + 1 });
  await page.waitForFunction(n => document.getElementById('one').textContent.startsWith(`Step ${n.toLocaleString()}.`), end);
  assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'the walk-through is wider than a phone');
  await page.fill('#song', 'me la pu');
  await page.waitForFunction(() => /Here it stops/.test(document.getElementById('inside').textContent));
  if (process.env.SHOT) await page.locator('#inside').screenshot({ path: process.env.SHOT.replace('.png', '-inside.png') });
  await page.fill('#song', '');
  await page.click('#watch');
  // the use cases, played only by pressing what the page shows
  const cases = JSON.parse(fs.readFileSync(path.join(dist, 'cases.json')));
  for (const [i, c] of cases.entries()) {
    await page.click(`[data-go="case-${i + 1}"]`);
    for (const [k, spell] of c.spells.entries()) {
      await page.click(`[data-try="${k}"]`);
      await page.click('#sing');
      assert.strictEqual(await page.locator('#try li.done').count(), k + 1, `${spell.name} did not go in the book: ${await last()}`);
    }
    const end = await state();
    await page.reload();
    await page.waitForSelector(`[data-go="case-${i + 1}"][aria-pressed=true]`);
    assert.strictEqual(await state(), end, 'reloading lost something');
    assert.strictEqual(await page.locator('#book [data-page]').count(), c.spells.length);
    assert.ok(await page.evaluate(() => document.documentElement.scrollWidth <= innerWidth), 'the page is wider than a phone');
    if (process.env.SHOT) await page.screenshot({ path: `${process.env.SHOT}-${i + 1}.png`, fullPage: true });
  }
  assert.deepStrictEqual(wrong, []);
  console.log('the page plays, reloads, and agrees with the native engine:', here.slice(0, 16));
  await browser.close(); server.close();
})().catch(e => { console.error(e); process.exit(1) });
