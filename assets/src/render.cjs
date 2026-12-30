// Renders the README artwork. Usage: node render.cjs <path to playwright-core> [scale]
const { chromium } = require(process.argv[2]), path = require('path');
const page = 'file:///' + path.join(__dirname, 'type.html').replace(/\\/g, '/');
const jobs = [['banner', 'shiprage', 560], ...['brands', 'websites', 'install', 'engine', 'studio'].map(w => ['head', w, 176]), ['icon', 's', 1024]];
(async () => {
  const b = await chromium.launch({ channel: process.env.BROWSER_CHANNEL ?? 'chrome' });
  await Promise.all(jobs.flatMap(([kind, word, h]) => (kind === 'icon' ? ['dark'] : ['dark', 'light']).map(async theme => {
    const p = await b.newPage({ viewport: { width: kind === 'icon' ? 1024 : 1280, height: h }, deviceScaleFactor: kind === 'icon' ? 1 : 2 });
    await p.goto(`${page}?kind=${kind}&word=${word}&theme=${theme}`); await p.waitForSelector('html[data-ready]');
    await p.screenshot({ path: path.join(__dirname, '..', kind === 'icon' ? '../.claude-plugin/icon.png' : kind === 'banner' ? `banner-${theme}.png` : `head-${word}-${theme}.png`) }); await p.close();
  })));
  await b.close();
})();
