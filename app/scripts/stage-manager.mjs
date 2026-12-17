#!/usr/bin/env node
/**
 * Copy the built manager binary into the app so tauri can bundle it.
 *
 * The resource path in tauri.conf.json has to be static, and the manager's file
 * name carries `.exe` on Windows, so the copy lands at one fixed name and the
 * app renames it when it installs itself on Windows.
 */
import { copyFileSync, mkdirSync, existsSync } from 'node:fs';
import { join } from 'node:path';

const root = join(import.meta.dirname, '..', '..');
const target = join('src-tauri', 'bin', 'manager-bin');
const candidates = [
  join(root, 'target', 'release', 'bigcommerce-manager'),
  join(root, 'target', 'release', 'bigcommerce-manager.exe'),
];

const source = candidates.find((path) => existsSync(path));
if (!source) {
  console.error('stage-manager: build the manager first: cargo build --release (repository root)');
  process.exit(1);
}
mkdirSync(join('src-tauri', 'bin'), { recursive: true });
copyFileSync(source, target);
console.log(`stage-manager: ${source} -> ${target}`);
