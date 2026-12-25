/* The game's side of the picture, all Three.js: a ground, boxes that move
 * among the trees, a sun and a sky. */
import {
  BoxGeometry, Color, DirectionalLight, HemisphereLight, Mesh, MeshStandardMaterial, PlaneGeometry, Scene,
} from "three";

export interface Stage { scene: Scene; sun: DirectionalLight; sky: HemisphereLight; boxes: Mesh[]; move(seconds: number): void }

const COLOURS = [0xc8402a, 0x2f6fb5, 0xe0a030, 0xe8e4da];
const sizeOf = (i: number) => 1.2 + (i % 4) * 0.6;

export function stage(count: number, reach: number): Stage {
  const scene = new Scene();
  scene.background = new Color(0.5, 0.64, 0.82);
  const sun = new DirectionalLight(0xfff0d8, 7), sky = new HemisphereLight(0xc4d8ff, 0x4a4433, 1.6);
  sun.position.set(60, 75, 45);
  const ground = new Mesh(new PlaneGeometry(4000, 4000).rotateX(-Math.PI / 2), new MeshStandardMaterial({ color: 0x46552f, roughness: 1 }));
  ground.receiveShadow = true;
  const boxes = Array.from({ length: count }, (_, i) => {
    const size = sizeOf(i);
    const box = new Mesh(new BoxGeometry(size, size, size), new MeshStandardMaterial({ color: COLOURS[i % COLOURS.length], roughness: 0.6 }));
    box.castShadow = box.receiveShadow = true;
    return box;
  });
  scene.add(ground, sun, sun.target, sky, ...boxes);
  // Rings through the wood, some rolling, some flying.
  const move = (seconds: number) => boxes.forEach((box, i) => {
    const ring = 5 + (reach - 5) * (i / Math.max(1, count)), turn = seconds * (3 / ring) * (i % 2 ? 1 : -1) + i * 2.4;
    box.position.set(ring * Math.cos(turn), sizeOf(i) / 2 + (i % 3) * 2.5, ring * Math.sin(turn));
    box.rotation.y = -turn;
  });
  move(0);
  return { scene, sun, sky, boxes, move };
}
