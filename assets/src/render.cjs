// Renders the README artwork. Usage: node render.cjs <path to playwright-core>
const { chromium } = require(process.argv[2]), path = require('path');
const page = 'file:///' + path.join(__dirname, 'type.html').replace(/\\/g, '/');
const both = ['dark', 'light'], one = ['dark'];
// kind, word, themes, width, height, scale, file
const jobs = [
  ['banner', 'shiprage', both, 1280, 560, 2, t => `banner-${t}.png`],
  ...['brands', 'websites', 'install', 'engine', 'studio', 'answers', 'support', 'build it'].map(w =>
    ['head', w, both, 1280, 176, 2, t => `head-${w.replace(' ', '-')}-${t}.png`]),
  ['cta', 'nowrage', one, 1280, 420, 2, () => 'cta-nowrage.png'],
  ...['donate', 'star', 'bug', 'idea'].map(w => ['tile', w, one, 620, 220, 2, () => `tile-${w}.png`]),
  ['icon', 's', one, 1024, 1024, 1, () => '../.claude-plugin/icon.png'],
];
(async () => {
  const b = await chromium.launch({ channel: process.env.BROWSER_CHANNEL ?? 'chrome' });
  await Promise.all(jobs.flatMap(([kind, word, themes, width, height, deviceScaleFactor, file]) => themes.map(async theme => {
    const p = await b.newPage({ viewport: { width, height }, deviceScaleFactor });
    await p.goto(`${page}?kind=${kind}&word=${encodeURIComponent(word)}&theme=${theme}`);
    await p.waitForSelector('html[data-ready]');
    await p.screenshot({ path: path.join(__dirname, '..', file(theme)) });
    await p.close();
  })));
  await b.close();
})();
