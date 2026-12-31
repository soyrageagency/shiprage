#!/usr/bin/env node
// PreToolUse guard for client projects. Zero dependencies.
//
//   node guard.mjs secrets   (Write | Edit | MultiEdit)
//   node guard.mjs git       (Bash)
//
// Claude Code and Codex pass the tool call as JSON on stdin. Exit code 2 blocks the call and the
// message on stderr is shown to the agent, so it can correct course.

import { execFileSync } from 'node:child_process';
import { basename } from 'node:path';

// Branches that usually deploy a live site.
const PROTECTED = /^(main|master|production|prod|live|release)$/;

const mode = process.argv[2];
const input = JSON.parse(await readStdin() || '{}');
const tool = input.tool_input ?? {};

if (mode === 'secrets') checkSecrets();
else if (mode === 'git') checkGit();
process.exit(0);

// --- secrets -----------------------------------------------------------------
// High-confidence formats only. A guard that cries wolf gets disabled.
function checkSecrets() {
  // Codex edits files with a patch: each file in it is looked at as one edit.
  if (input.tool_name === 'apply_patch') return checkPatch(String(tool.command ?? ''));
  checkEdit(tool.file_path ?? '', [tool.content, tool.new_string, ...(tool.edits ?? []).map(e => e.new_string)].filter(Boolean).join('\n'));
}

function checkPatch(patch) {
  // What comes before the first header has no file, and is looked at too.
  for (const part of patch.split(/^[ \t]*\*\*\*[ \t]*(?=(?:Add|Update|Delete) File:)/m)) {
    const lines = part.split(/\r?\n/);
    // Every name it could have. A local .env is only let through when there is no other.
    const names = lines.filter((l, i) => i === 0 ? /^(?:Add|Update) File:/.test(l) : /^\s*\*\*\*\s*Move to:/.test(l)).map(l => l.replace(/^.*?:/, '').trim());
    const file = names.find(n => !isLocalEnv(n)) ?? names[0] ?? '';
    checkEdit(file, lines.map(l => l.trim()).filter(l => l.startsWith('+')).map(l => l.slice(1)).join('\n'));
  }
}

// Local env files are where secrets belong; templates are not.
function isLocalEnv(file) {
  const name = basename(file);
  return /^\.env(\.|$)/.test(name) && !/\.(example|sample|template|dist)$/.test(name);
}

function checkEdit(file, text) {
  if (isLocalEnv(file)) return;

  const patterns = [
    ['Stripe live secret key', /\b(sk|rk)_live_[0-9a-zA-Z]{20,}\b/],
    ['AWS access key', /\bAKIA[0-9A-Z]{16}\b/],
    ['GitHub token', /\b(ghp|gho|ghu|ghs|ghr)_[0-9A-Za-z]{36}\b|\bgithub_pat_[0-9A-Za-z_]{60,}\b/],
    ['Anthropic API key', /\bsk-ant-[0-9A-Za-z\-_]{40,}\b/],
    ['OpenAI API key', /\bsk-(proj-)?[0-9A-Za-z\-_]{40,}\b/],
    ['Google API key', /\bAIza[0-9A-Za-z\-_]{35}\b/],
    ['Slack token', /\bxox[abprs]-[0-9A-Za-z-]{10,}\b/],
    ['private key', /-----BEGIN (RSA |EC |OPENSSH |DSA )?PRIVATE KEY-----/],
  ];
  const hit = patterns.find(([, re]) => re.test(text));
  if (hit) {
    block(`shiprage guard: this edit to ${file || 'a file'} contains what looks like a ${hit[0]}. ` +
      'Put the value in .env (gitignored) and read it from the environment instead.');
  }
}

// --- git ---------------------------------------------------------------------
function checkGit() {
  const cmd = String(tool.command ?? '');
  for (const part of cmd.split(/&&|\|\||;|\n/)) {
    const words = part.trim().split(/\s+/);
    const i = words.indexOf('push');
    if (words[0] !== 'git' || i === -1) continue;
    const force = words.some(w => w === '-f' || w === '--force' || w.startsWith('--force-with-lease') || /^\+/.test(w));
    if (!force) continue;

    const refs = words.slice(i + 1).filter(w => !w.startsWith('-'));
    const targets = refs.length >= 2 ? refs.slice(1).map(r => r.replace(/^\+/, '').split(':').pop()) : [currentBranch()];
    const bad = targets.find(t => t && PROTECTED.test(t));
    if (bad) {
      block(`shiprage guard: force-push to "${bad}" blocked. That branch usually deploys the client's live site. ` +
        'Push a new branch and open a pull request, or ask the user to run it themselves.');
    }
  }
}

function currentBranch() {
  try {
    return execFileSync('git', ['rev-parse', '--abbrev-ref', 'HEAD'], { encoding: 'utf8', stdio: ['ignore', 'pipe', 'ignore'] }).trim();
  } catch {
    return '';
  }
}

// --- io ----------------------------------------------------------------------
function block(message) {
  process.stderr.write(message + '\n');
  process.exit(2);
}

async function readStdin() {
  let data = '';
  for await (const chunk of process.stdin) data += chunk;
  return data;
}
