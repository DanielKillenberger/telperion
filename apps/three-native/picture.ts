/* The trees' picture as an object of a Three.js scene. Telperion's renderer
 * leaves its trees' colour and depth in two textures, a sample at a time; this
 * lays them over the scene's own opaque things, each sample by its depth, so
 * the game's boxes and the trees hide each other as if one renderer drew both. */
import { BufferGeometry, DepthTexture, ExternalTexture, Float32BufferAttribute, FloatType, HalfFloatType, Mesh, Texture } from "three";
import { MeshBasicNodeMaterial, Node, type NodeBuilder, type WebGPURenderer } from "three/webgpu";
import type { GPUTexture } from "./gpu";
import {
  cameraFar, cameraNear, Discard, Fn, ivec2, perspectiveDepthToViewZ, positionGeometry, screenCoordinate, textureLoad, vec4, viewZToLogarithmicDepth,
} from "three/tsl";

/** WebGPU's own `sample_index`: reading it shades each sample apart. */
class SampleIndex extends Node<"int"> {
  constructor() { super("int"); }
  generate(builder: NodeBuilder) {
    return `i32( ${(builder as unknown as { getBuiltin(name: string, property: string, type: string): string }).getBuiltin("sample_index", "sampleIndex", "u32")} )`;
  }
}

/** Three.js counts a texture's samples from its render target, and an external
 * texture has none: a colour one is taken for single-sampled, a depth one for
 * the canvas's count until it is first bound. The texture knows its own. */
export function countSamples(renderer: WebGPURenderer): void {
  const { utils } = renderer.backend as unknown as { utils: { getTextureSampleData(texture: Texture): object } };
  const own = utils.getTextureSampleData.bind(utils);
  utils.getTextureSampleData = texture => {
    const { isExternalTexture, sourceTexture } = texture as unknown as { isExternalTexture?: boolean; sourceTexture?: GPUTexture };
    if (!isExternalTexture || !sourceTexture) return own(texture);
    const samples = sourceTexture.sampleCount;
    return { samples, primarySamples: samples, isMSAA: false };
  };
}

/** A browser texture as Three.js reads it, with nothing of its own to upload. */
export function external(source: GPUTexture): Texture {
  const texture = new ExternalTexture(source);
  texture.type = HalfFloatType;
  return texture;
}

export function externalDepth(source: GPUTexture): DepthTexture {
  const texture = new DepthTexture(source.width, source.height, FloatType);
  return Object.assign(texture, { isExternalTexture: true, sourceTexture: source });
}

export class TreePicture extends Mesh<BufferGeometry, MeshBasicNodeMaterial> {
  private shown: GPUTexture | undefined;

  constructor(private readonly renderer: WebGPURenderer) {
    const triangle = new BufferGeometry();
    triangle.setAttribute("position", new Float32BufferAttribute([-1, -1, 0, 3, -1, 0, -1, 3, 0], 3));
    super(triangle, new MeshBasicNodeMaterial());
    countSamples(renderer);
    this.frustumCulled = false;
    this.visible = false;
    // After the game's opaque things, whose depth then keeps hidden samples
    // from being laid down, and before everything see-through.
    this.renderOrder = 1e6;
    this.material.vertexNode = vec4(positionGeometry.xy, 0, 1);
    this.material.fog = false;
  }

  /** Takes the last frame's textures; they are others after a resize. */
  show([colour, depth]: readonly GPUTexture[]): void {
    this.visible = colour !== undefined;
    if (!colour || colour === this.shown) return;
    this.shown = colour;
    const at = ivec2(screenCoordinate.xy), sample = new SampleIndex() as never;
    const [colours, depths] = [external(colour), externalDepth(depth)];
    this.material.depthNode = this.depthAsTheirs(textureLoad(depths, at, sample).x);
    this.material.colorNode = Fn(() => {
      Discard(textureLoad(depths, at, sample).x.greaterThanEqual(1));
      return vec4(textureLoad(colours, at, sample).rgb, 1);
    })();
    this.material.needsUpdate = true;
  }

  /** Our depth, 0 near and 1 far, as the page's own depth buffer keeps it. */
  private depthAsTheirs(depth: Node<"float">) {
    if (this.renderer.reversedDepthBuffer) return depth.oneMinus();
    if (this.renderer.logarithmicDepthBuffer) return viewZToLogarithmicDepth(perspectiveDepthToViewZ(depth, cameraNear, cameraFar), cameraNear, cameraFar);
    return depth;
  }
}
