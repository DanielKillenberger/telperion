// Run from this directory under telperion-heavy before the live replay.
import {execFileSync} from "node:child_process";
for(const target of ["wasm:build","render:build"])execFileSync("npm",["run",target],{cwd:"../../..",stdio:"inherit"});
import assert from "node:assert/strict";
import {readFileSync,writeFileSync} from "node:fs";

const {instance:{exports:e}}=await WebAssembly.instantiate(
  readFileSync("../../../target/wasm32-unknown-unknown/release/telperion_wasm.wasm"),
  {env:{now:()=>performance.now()}});
const metadata=()=>JSON.parse(new TextDecoder().decode(
  new Uint8Array(e.memory.buffer,e.metadata_ptr(),e.metadata_len())));
assert.equal(e.catalogue(),0);
const catalogue=metadata();
const inputs=JSON.parse(readFileSync("probes.json"));
const native={"4":1116,"4a":768,"4z":3968,"5":62,"5z":1152,"12":1330,"12a":3840,"12z":3584};
for(const [key,[id,patch]] of Object.entries(inputs)){
  const family=structuredClone(catalogue.find(p=>p.id===id).family);
  assert.equal(family.canopy.branchRosette,0);
  for(const [path,value] of Object.entries(patch)){
    const parts=path.split("/").slice(1);
    const leaf=parts.pop();
    parts.reduce((o,k)=>o[k],family)[leaf]=value;
  }
  family.canopy.branchRosette=1;
  const outputs={surface:true,foliage:true,motion:true,field:{n:16,limbOrder:2}};
  const bytes=new TextEncoder().encode(JSON.stringify({family,outputs}));
  assert.equal(e.request_alloc(bytes.length),0);
  new Uint8Array(e.memory.buffer,e.request_ptr(),bytes.length).set(bytes);
  const status=e.build();
  const m=metadata();
  console.log(key,status,m.instances,m.leavesPlanned,m.foliageBounds);
  assert.equal(status,0,JSON.stringify(m));
  assert.equal(m.instances,native[key]);
  assert.equal(m.leavesPlanned,m.leavesPlaced);
  assert.equal(e.buffer_len(31),m.instances);
  const words=new Uint8Array(e.memory.buffer,e.buffer_ptr(5),e.buffer_len(5)*4);
  writeFileSync("raw/wasm-"+key+".words",words);
  assert.ok(readFileSync("raw/after-"+key+".words").equals(words),key+" packed placements");
  e.release();
}
