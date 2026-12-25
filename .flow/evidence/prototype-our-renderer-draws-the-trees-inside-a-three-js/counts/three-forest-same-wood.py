p='apps/three-forest/main.ts'; t=open(p).read()
t=t.replace('const asked =','import { wood } from "../three-native/grove";\nconst asked =',1)
t=t.replace('''const MIX: [string, number, number, number][] = asked''','''const WOOD = asked.has("wood") ? wood(Number(asked.get("wood")), 16) : [];
const KINDS = ["silver-birch", "european-beech", "norway-spruce", "oregon-white-oak"], AGES = [15, 25, 35, 45, 55];
const MIX: [string, number, number, number][] = WOOD.length ? KINDS.flatMap(k => AGES.map((a, i) => [k, a, i, 1] as [string, number, number, number])) : asked''',1)
t=t.replace('''  MIX.forEach(([, , , count], model) => {''','''  for (const tree of WOOD) {
    const model = KINDS.indexOf(tree.preset) * AGES.length + AGES.reduce((b, a, i) => Math.abs(a - tree.age) < Math.abs(AGES[b] - tree.age) ? i : b, 0);
    forest.plant(model, new Matrix4().compose(at.set(tree.x, 0, tree.z), turn.setFromAxisAngle(up, tree.yaw), size.setScalar(1)));
  }
  if (WOOD.length) return;
  MIX.forEach(([, , , count], model) => {''',1)
t=t.replace('''[[0, 60, 175], [0, 0, 60]];''','''WOOD.length ? [[0, 95, 150], [0, 0, 0]] : [[0, 60, 175], [0, 0, 60]];''',1)
t=t.replace('''[[0, 1.7, 0], [30, 5, -60]]''','''WOOD.length ? [[1, 1.7, 13], [-4, 4, -40]] : [[0, 1.7, 0], [30, 5, -60]]''',1)
open(p,'w').write(t)
