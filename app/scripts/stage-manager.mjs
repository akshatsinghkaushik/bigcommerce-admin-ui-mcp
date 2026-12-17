#!/usr/bin/env node
/**
 * Copy the built manager binary into the app so tauri can bundle it.
 *
 * The resource path in tauri.conf.json has to be static, and the manager's file
 * name carries `.exe` on Windows, so the copy lands at one fixed name and the
 * app renames it when it installs itself on Windows.
 */
import { copyFileSync, mkdirSync, existsSync, chmodSync } from 'node:fs';
import { execFileSync } from 'node:child_process';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..', '..');
const target = join('src-tauri', 'bin', 'manager-bin');
const triple = process.env.TAURI_ENV_TARGET_TRIPLE || '';

// A universal app needs a universal helper too, or Intel Macs get an ARM
// manager they cannot start. Both slices are built per target by the caller.
if (triple === 'universal-apple-darwin') {
  const slices = ['aarch64-apple-darwin', 'x86_64-apple-darwin']
    .map((t) => join(root, 'target', t, 'release', 'bigcommerce-manager'));
  if (slices.every((path) => existsSync(path))) {
    mkdirSync(join('src-tauri', 'bin'), { recursive: true });
    execFileSync('lipo', ['-create', '-output', target, ...slices]);
    chmodSync(target, 0o755);
    console.log(`stage-manager: lipo ${slices.join(' + ')} -> ${target}`);
    process.exit(0);
  }
  console.error('stage-manager: universal build needs both arches:');
  for (const path of slices) console.error(`  cargo build --release --target ${path.split('/target/')[1].split('/')[0]}`);
  process.exit(1);
}

const candidates = [
  join(root, 'target', triple, 'release', 'bigcommerce-manager'),
  join(root, 'target', triple, 'release', 'bigcommerce-manager.exe'),
  join(root, 'target', 'release', 'bigcommerce-manager'),
  join(root, 'target', 'release', 'bigcommerce-manager.exe'),
].filter((path) => !triple.startsWith('universal'));

const source = candidates.find((path) => existsSync(path));
if (!source) {
  console.error('stage-manager: build the manager first: cargo build --release (repository root)');
  process.exit(1);
}
mkdirSync(join('src-tauri', 'bin'), { recursive: true });
copyFileSync(source, target);
console.log(`stage-manager: ${source} -> ${target}`);
