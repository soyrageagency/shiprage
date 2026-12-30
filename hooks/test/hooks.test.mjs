import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import { test } from 'node:test';

const hook = name => fileURLToPath(new URL(`../${name}.mjs`, import.meta.url));
const run = (name, args, input) =>
  spawnSync(process.execPath, [hook(name), ...args], { input: JSON.stringify(input), encoding: 'utf8' });

// Assembled at runtime so secret scanners do not flag this file.
const key = ['sk', 'live', 'a1B2c3D4e5F6g7H8i9J0k1L2'].join('_');
const write = (file_path, content) => ({ tool_name: 'Write', tool_input: { file_path, content } });
const bash = command => ({ tool_name: 'Bash', tool_input: { command } });

test('secret guard', () => {
  assert.equal(run('guard', ['secrets'], write('src/pay.ts', `const k = "${key}"`)).status, 2);
  assert.equal(run('guard', ['secrets'], write('.env.example', `KEY=${key}`)).status, 2);
  assert.equal(run('guard', ['secrets'], write('.env.local', `KEY=${key}`)).status, 0);
  assert.equal(run('guard', ['secrets'], write('src/a.ts', 'export const a = 1')).status, 0);
});

test('branch guard', () => {
  assert.equal(run('guard', ['git'], bash('git push --force origin main')).status, 2);
  assert.equal(run('guard', ['git'], bash('git push origin +main')).status, 2);
  assert.equal(run('guard', ['git'], bash('git push --force origin feature/hero')).status, 0);
  assert.equal(run('guard', ['git'], bash('git push origin main')).status, 0);
});

test('plain-language intent', () => {
  const says = prompt => run('intent', [], { prompt }).stdout;
  for (const p of [
    'hazme una web moderna para mi peluquería',
    'make me a modern website for my bakery',
    'fais-moi un site élégant pour mon cabinet',
    'erstelle eine moderne webseite für mein café',
  ])
    assert.match(says(p), /design-direction/, p);
  assert.match(says('build this https://www.figma.com/design/abc/Salon'), /from-design/);
  assert.match(says('interroga mi plan para la web de una clienta'), /client-interview/);
  assert.match(says('grill me about this client proposal'), /client-interview/);
  assert.equal(says('grill me on this database schema').trim(), '');
  assert.equal(says('fix the bug in header.tsx').trim(), '');
  assert.equal(says('what is the weather today').trim(), '');
});
