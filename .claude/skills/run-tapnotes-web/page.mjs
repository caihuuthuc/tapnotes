// Opens the web app in a Chrome of its own, without a window and with empty data, and tries it.
// node page.mjs check                              every page on a phone, a computer and a wide screen; exit code 1 when something is wrong
// node page.mjs shot <file.png> [width] [words...]  presses the buttons with these words in turn, then takes a picture
// node page.mjs screens <folder>                   takes a picture of each screen drawn on the page Current of docs/design/web.figcraft
// TAPNOTES_URL: where the app is served, http://localhost:8080 when left out.
// On this computer it first waits until web/dist is built from the code as it is now.
import { spawn } from 'node:child_process';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { fileURLToPath } from 'node:url';

const URL_ = process.env.TAPNOTES_URL ?? 'http://localhost:8080';
const wait = ms => new Promise(done => setTimeout(done, ms));

const root = fileURLToPath(new URL('../../../', import.meta.url));

// The file under `paths` that was changed last, and when.
function newest(...paths) {
  let last = { file: '', time: 0 };
  for (const path of paths) {
    const at = statSync(join(root, path));
    const found = at.isDirectory() ? newest(...readdirSync(join(root, path)).map(f => `${path}/${f}`)) : { file: path, time: at.mtimeMs };
    if (found.time > last.time) last = found;
  }
  return last;
}

// An older build would pass for the code it does not have, and one under way reloads the page in the middle.
async function built() {
  if (!['localhost', '127.0.0.1'].includes(new URL(URL_).hostname)) return;
  const dist = join(root, 'web/dist');
  for (let i = 0; ; i++) {
    const source = newest('core/src', 'core/Cargo.toml', 'web/src', 'web/icons', 'web/index.html', 'web/manifest.webmanifest', 'web/sw.js', 'web/style.css', 'web/Trunk.toml', 'web/Cargo.toml', 'Cargo.lock');
    const time = existsSync(join(dist, 'index.html')) ? statSync(join(dist, 'index.html')).mtimeMs : 0;
    const settled = !existsSync(join(dist, '.stage')) && Date.now() - time > 3000;
    if (time > source.time && settled) return;
    if (i === 0) console.log(`waiting for a build with ${source.file}`);
    if (i > 180) throw new Error(`web/dist is older than ${source.file}: is the server running, and did its last build succeed?`);
    await wait(1000);
  }
}

const browsers = [];

// A browser for each page: one page hides another in the same browser, and a hidden page is not drawn.
async function start() {
  const profile = mkdtempSync(join(tmpdir(), 'tapnotes-web-'));
  const browser = spawn(exe, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`, '--mute-audio',
    '--no-first-run', '--autoplay-policy=no-user-gesture-required', 'about:blank'], { stdio: ['ignore', 'ignore', 'pipe'] });
  const closed = new Promise(done => browser.once('exit', done));
  browsers.push(async () => {
    browser.kill();
    await closed;
    try { rmSync(profile, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }); } catch { /* only temporary data */ }
  });
  return new Promise((done, fail) => {
    let said = '';
    browser.stderr.on('data', d => {
      said += d;
      const port = said.match(/ws:\/\/127\.0\.0\.1:(\d+)/)?.[1];
      if (port) done(`http://127.0.0.1:${port}`);
    });
    closed.then(() => fail(new Error(`the browser ended: ${said}`)));
  });
}

