/* The bend a moving tree is drawn with: the limbs' poses as a float texture,
 * five texels a limb, and the vertex code that carries each wood vertex and
 * each placement by its limb's pose.
 *
 * The GLSL is `eval_limb` of the reference renderer's `wind.wgsl`, statement
 * for statement, applied as `wood.wgsl` and `foliage.wgsl` apply it: a wood
 * vertex is moved and its normal turned; a placement is moved and turned
 * whole, about its seat: a flower's is its inflorescence's. `deformPoint` in `telperion` is the same cantilever
 * on the CPU. */
import { DataTexture, FloatType, RGBAFormat, type IUniform, type Material } from "three";
import { POSE_FLOATS } from "telperion";

/** What every material of one moving tree reads: the poses, and whether any
 * limb is off rest. While none is, the tree draws exactly as a still one. */
export interface BendUniforms {
  telperionPoses: IUniform<DataTexture>;
  telperionMoving: IUniform<boolean>;
}

/** The poses as a texture `POSE_FLOATS / 4` texels wide and one limb a row,
 * read texel by texel, so no uniform array bounds the limbs. It wraps
 * `poses` itself, so the caller hands it an array nothing else writes:
 * rewriting the array and marking the texture is an upload. */
export function poseTexture(poses: Float32Array): DataTexture {
  const texture = new DataTexture(poses, POSE_FLOATS / 4, poses.length / POSE_FLOATS, RGBAFormat, FloatType);
  texture.needsUpdate = true;
  return texture;
}

const DECLARATIONS = /* glsl */ `
uniform sampler2D telperionPoses;
uniform bool telperionMoving;
attribute uint aLimbId;
attribute vec3 aSeat;

vec3 telperionRotate(vec4 q, vec3 v) {
	vec3 t=2.0*cross(q.xyz, v);
	return v + q.w*t + cross(q.xyz, t);
}

vec4 telperionTurn(vec3 r) {
	float angle=length(r);
	if (angle < 1e-5) return normalize(vec4(0.5*r, 1.0));
	float halfAngle=0.5*angle;
	return vec4(r*(sin(halfAngle)/angle), cos(halfAngle));
}

vec4 telperionCompose(vec4 a, vec4 b) {
	return vec4(
		a.w*b.x + a.x*b.w + a.y*b.z - a.z*b.y,
		a.w*b.y - a.x*b.z + a.y*b.w + a.z*b.x,
		a.w*b.z + a.x*b.y - a.y*b.x + a.z*b.w,
		a.w*b.w - a.x*b.x - a.y*b.y - a.z*b.z
	);
}

// Where this vertex's limb carries the rest point, and the rotation there.
void telperionLimb(vec3 point, out vec3 moved, out vec4 turned) {
	int limb=min(int(aLimbId), textureSize(telperionPoses, 0).y - 1);
	vec4 baseRest=texelFetch(telperionPoses, ivec2(0, limb), 0);
	vec3 baseWorld=texelFetch(telperionPoses, ivec2(1, limb), 0).xyz;
	vec4 baseQuat=texelFetch(telperionPoses, ivec2(2, limb), 0);
	vec4 dirW=texelFetch(telperionPoses, ivec2(3, limb), 0);
	vec3 dir=dirW.xyz;
	vec4 bendRow=texelFetch(telperionPoses, ivec2(4, limb), 0);
	vec3 bend=bendRow.xyz;
	vec3 rel=point - baseRest.xyz;
	float along=dot(rel, dir);
	float s=clamp((dirW.w < 0.0 ? point.y : along)*baseRest.w, 0.0, 1.0);
	vec3 axial=dir*along;
	vec4 tangent=telperionTurn(bend*s);
	vec3 local=telperionRotate(telperionTurn(bend*(0.5*s)), axial) + telperionRotate(tangent, rel - axial);
	moved=baseWorld + telperionRotate(baseQuat, local);
	turned=telperionCompose(baseQuat, tangent);
	if (bendRow.w > 0.0 && point.y < bendRow.w) {
		float w=smoothstep(0.0, bendRow.w, point.y);
		moved=mix(point, moved, w);
		turned=normalize(mix(vec4(0.0, 0.0, 0.0, 1.0), turned, w));
	}
}
`;

/* Three.js applies `instanceMatrix` after these chunks, so a placement's
 * move and turn are written in the element's own space: with `m` the
 * matrix's rotation and its scale along each axis, `m^-1` is its transpose
 * over the scales squared, and a normal is divided by those first. */
