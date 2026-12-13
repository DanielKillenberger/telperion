// Run after npm run build. Measure actual foliage seats through telperion/three.
import { TreeEngine, presetById, leafTransform, leafWords } from 'telperion';
import { buildThreeTree } from 'telperion/three';
const family = presetById('weeping-willow');
family.skeleton.seed = 42;
const engine = await TreeEngine.create();
const output = engine.build(family, { surface: true, foliage: true, motion: true });
const tree = buildThreeTree(output, family);
const { foliage, motion } = output;
const leaves = Array.from(foliage.limbIds, (id, i) => {
  const m = leafTransform(leafWords(foliage.leaves, i), foliage.reference);
  return { id, pos: [m[12], m[13], m[14]] };
});
console.log(tree.children.length, 'meshes', leaves.length, 'seats', motion.limbCount, 'limbs');
function sample(frame) {
  for (let k = frame; k < frame + 90; k++) tree.updateMotion(k / 60);
  const moved = leaves.map(({ id, pos }) => {
    const point = tree.deformPoint(id, pos);
    return Math.hypot(...point.map((v, k) => v - pos[k]));
  }).sort((a, b) => a - b);
  console.log('median and max displacement (m)', moved[moved.length >> 1], moved.at(-1));
}
tree.setWind(0.7);
sample(1);
tree.setWind(0);
const limb = motion.limbs.filter(l => l.order === 1)
  .sort((a,b) => b.tipRest[0] - a.tipRest[0])[0];
tree.setContacts([{centre: limb.tipRest, radius: 0.5, push: [0, 0, 2]}]);
sample(91);
tree.dispose();
engine.dispose();
