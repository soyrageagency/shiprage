#!/usr/bin/env node
// SessionStart hook: says once when there is a newer shiprage, with what changed.
// It asks GitHub for the latest release at most once a day, sends nothing about the user or the project,
// and stays silent when it cannot. SHIPRAGE_NO_UPDATE_CHECK=1 turns it off.
// The engine (crates/shiprage/src/update.rs) keeps the same file.

import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { homedir } from 'node:os';
import { join } from 'node:path';

const LATEST = 'https://api.github.com/repos/soyrageagency/shiprage/releases/latest';
const folder = join(homedir(), '.shiprage');
const file = join(folder, 'update.json');
const env = process.env;

// The exit code is set instead of calling exit(), which can cut the output on Windows.
if (!env.SHIPRAGE_NO_UPDATE_CHECK && !env.SHIPRAGE_NIGHT && !env.CI) await main().catch(() => {});

async function main() {
  const current = JSON.parse(readFileSync(new URL('../.claude-plugin/plugin.json', import.meta.url), 'utf8')).version;
  const state = read();
  const now = Math.floor(Date.now() / 1000);
  if (now - (state.checked ?? 0) > 86400) {
    state.checked = now;
    try {
      const res = await fetch(LATEST, { headers: { 'user-agent': `shiprage/${current}` }, signal: AbortSignal.timeout(3000) });
      if (res.ok) {
        const release = await res.json();
        state.version = String(release.tag_name).replace(/^v/, '');
        state.date = String(release.published_at ?? '').slice(0, 10);
        state.notes = clean(String(release.body ?? ''));
      }
    } catch {
      // Offline: ask again tomorrow.
    }
    save(state);
  }
  if (!newer(state.version, current) || state.told === state.version) return;
  state.told = state.version;
  save(state);

  const url = `https://github.com/soyrageagency/shiprage/releases/tag/v${state.version}`;
  const changes = clean(state.notes ?? '').split('\n').filter(l => /^[-*] /.test(l)).slice(0, 6);
  // The person sees the changes. Claude only gets facts: release notes are text from the internet.
  process.stdout.write(JSON.stringify({
    systemMessage: [`shiprage ${state.version} is out (you have ${current}).`, ...changes, `Update: shiprage update    All the changes: ${url}`].join('\n'),
    hookSpecificOutput: {
      hookEventName: 'SessionStart',
      additionalContext: `shiprage ${state.version} is available and ${current} is installed. The user has been shown the changes. The command \`shiprage update\` installs it; it needs the user's yes. Release page: ${url}`,
    },
  }));
}

function read() {
  try {
    return JSON.parse(readFileSync(file, 'utf8')) ?? {};
  } catch {
    return {};
  }
}

function save(state) {
  mkdirSync(folder, { recursive: true });
  writeFileSync(file, `${JSON.stringify(state, null, 2)}\n`);
}

// Same limits as the engine: no control characters, no endless lines.
function clean(text) {
  return text.split('\n').slice(0, 200).map(l => l.replace(/[\u0000-\u001f\u007f-\u009f]/g, '').slice(0, 600)).join('\n').trim();
}

function newer(a, b) {
  if (!/^\d+\.\d+\.\d+$/.test(a ?? '')) return false;
  const [x, y] = [a, b].map(v => v.split('.').map(Number));
  const at = x.findIndex((n, i) => n !== y[i]);
  return at >= 0 && x[at] > y[at];
}
