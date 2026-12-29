/* Written by `cargo run -p telperion-materials --features three --example emit_three` from
 * the reference renderer's own maths (`crates/telperion-materials/src/shaders/three_cone.wgsl`):
 * change that, never this. */
export const CONE_GLSL: string = `const float k_aa=1040.0;const float k_ab=-1048.0;const float k_ac=.8;vec3 k_al(vec3 ad,vec3 ae,float af,float ag){return mix(mix(vec3(.052,.078,.022),ad,af),ae,ag);}
float k_ba(vec2 am,float an,float ao,bool ap){vec2 au=clamp(am,vec2(.0,-1.0),vec2(1.0));float av=mix(mix(.4,.55,ao),1.0,smoothstep(.36,.97,au.x))*(ap?.8:1.0);float aw=au.x+((au.y*au.y)/6.0);float ax=max(an,.012);float ay=smoothstep(.945-ax,.945+ax,aw);float az=smoothstep(.8,.93,aw)*(1.0-ay);return av*(1.0+(((.55*ay)-(.38*az))*clamp(1.0-(4.0*(ax-.012)),.0,1.0)));}
vec3 tree_shut(vec3 bb,vec3 bc,float bd){float bh=length(bc);float bi=(.5*bh)*(1.0-bd);vec4 bj=vec4(bc*(sin(bi)/max(bh,1e-9)),cos(bi));return bb+(2.0*cross(bj.xyz,cross(bj.xyz,bb)+(bj.w*bb)));}
vec3 tree_scale(vec3 bl,vec3 bm,float bn,float bo,vec2 bp,float bq,float br,bool bs){vec3 _cc=k_al(bl,bm,bn,bo);float _cd=k_ba(bp,bq,br,bs);return _cc*mix(_cd,1.0,bn);}`;
export const CONE_WGSL: string = `const k_aa:f32=1040f;const k_ab:f32=-1048f;const k_ac:f32=.8f;fn k_al(ad:vec3f,ae:vec3f,af:f32,ag:f32)->vec3f{return mix(mix(vec3f(.052f,.078f,.022f),ad,af),ae,ag);}
fn k_ba(am:vec2f,an:f32,ao:f32,ap:bool)->f32{let au=clamp(am,vec2f(0f,-1f),vec2(1f));let av=mix(mix(.4f,.55f,ao),1f,smoothstep(.36f,.97f,au.x))*select(1f,.8f,ap);let aw=au.x+((au.y*au.y)/6f);let ax=max(an,.012f);let ay=smoothstep(.945f-ax,.945f+ax,aw);let az=smoothstep(.8f,.93f,aw)*(1f-ay);return av*(1f+(((.55f*ay)-(.38f*az))*saturate(1f-(4f*(ax-.012f)))));}
fn tree_shut(bb:vec3f,bc:vec3f,bd:f32)->vec3f{let bh=length(bc);let bi=(.5f*bh)*(1f-bd);let bj=vec4f(bc*(sin(bi)/max(bh,.000000001f)),cos(bi));return bb+(2f*cross(bj.xyz,cross(bj.xyz,bb)+(bj.w*bb)));}
fn tree_scale(bl:vec3f,bm:vec3f,bn:f32,bo:f32,bp:vec2f,bq:f32,br:f32,bs:bool)->vec3f{let _cc=k_al(bl,bm,bn,bo);let _cd=k_ba(bp,bq,br,bs);return _cc*mix(_cd,1f,bn);}`;
