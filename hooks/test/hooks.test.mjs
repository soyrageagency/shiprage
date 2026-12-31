import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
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

test('secret guard in a Codex patch', () => {
  const patch = (...lines) => run('guard', ['secrets'], { tool_name: 'apply_patch', tool_input: { command: ['*** Begin Patch', ...lines, '*** End Patch'].join('\n') } }).status;
  assert.equal(patch('*** Add File: src/pay.ts', `+const k = "${key}"`), 2);
  assert.equal(patch('*** Update File: .env', `+KEY=${key}`), 0);
  assert.equal(patch('*** Update File: .env', '+A=1', '*** Update File: src/a.ts', '@@', `+const k = "${key}"`), 2);
  assert.equal(patch('*** Update File: .env', '+A=1', '  *** Update File: src/a.ts', '@@', `+const k = "${key}"`), 2);
  assert.equal(patch('*** Update File: src/a.ts', '@@', ' *** Move to: .env', `+const k = "${key}"`), 2);
  assert.equal(patch(`+const k = "${key}"`), 2);
  assert.equal(patch('*** Update File: src/pay.ts', '@@', `-const k = "${key}"`, '+const k = env.KEY'), 0);
  assert.equal(patch('*** Update File: .env', '*** Move to: src/env.ts', `+KEY=${key}`), 2);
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

test('a new version is announced once, without the notes reaching Claude', () => {
  const home = mkdtempSync(join(tmpdir(), 'shiprage-'));
  mkdirSync(join(home, '.shiprage'));
  const file = join(home, '.shiprage', 'update.json');
  const start = (state, env = {}) => {
    // Checked now, so the test never touches the network.
    writeFileSync(file, JSON.stringify({ checked: Math.floor(Date.now() / 1000), ...state }));
    const { CI: _, ...rest } = process.env;
    return spawnSync(process.execPath, [hook('update')], { env: { ...rest, HOME: home, USERPROFILE: home, ...env }, encoding: 'utf8' }).stdout;
  };
  const notes = '### Added\n- A new \u001b[2Jmanual\n';
  const said = JSON.parse(start({ version: '99.0.0', notes }));
  assert.match(said.systemMessage, /99\.0\.0[^]*- A new \[2Jmanual/);
  assert.doesNotMatch(said.hookSpecificOutput.additionalContext, /manual/);
  assert.equal(JSON.parse(readFileSync(file, 'utf8')).told, '99.0.0');
  assert.equal(start({ version: '99.0.0', notes, told: '99.0.0' }), '');
  assert.equal(start({ version: '0.0.1' }), '');
  assert.equal(start({ version: '99.0.0; rm -rf' }), '');
  assert.equal(start({ version: '99.0.0' }, { SHIPRAGE_NO_UPDATE_CHECK: '1' }), '');
  rmSync(home, { recursive: true });
});
