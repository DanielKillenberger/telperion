import {createHash} from "node:crypto";
import {readFileSync} from "node:fs";
import {pathToFileURL} from "node:url";
import {resolve} from "node:path";
const {TreeEngine, ORDINARY, PRESETS}=await import(pathToFileURL(resolve(process.argv[2])));
const wasm=readFileSync(process.argv[3]);
function digest(output) {
  const h=createHash("sha256");
  function append(x) {
    if (ArrayBuffer.isView(x)) h.update(String(x.byteLength)).update(x);
    else if (x && typeof x==="object") for(const key of Object.keys(x).sort())append(x[key]);
  }
  append(output);
  return h.digest("hex");
}
for(const family of [ORDINARY,...PRESETS]) {
  family.skeleton.seed=42;
  const engine=await TreeEngine.create(wasm);
  const options={surface:true,foliage:true,structure:true};
  const result=engine.build(family,options);
  console.log(family.id??"ordinary",digest(result));
  if(family.id==="yoshino-cherry"&&family.bloom.corollaFusion===0){
    family.bloom.corollaFusion=.5;
    family.bloom.bilateralSymmetry=1;
    family.bloom.lowerLipScale=.75;
    const changed=engine.build(family,options);
    if(!changed.organ||digest(result.organ)===digest(changed.organ)) throw Error("missing active corolla");
  }
}
