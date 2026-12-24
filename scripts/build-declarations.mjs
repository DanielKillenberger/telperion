import { existsSync, readdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

/* The declarations tsc wrote to dist name each other as the source does,
 * without a file extension. A project with `module: nodenext` reads no such
 * import, so each gets the `.js` its file is known by there. */
const dist = fileURLToPath(new URL('../dist', import.meta.url));
for (const file of readdirSync(dist, { recursive: true }).filter(name => name.endsWith('.d.ts')).map(name => join(dist, name))) {
  writeFileSync(file, readFileSync(file, 'utf8').replace(/(\bfrom |\bimport\()"(\.[^"]+?)(?:\.js)?"/g, (_, before, path) => {
    if (!existsSync(join(dirname(file), `${path}.d.ts`))) throw Error(`${file} imports ${path}, which has no declarations in dist`);
    return `${before}"${path}.js"`;
  }));
}
