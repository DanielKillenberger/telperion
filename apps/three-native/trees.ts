/* Telperion's own renderer as a part of a Three.js scene: it makes the device,
 * Three.js draws on it, and every tree is grown from its own seed. */
import { MathUtils, type DirectionalLight, type HemisphereLight, type PerspectiveCamera, type Scene, Vector3 } from "three";
import type { WebGPURenderer } from "three/webgpu";
import { loadModule } from "@telperion/render/module";
import { WebForestRenderer } from "@telperion/render/bindings";
import type { GPUDevice, GPUTexture } from "./gpu";
import { TreePicture } from "./picture";
import { SharedSun } from "./shade";

export interface Wind { strength: number; direction: number; gust: number }

const LAMBERT = 1 / Math.PI;

export class NativeTrees {
  picture: TreePicture | undefined;
  wind: Wind = { strength: 0, direction: 45, gust: 0.35 };
  private shade: SharedSun | undefined;
  private row = "";
  private readonly look = new Vector3();
  private readonly from = new Vector3();

  private constructor(readonly forest: WebForestRenderer) {}

  static async create(samples = 4): Promise<NativeTrees> {
    await loadModule();
    return new NativeTrees(await WebForestRenderer.createHosted(samples) as WebForestRenderer);
  }

  /** What the page's `WebGPURenderer` is created with. */
  get device(): GPUDevice { return this.forest.device() as GPUDevice; }

  attach(renderer: WebGPURenderer): TreePicture {
    return this.picture = new TreePicture(renderer);
  }

  resize(width: number, height: number): void { this.forest.resize(width, height); }

  /** One sun over trees and game: what casts a shadow in `scene` stays in
   * the box `field`, and `sun` lights the game's materials through both. */
  shareSun(renderer: WebGPURenderer, scene: Scene, camera: PerspectiveCamera, sun: DirectionalLight, field: readonly number[]): void {
    this.forest.setHostField(new Float64Array(field));
    this.aim(camera);
    this.shade = new SharedSun(renderer, this.forest);
    this.shade.cast(scene);
    renderer.shadowMap.enabled = true;
    sun.castShadow = true;
    Object.assign(sun.shadow, { shadowNode: this.shade.shadowNode });
  }

  /** The game's sun and sky as our scene row. Three.js divides a diffuse
   * surface's light by pi and our shaders do not, so the division is here. */
  light(sun: DirectionalLight, sky: HemisphereLight): void {
    const to = this.from.copy(sun.position).sub(sun.target.position).normalize();
    const rgb = (name: string, colour: { r: number; g: number; b: number }, by: number) =>
      ({ [`${name}Red`]: colour.r * by, [`${name}Green`]: colour.g * by, [`${name}Blue`]: colour.b * by });
    // A hemisphere light is the sky above and the ground's light below.
    const row = JSON.stringify({
      sunAzimuth: MathUtils.euclideanModulo(MathUtils.radToDeg(Math.atan2(to.x, to.z)), 360),
      sunElevation: MathUtils.radToDeg(Math.asin(to.y)),
      ...rgb("sun", sun.color, sun.intensity * LAMBERT),
      ...rgb("skyZenith", sky.color, sky.intensity * LAMBERT),
      ...rgb("skyHorizon", sky.color, sky.intensity * LAMBERT),
      skyGlow: 0, hazeDistance: 0, groundVariation: 0,
      windStrength: this.wind.strength, windDirection: this.wind.direction, windGust: this.wind.gust,
    });
    if (row !== this.row) this.forest.setScene(this.row = row);
  }

  /** Draws the trees for `camera`; call it right before `renderer.render`. */
  draw(scene: Scene, camera: PerspectiveCamera, seconds: number) {
    this.aim(camera);
    if (this.wind.strength > 0) this.forest.setWindTime(seconds);
    this.shade?.cast(scene);
    const stats = JSON.parse(this.forest.draw());
    this.picture?.show(this.forest.picture() as GPUTexture[]);
    return stats;
  }

  private aim(camera: PerspectiveCamera): void {
    camera.updateMatrixWorld();
    camera.getWorldPosition(this.from);
    camera.getWorldDirection(this.look).add(this.from);
    this.forest.setLens(new Float64Array(this.from.toArray()), new Float64Array(this.look.toArray()),
      camera.getEffectiveFOV(), camera.near, camera.far);
  }
}