async function open(width, height) {
  const chrome = await start();
  const { webSocketDebuggerUrl } = await (await fetch(`${chrome}/json/new?about:blank`, { method: 'PUT' })).json();
  const socket = new WebSocket(webSocketDebuggerUrl);
  await new Promise((done, fail) => { socket.onopen = done; socket.onerror = fail; });
  const waiting = new Map(), errors = [];
  let last = 0;
  socket.onmessage = ({ data }) => {
    const m = JSON.parse(data);
    if (m.id) { waiting.get(m.id)(m); waiting.delete(m.id); }
    if (m.method === 'Runtime.exceptionThrown') errors.push(m.params.exceptionDetails.exception?.description ?? m.params.exceptionDetails.text);
    if (m.method === 'Runtime.consoleAPICalled' && m.params.type === 'error') errors.push(m.params.args.map(a => a.value ?? a.description).join(' '));
    if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') errors.push(m.params.entry.text);
  };
  const send = (method, params = {}) => new Promise((done, fail) => {
    waiting.set(++last, m => m.error ? fail(new Error(`${method}: ${m.error.message}`)) : done(m.result));
    socket.send(JSON.stringify({ id: last, method, params }));
  });
  const run = async (f, ...args) => {
    const r = await send('Runtime.evaluate', {
      expression: `(${f})(...${JSON.stringify(args)})`, awaitPromise: true, returnByValue: true, userGesture: true,
    });
    if (r.exceptionDetails) throw new Error(r.exceptionDetails.exception?.description ?? r.exceptionDetails.text);
    return r.result.value;
  };
  await send('Runtime.enable');
  await send('Log.enable');
  await send('Page.enable');
  await send('Emulation.setFocusEmulationEnabled', { enabled: true });
  await send('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: width < 600 });
  await send('Page.navigate', { url: URL_ });
  for (let i = 0; !(await run(() => document.querySelector('.logo img')?.complete)); i++) {
    if (i > 240) {
      await saveFailure(send, `startup-${width}`);
      throw new Error([`${URL_} did not show the app at ${width}px`, ...errors].join('\n'));
    }
    await wait(100);
  }
  return { send, run, errors };
}

async function saveFailure(send, name) {
  const screenshots = process.env.TAPNOTES_SCREENSHOTS;
  if (!screenshots) return;
  mkdirSync(screenshots, { recursive: true });
  const { data } = await send('Page.captureScreenshot', { format: 'png' });
  writeFileSync(join(screenshots, `${name}.png`), Buffer.from(data, 'base64'));
}

// Runs in the page: goes through every section of every Lecture. What it finds wrong, a line each.
async function walk() {
  const wrong = [], seen = { lectures: 0, pages: 0, aligned: 0 };
  // What is seen: the list of a part is in the page twice, one for phones.
  const all = q => [...document.querySelectorAll(q)].filter(e => e.getClientRects().length);
  const drawn = () => new Promise(done => requestAnimationFrame(() => requestAnimationFrame(done)));
  const press = async b => { b.click(); await drawn(); };
  const middle = e => { const r = e.getBoundingClientRect(); return r.x + r.width / 2; };
  const look = where => {
    seen.pages++;
    const edge = selector => document.querySelector(selector).getBoundingClientRect().right;
    if (innerWidth > 850 && Math.abs(edge('.logo') - edge('aside')) > 0.5) wrong.push(`${where}: header and sidebar dividers do not align`);
    if (!document.querySelector('.logo img')?.naturalWidth) wrong.push(`${where}: missing TapNotes icon`);
    const over = document.documentElement.scrollWidth - innerWidth;
    if (over > 0) wrong.push(`${where}: ${over} px wider than the screen`);
    // A Lecture on a wide screen has room beside its pictures, so nobody has to scroll to the buttons under them,
    // unless there are more pictures than a screen can show in a size to read.
    const below = document.documentElement.scrollHeight - innerHeight;
    if (innerWidth >= 1800 && all('article').length && all('.pictures svg').length <= 6 && below > 0) wrong.push(`${where}: ${below} px below the screen`);
    for (const a of all('.aligned')) {
      seen.aligned++;
      const keys = [...a.querySelectorAll('.note:not(.black)')].map(middle);
      [...a.querySelectorAll('g')].filter(g => g.querySelector('ellipse')).forEach((g, i) => {
        for (const part of g.querySelectorAll('ellipse, text')) {
          const off = Math.abs(middle(part) - keys[i]);
          if (off > 2) wrong.push(`${where}: ${part.tagName} of note ${i + 1} is ${off.toFixed(1)} px from its key`);
        }
      });
    }
  };
  const instrument = document.querySelector('.instruments');
  for (let i = 0; i < instrument.options.length; i++) {
    instrument.selectedIndex = i;
    instrument.dispatchEvent(new Event('change', { bubbles: true }));
    await drawn();
    look(`home ${i + 1}`);
    for (let p = 0; p < all('.part').length; p++) {
      for (let l = 0; ; l++) {
        if (all('.part')[p].getAttribute('aria-expanded') !== 'true') await press(all('.part')[p]);
        if (l === 0) look(`home ${i + 1}, part ${p + 1}`);
        const lesson = all('.lesson')[l];
        if (!lesson) break;
        await press(lesson);
        seen.lectures++;
        const title = document.querySelector('h1').textContent;
        for (let s = 0; s < document.querySelectorAll('.toc button').length; s++) {
          await press(document.querySelectorAll('.toc button')[s]);
          for (let n = 1; ; n++) {
            look(`${title}, section ${s + 1}, passage ${n}`);
            const tab = all('.tab')[0];
            if (tab) {
              const shapes = () => document.querySelectorAll('.pictures svg *').length, before = shapes();
              await press(tab);
              look(`${title}, passage ${n} with tab`);
              if (shapes() <= before) wrong.push(`${title}, passage ${n}: no tab`);
              await press(all('.tab')[0]);
            }
            const next = all('.guide .primary')[0];
            if (!next || next.disabled) break;
            await press(next);
          }
        }
        await press(document.querySelector('.logo'));
      }
    }
  }
  return { wrong, seen };
}

// Runs in the page: a tapped key, and speed changed on one example while another sounds.
async function play() {
  const wrong = [];
  // What is seen: the list of a part is in the page twice, one for phones.
  const all = q => [...document.querySelectorAll(q)].filter(e => e.getClientRects().length);
  const wait = ms => new Promise(done => setTimeout(done, ms));
  const until = async (what, f, times = 60) => {
    for (let i = 0; i < times; i++) { if (f()) return true; await wait(50); }
    wrong.push(what);
    return false;
  };
  const look = e => { const s = getComputedStyle(e); return s.fill + s.backgroundColor; };
  const click = e => e.dispatchEvent(new MouseEvent('click', { bubbles: true }));
  const label = i => all('.listen')[i].textContent.trim();
  // The first page with a drawn black key, and the first with two examples.
  const find = async good => {
    for (let p = 0; p < all('.part').length; p++) {
      for (let l = 0; ; l++) {
        if (all('.part')[p].getAttribute('aria-expanded') !== 'true') all('.part')[p].click();
        await wait(20);
        if (!all('.lesson')[l]) break;
        all('.lesson')[l].click();
        await wait(20);
        for (let s = 0; s < document.querySelectorAll('.toc button').length; s++) {
          document.querySelectorAll('.toc button')[s].click();
          await wait(20);
          if (good()) return true;
        }
        document.querySelector('.logo').click();
        await wait(20);
      }
    }
    return false;
  };

  if (await find(() => all('.key.black.on').length)) {
    const key = all('.key.black.on')[0], before = look(key);
    click(key);
    if (await until('a tapped black key is not shown down', () => key.classList.contains('down'))) {
      if (look(key) === before) wrong.push('a tapped marked black key keeps its colour');
      if (label(0) !== 'Nghe thử') wrong.push(`the button says ${label(0)} while only a key sounds`);
    }
    await until('a tapped key stays down', () => !key.classList.contains('down'));
  } else wrong.push('no page with a marked black key: this check needs another one');
  document.querySelector('.logo').click();
  await wait(50);

  if (await find(() => all('.player').length > 1)) {
    const at = () => document.querySelector('.player progress').value; // Not shown on phones.
    all('.listen')[0].click();
    await until('Nghe does not become Dừng', () => label(0) === 'Dừng');
    await until('no key goes down while an example plays', () => all('.down').length);
    await until('the example does not go on', () => at() > 0.3);
    const volume = all('.volume input')[0];
    volume.value = '0.4';
    volume.dispatchEvent(new Event('input', { bubbles: true }));
    await wait(50);
    if (all('.volume input')[1].value !== '0.4') wrong.push('volume differs between examples');
    const before = at(), speed = all('.player select')[1];
    speed.value = '0.75';
    speed.dispatchEvent(new Event('change', { bubbles: true }));
    await wait(100);
    if (!(label(0) === 'Dừng' && at() < before)) wrong.push('a new speed does not start the example again');
    all('.listen')[0].click();
    await until('Dừng does not stop the example', () => label(0) === 'Nghe thử' && !all('.down').length);
  } else wrong.push('no page with two examples: this check needs another one');
  document.querySelector('.logo').click();
  await wait(50);

  // The guitar: a tapped place, an example, and the choice after the page is opened again.
  const instrument = document.querySelector('.instruments');
  instrument.selectedIndex = 1;
  instrument.dispatchEvent(new Event('change', { bubbles: true }));
  await wait(50);
  if (await find(() => all('.place:not(.on)').length)) {
    const strings = all('.six-strings .place.open');
    if (strings.length !== 6) wrong.push('missing six-string guitar illustration');
    for (const [i, string] of strings.entries()) {
      const name = 'Dây ' + (i + 1);
      string.scrollIntoView({ block: 'center' });
      const hit = string.querySelector('rect').getBoundingClientRect();
      click(document.elementFromPoint(hit.right - hit.width / 5, hit.y + hit.height / 2));
      await until(name + ' does not sound or light up', () =>
        string.classList.contains('down') && document.querySelector('.string-label').textContent.startsWith(name));
    }
    await until('a string stays orange when nothing sounds', () => !all('.wire.lit').length);
    all('.listen')[0].click();
    const heard = [];
    await until('the six strings do not sound in turn', () => {
      const now = all('.wire.lit').length && +document.querySelector('.string-label').textContent.match(/\d/)[0];
      if (now && heard.at(-1) !== now) heard.push(now);
      if (heard.length && !now && +document.querySelector('.string-label').textContent.match(/\d/)[0] !== heard.at(-1)) heard.push('jump');
      return heard.length === 6;
    }, 200);
    if (heard.join() !== '6,5,4,3,2,1') wrong.push(`the strings light as ${heard.join()}`);
    all('.listen')[0].click();
    if (all('.volume input')[0].value !== '0.4') wrong.push('the volume is not kept for the next Lecture');
    const place = all('.place:not(.on)')[0];
    click(place);
    await until('a tapped place on the neck is not shown down', () => place.classList.contains('down'));
    await until('a tapped place stays down', () => !place.classList.contains('down'));
    all('.listen')[0].click();
    await until('no place on the neck lights while an example plays', () => all('.place.on.down').length);
    all('.listen')[0].click();
  } else wrong.push('no page with a neck: this check needs another one');
  if (localStorage.getItem('tapnotes.instrument') !== 'Guitar') wrong.push('the chosen instrument is not remembered');
  return wrong;
}

async function check() {
  const sizes = [['phone', 390, 844], ['computer', 1280, 800], ['wide', 1898, 908]];
  const found = await Promise.all(sizes.map(async ([name, width, height]) => {
    const page = await open(width, height);
    const { wrong, seen } = await page.run(walk);
    await page.run(() => {
      const instrument = document.querySelector('.instruments');
      instrument.selectedIndex = 0;
      instrument.dispatchEvent(new Event('change', { bubbles: true }));
    });
    wrong.push(...await page.run(play), ...page.errors.map(e => `console: ${e}`));
    if (!seen.lectures || !seen.aligned) wrong.push('nothing was looked at: the page is built differently now');
    console.log(`${name}: ${seen.lectures} Lectures, ${seen.pages} pages, ${seen.aligned} aligned runs, ${wrong.length} wrong`);
    if (wrong.length) await saveFailure(page.send, name);
    return wrong.map(w => `${name}: ${w}`);
  }));
  found.flat().forEach(w => console.log(w));
  return found.flat().length ? 1 : 0;
}

async function shot(file, width = '1280', ...words) {
  if (!file) throw new Error('shot needs a file');
  const page = await open(+width, 844);
  for (const word of words) {
    const there = await page.run(word => {
      const select = document.querySelector('.instruments');
      if ([...select.options].some(o => o.value === word)) {
        select.value = word;
        select.dispatchEvent(new Event('change', { bubbles: true }));
        return null;
      }
      const b = [...document.querySelectorAll('button')].find(b => b.textContent.includes(word));
      b?.click();
      return b ? null : [...document.querySelectorAll('button')].map(b => b.textContent.trim());
    }, word);
    if (there) throw new Error(`no button with "${word}"; there are: ${there.join(' | ')}`);
    await wait(200);
  }
  const { data } = await page.send('Page.captureScreenshot', { captureBeyondViewport: true, format: 'png' });
  writeFileSync(file, Buffer.from(data, 'base64'));
  return 0;
}

// The app's screen for each frame of the page Current, at the width of the frames.
async function screens(folder) {
  if (!folder) throw new Error('screens needs a folder');
  mkdirSync(folder, { recursive: true });
  const drawn = [
    ['01-course', 'Piano'],
    ['02-piano', 'Piano', 'Khuông nhạc và hai khoá', 'Đô giữa'],
    ['03-guitar', 'Guitar', 'Sáu dây đàn'],
  ];
  await Promise.all(drawn.map(([name, ...words]) => shot(join(folder, `${name}.png`), '1440', ...words)));
  return 0;
}

const [command, ...args] = process.argv.slice(2);
const job = { check, shot, screens }[command];
if (!job) { console.error('page.mjs check | shot <file.png> [width] [words...] | screens <folder>'); process.exit(2); }
const exe = [process.env.CHROME, 'C:/Program Files/Google/Chrome/Application/chrome.exe',
  'C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe', '/usr/bin/google-chrome'].find(p => p && existsSync(p));
if (!exe) { console.error('No Chrome or Edge: put its path in CHROME'); process.exit(2); }
let code = 1;
try {
  await built();
  const late = new Promise((_, fail) => setTimeout(() => fail(new Error('not done in 90 seconds')), 90000).unref());
  code = await Promise.race([job(...args), late]);
} catch (e) {
  console.error(e.message);
}
await Promise.all(browsers.map(close => close()));
process.exit(code);
