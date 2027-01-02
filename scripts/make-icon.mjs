// Makes every icon file of the program again from the drawings. No package needed.
//
//   node scripts/make-icon.mjs            writes src-tauri/icons/
//   node scripts/make-icon.mjs <folder>   uses other drawings: <folder>/64.svg, 48.svg, 40.svg ...
//
// app-icon.svg (64 x 64 units) is the drawing for 64 px and everything above it.
// src-tauri/icons/drawings/<size>.svg are drawings of their own for the small sizes: a shrunk
// large picture is a grey blur in the tray. Change all of them when you change the sign.
import { Buffer } from 'node:buffer';
import { execFileSync } from 'node:child_process';
import {
  copyFileSync,
  mkdirSync,
  mkdtempSync,
  readFileSync,
  readdirSync,
  rmSync,
  writeFileSync,
} from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import process from 'node:process';
import { fileURLToPath, URL } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const icons = join(root, 'src-tauri/icons');
const drawings = join(icons, 'drawings');
const master = join(root, 'app-icon.svg');
const SMALL = [16, 20, 24, 30, 32, 36, 40, 48];
const TRAY = [16, 20, 24, 32, 40, 48];
// 32 comes first: Tauri takes the first picture of the file as its default window icon.
const ICO = [32, 16, 20, 24, 30, 36, 40, 48, 64, 256];

const chosen = process.argv[2];
if (chosen) {
  const files = [64, ...SMALL].map((size) => [readFileSync(join(chosen, `${size}.svg`)), size]);
  for (const [svg, size] of files)
    writeFileSync(size === 64 ? master : join(drawings, `${size}.svg`), svg);
}

const tmp = mkdtempSync(join(tmpdir(), 'otr-icon-'));
const cli = join(root, 'node_modules/@tauri-apps/cli/tauri.js');
const tauriIcon = (...args) =>
  execFileSync(process.execPath, [cli, 'icon', ...args], { cwd: root, stdio: 'pipe' });
try {
  tauriIcon(master, '-o', tmp);
  tauriIcon(master, '-o', tmp, '-p', '64', '-p', '256');
  for (const size of SMALL) tauriIcon(join(drawings, `${size}.svg`), '-o', tmp, '-p', String(size));
  const drawn = (size) => join(tmp, `${size}x${size}.png`);

  // Only the files that already stand in the folder: no Android and iOS sets.
  for (const name of readdirSync(icons)) {
    if (/\.(png|icns)$/.test(name)) copyFileSync(join(tmp, name), join(icons, name));
  }
  copyFileSync(drawn(30), join(icons, 'Square30x30Logo.png'));

  mkdirSync(join(icons, 'tray'), { recursive: true });
  for (const size of TRAY) copyFileSync(drawn(size), join(icons, 'tray', `${size}.png`));

  // ICO: a header, one entry of 16 bytes for each picture, then the PNG files as they are.
  const pictures = ICO.map((size) => readFileSync(drawn(size)));
  const head = Buffer.alloc(6 + 16 * ICO.length);
  head.writeUInt16LE(1, 2);
  head.writeUInt16LE(ICO.length, 4);
  let offset = head.length;
  ICO.forEach((size, i) => {
    const at = 6 + 16 * i;
    head.writeUInt8(size % 256, at);
    head.writeUInt8(size % 256, at + 1);
    head.writeUInt16LE(1, at + 4);
    head.writeUInt16LE(32, at + 6);
    head.writeUInt32LE(pictures[i].length, at + 8);
    head.writeUInt32LE(offset, at + 12);
    offset += pictures[i].length;
  });
  writeFileSync(join(icons, 'icon.ico'), Buffer.concat([head, ...pictures]));
  process.stdout.write(`src-tauri/icons written, icon.ico holds ${ICO.join(', ')}\n`);
} finally {
  rmSync(tmp, { recursive: true, force: true });
}
