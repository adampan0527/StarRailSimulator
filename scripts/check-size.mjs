/**
 * Checks managed source and documentation files against line-count limits in
 * docs/project-standards.md and enforces the legacy baseline ratchet.
 * Does not modify source code; only updates scripts/size-baseline.json on request.
 */
import { execFileSync } from 'node:child_process';
import console from 'node:console';
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import process from 'node:process';
import { URL, fileURLToPath } from 'node:url';

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const BASELINE_PATH = fileURLToPath(
  new URL('./size-baseline.json', import.meta.url),
);

const EXCLUDED_PREFIXES = [
  'src-tauri/gen/',
  'src-tauri/third-party/',
  'crates/battle-core/data/',
  'html_report/',
  '.playwright-mcp/',
];

function limitFor(relPath) {
  if (EXCLUDED_PREFIXES.some((prefix) => relPath.startsWith(prefix))) {
    return null;
  }
  if (relPath.endsWith('.tsx')) return 400;
  if (
    relPath.endsWith('.ts') ||
    relPath.endsWith('.mjs') ||
    relPath.endsWith('.css')
  ) {
    return 500;
  }
  if (relPath.endsWith('.rs')) {
    const isTest =
      /^crates\/[^/]+\/tests\//.test(relPath) ||
      relPath.endsWith('_tests.rs') ||
      relPath.endsWith('/tests.rs') ||
      relPath.includes('/character_archive_tests/');
    return isTest ? 1000 : 800;
  }
  if (relPath.endsWith('.md')) {
    const isRecord =
      /^docs\/m0\d/.test(relPath) ||
      relPath === 'docs/roadmap.md' ||
      relPath.startsWith('docs/characters/');
    return isRecord ? 1000 : 600;
  }
  return null;
}

function countLines(absPath) {
  const raw = readFileSync(absPath, 'utf8');
  if (raw.length === 0) return 0;
  return raw.replace(/\r\n/g, '\n').replace(/\n$/, '').split('\n').length;
}

function listManagedFiles() {
  const stdout = execFileSync(
    'git',
    [
      '-c',
      'core.quotepath=false',
      'ls-files',
      '--cached',
      '--others',
      '--exclude-standard',
    ],
    { cwd: ROOT, encoding: 'utf8' },
  );
  return stdout
    .split(/\r?\n/)
    .map((line) => line.trim())
    .filter((line) => line.length > 0 && existsSync(`${ROOT}${line}`));
}

function loadBaseline() {
  if (!existsSync(BASELINE_PATH)) return {};
  return JSON.parse(readFileSync(BASELINE_PATH, 'utf8'));
}

function saveBaseline(entries) {
  const sorted = Object.fromEntries(
    Object.entries(entries).sort(([a], [b]) => a.localeCompare(b)),
  );
  writeFileSync(BASELINE_PATH, `${JSON.stringify(sorted, null, 2)}\n`, 'utf8');
}

const args = new Set(process.argv.slice(2));
const initMode = args.has('--init');
const updateMode = args.has('--update-baseline');

const baseline = initMode ? {} : loadBaseline();
const files = listManagedFiles();
const fileSet = new Set(files);
const failures = [];
const nextBaseline = { ...baseline };
let checked = 0;

for (const relPath of files) {
  const limit = limitFor(relPath);
  if (limit === null) continue;
  checked += 1;

  const lines = countLines(`${ROOT}${relPath}`);
  const allowed = baseline[relPath];

  if (initMode) {
    if (lines > limit) {
      nextBaseline[relPath] = lines;
    }
    continue;
  }

  if (allowed !== undefined) {
    if (lines > allowed) {
      failures.push(
        `[ratchet] ${relPath}: ${lines} lines > baseline ${allowed} (limit ${limit})`,
      );
    } else if (updateMode) {
      if (lines <= limit) {
        delete nextBaseline[relPath];
      } else if (lines < allowed) {
        nextBaseline[relPath] = lines;
      }
    }
  } else if (lines > limit) {
    failures.push(`[over-limit] ${relPath}: ${lines} lines > limit ${limit}`);
  }
}

if (updateMode) {
  for (const relPath of Object.keys(nextBaseline)) {
    if (!fileSet.has(relPath)) {
      delete nextBaseline[relPath];
    }
  }
}

if (initMode || updateMode) {
  saveBaseline(nextBaseline);
  console.log(
    `Updated scripts/size-baseline.json (${Object.keys(nextBaseline).length} legacy files).`,
  );
  process.exit(0);
}

if (failures.length > 0) {
  console.error('File size guardrail failed:');
  for (const line of failures) {
    console.error(`  - ${line}`);
  }
  process.exit(1);
}

console.log(
  `Size check passed (${checked} files checked, ${Object.keys(baseline).length} legacy files tracked).`,
);
