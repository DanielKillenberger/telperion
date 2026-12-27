// Draws each tree's library card with the Studio's own portrait painter.
//   npm run build && node scripts/tree-check/card.mjs <run>
import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync, unlinkSync, writeFileSync } from 'node:fs';
import { registerHooks } from 'node:module';

registerHooks({
  resolve(name, context, next) {
    try {
      return next(name, context);
    } catch (error) {
      if (/^\.\.?\//.test(name) && context.parentURL?.endsWith('.ts')) return next(`${name}.ts`, context);
      throw error;
    }
  },
});
const { painter } = await import('../mcp-seed-library.mjs');
const { initializeTreeCore } = await import('../../dist/telperion.js');

const run = process.argv[2];
const paint = await painter();
const engine = await initializeTreeCore();
for (const tree of JSON.parse(readFileSync(`${run}/trees.json`, 'utf8'))) {
  const card = `${run}/drawn/${tree.item}/card`;
  if (existsSync(`${card}.jpg`)) continue;
  try {
    const family = structuredClone(tree.families[0]);
    family.skeleton.seed = tree.seeds[0];
    writeFileSync(`${card}.webp`, (await paint.draw(engine.open(family))).image);
    execFileSync('magick', [`${card}.webp`, '-quality', '88', `${card}.jpg`]);
    unlinkSync(`${card}.webp`);
    console.log(tree.item, 'card');
  } catch (error) {
    console.log(tree.item, 'NO CARD', String(error.message ?? error).slice(0, 200));
  }
}
await paint.close();