const LIMB = /* glsl */ `
	vec3 telperionMoved = position;
	vec4 telperionTurned = vec4( 0.0, 0.0, 0.0, 1.0 );
	#ifdef USE_INSTANCING
		mat3 telperionPlaced = mat3( instanceMatrix );
		vec3 telperionScales = max( vec3( dot( telperionPlaced[ 0 ], telperionPlaced[ 0 ] ), dot( telperionPlaced[ 1 ], telperionPlaced[ 1 ] ), dot( telperionPlaced[ 2 ], telperionPlaced[ 2 ] ) ), 1e-20 );
		vec3 telperionAt = instanceMatrix[ 3 ].xyz;
		vec3 telperionSeat = dot( aSeat, aSeat ) > 0.0 ? aSeat : telperionAt;
		if ( telperionMoving ) telperionLimb( telperionSeat, telperionMoved, telperionTurned );
	#else
		if ( telperionMoving ) telperionLimb( position, telperionMoved, telperionTurned );
	#endif
`;
const NORMAL = /* glsl */ `
	if ( telperionMoving ) {
		#ifdef USE_INSTANCING
			objectNormal = telperionRotate( telperionTurned, telperionPlaced * ( objectNormal / telperionScales ) ) * telperionPlaced;
		#else
			objectNormal = telperionRotate( telperionTurned, objectNormal );
		#endif
	}
`;
const POSITION = /* glsl */ `
	if ( telperionMoving ) {
		#ifdef USE_INSTANCING
			transformed = ( telperionMoved - telperionAt + telperionRotate( telperionTurned, telperionPlaced * transformed + telperionAt - telperionSeat ) ) * telperionPlaced / telperionScales;
		#else
			transformed = telperionMoved;
		#endif
	}
`;

/** The stock vertex shader `source` with the bend written in: after its
 * common block, at the top of `main`, and after the chunks that open the
 * normal and the position. A shader missing one of those is refused by name,
 * since a silent miss would draw a tree that never moves. */
export function bendVertexShader(source: string): string {
  const after = (text: string, anchor: string, code: string) => {
    if (!text.includes(anchor)) throw Error(`The Three.js vertex shader has no "${anchor}" to bend the tree at`);
    return text.replace(anchor, `${anchor}\n${code}`);
  };
  let bent = after(source, "#include <common>", DECLARATIONS);
  bent = after(bent, "void main() {", LIMB);
  bent = after(bent, "#include <beginnormal_vertex>", NORMAL);
  return after(bent, "#include <begin_vertex>", POSITION);
}

/** Makes `material` draw its meshes bent by `uniforms`' poses. Every mesh it
 * draws needs an `aLimbId` attribute; a placement without an `aSeat` moves
 * about its own foot. */
export function bend(material: Material, uniforms: BendUniforms): void {
  material.onBeforeCompile = shader => {
    Object.assign(shader.uniforms, uniforms);
    shader.vertexShader = bendVertexShader(shader.vertexShader);
  };
}

/** Materials that go on drawing what falls off a moving tree in the pose the
 * tree has now, by the tree's own programs, and what lets that go to rest. */
export function stilled({ telperionPoses: { value: { image } }, telperionMoving }: BendUniforms) {
  const now = (image.data as Float32Array).slice(), bent = now.slice(), rest = now.slice(), poses = poseTexture(now);
  const uniforms = { telperionPoses: { value: poses }, telperionMoving: { value: telperionMoving.value } };
  for (let k = 0; k < rest.length; k += POSE_FLOATS) {
    // Where its foot is, its turn and its bend; its foot at rest and its way stay.
    rest.copyWithin(k + 4, k, k + 3);
    // Of the two ways to write no turn, the one nearer to its own.
    rest.set([0, 0, 0, rest[k + 11] < 0 ? -1 : 1], k + 8);
    rest.fill(0, k + 16, k + 19);
  }
  const made = new Map<Material, Material>();
  let had = 0;
  return {
    /** `material`, held so. */
    of<M extends Material | undefined>(material: M): M {
      if (!material || made.has(material)) return material && made.get(material) as M;
      const held = material.clone();
      held.onBeforeCompile = (shader, renderer) => {
        material.onBeforeCompile(shader, renderer);
        Object.assign(shader.uniforms, uniforms);
      };
      held.customProgramCacheKey = () => material.customProgramCacheKey();
      made.set(material, held);
      return held as M;
    },
    /** Lets every limb go `share` of the way to rest. None goes back. */
    springs(share: number): void {
      if (share <= had) return;
      had = share;
      for (let k = 0; k < now.length; k++) now[k] = bent[k] + share * (rest[k] - bent[k]);
      for (let k = 8; k < now.length; k += POSE_FLOATS) {
        const long = Math.hypot(...now.subarray(k, k + 4));
        for (let c = k; c < k + 4; c++) now[c] /= long;
      }
      poses.needsUpdate = true;
    },
    dispose(): void { for (const own of [poses, ...made.values()]) own.dispose(); },
  };
}
