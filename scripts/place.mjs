import { randomUUID } from 'node:crypto';
import { mkdirSync, renameSync, writeFileSync } from 'node:fs';
import { dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

/** Writes a generated file whole: beside its place, then renamed into it, so
 * a test that reads the file during a build sees the old one or the new one.
 * @param {string | URL} path @param {string | Uint8Array} content */
export function place(path, content) {
  const file = path instanceof URL ? fileURLToPath(path) : path;
  const beside = `${file}.${randomUUID()}.tmp`;
  mkdirSync(dirname(file), { recursive: true });
  writeFileSync(beside, content);
  renameSync(beside, file);
}
