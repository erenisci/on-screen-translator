// Writes THIRD-PARTY-LICENSES.txt: the licences of everything that is inside
// the program. Needs `cargo install --locked cargo-about --features cli`.
// Run it after a package changed: npm run licenses
import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import process from 'node:process';

// What Vite puts into the pages. Tests and build tools are not in the program.
const PACKAGES = [
  ['react', 'LICENSE'],
  ['react-dom', 'LICENSE'],
  ['scheduler', 'LICENSE'],
  ['@tauri-apps/api', 'LICENSE_MIT'],
  ['tailwindcss', 'LICENSE'],
];

const LINE = '='.repeat(78);
const block = (names, license, text, source) =>
  [
    LINE,
    ...names,
    `License: ${license}`,
    ...(source ? [source] : []),
    LINE,
    '',
    text.trim(),
    '',
  ].join('\n');

const packages = PACKAGES.map(([name, file]) => {
  const folder = `node_modules/${name}`;
  const { version } = JSON.parse(readFileSync(`${folder}/package.json`, 'utf8'));
  return block([`${name} ${version}`], 'MIT', readFileSync(`${folder}/${file}`, 'utf8'));
});

// Through a file: cargo-about refuses to write into a pipe under PowerShell.
const folder = mkdtempSync(join(tmpdir(), 'licenses-'));
const file = join(folder, 'crates.json');
execFileSync(
  'cargo',
  [
    ...['about', 'generate', '--locked', '--fail', '--format', 'json', '-o', file],
    ...['-m', 'src-tauri/Cargo.toml', '-c', 'src-tauri/about.toml'],
  ],
  { stdio: 'inherit' },
);
const report = JSON.parse(readFileSync(file, 'utf8'));
rmSync(folder, { recursive: true });

const OWN = 'on-screen-translator';
const crates = [];
for (const { id, text, used_by } of report.licenses) {
  const used = used_by.map((use) => use.crate).filter((crate) => crate.name !== OWN);
  if (used.length === 0) continue;
  const names = used.map((crate) =>
    // The MPL asks that people are told where the source is.
    id === 'MPL-2.0'
      ? `${crate.name} ${crate.version}, source: https://crates.io/crates/${crate.name}/${crate.version}`
      : `${crate.name} ${crate.version}`,
  );
  crates.push(block([...new Set(names)].sort(), id, text));
}

const head = `on-screen-translator contains the libraries named here. Each block names them
first and then gives their licence. The program itself is under the MIT
license, see LICENSE. Icons: THIRD-PARTY-NOTICES.md.
`;
const all = [head, ...packages, ...crates]
  .join('\n')
  .replace(/\r\n/g, '\n')
  .replace(/[ \t]+$/gm, '');
writeFileSync('THIRD-PARTY-LICENSES.txt', all);
process.stdout.write(
  `${packages.length} packages, ${crates.length} licence texts of crates, ${all.length} characters\n`,
);
