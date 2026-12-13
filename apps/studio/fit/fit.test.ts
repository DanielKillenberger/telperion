import { afterEach, describe, expect, it, vi } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import { applyPatch, branch, guardedOverrides, uncited, execute, getDials, loop, type Tools } from "./tools";
import { exchange, pkce, providers, router } from "./providers";
import { fromRecipe, recipe } from "../trees";
import { rendered } from "./session";

afterEach(()=>vi.unstubAllGlobals());
const base=OPENING_PARAMS;
const path="/traits/form/shootMaxM";
const wood="/traits/wood/rhoDry";
describe("Fit",()=>{
  it("admits only live typed values and requires sources",()=>{
    const [row]=getDials(base,path);
    expect(row.value).toBe(base.family.traits.form.shootMaxM);
    expect(row.unit).toBeTruthy();
    expect(row.dormant).toBeDefined();
    expect(()=>applyPatch(base,{[path]:row.high+1})).toThrow("out-of-bounds");
    expect(()=>applyPatch(base,{[path]:true})).toThrow("wrong-kind");
    expect(()=>applyPatch(base,{[wood]:600})).toThrow("unsourced");
    expect(()=>applyPatch(base,{"/__proto__/x":1})).toThrow("unknown-row");
    expect(()=>applyPatch(base,{"/age":5})).toThrow("brief-row");
  });
  it("carries the citation on its branch and leaves the original intact",()=>{
    const steps=[branch([],0,base,"start")];
    const {params,rows}=applyPatch(base,{[wood]:600},"paper");
    steps.push(branch(steps,0,params,"Fit",rows));
    steps.push(branch(steps,0,applyPatch(base,{[path]:1}).params,"Studio"));
    expect(steps[1].rows[wood]).toBe("paper");
    expect(steps[2].rows).toEqual({});
    expect(steps[2].parent).toBe(0);
    expect(steps[1].params.family.traits.wood.rhoDry).toBe(600);
    expect(steps[2].params.family.traits.wood.rhoDry).toBe(base.family.traits.wood.rhoDry);
  });
  it("routes every turn through one contract, including failures and live images",async()=>{
    let head=0;
    const steps=[branch([],0,base,"Start")];
    const tools:Tools={head:()=>head,params:()=>steps[head].params,
      async apply(params,rows){steps.push(branch(steps,head,params,"Fit",rows)); head++;},
      async capture(){return "view"+head;}, async revert(step){head=step;}};
    const calls=[{tool:"get_dials",filter:path},{tool:"apply_patch",set:{[wood]:600}},
      {tool:"apply_patch",set:{[path]:1}},{tool:"capture_view"},{tool:"revert_to_step",step:0},{text:"Done"}];
    const ask=vi.fn(async()=>JSON.stringify(calls.shift()));
    const say=vi.fn();
    await loop(tools,["Research"],["photo"],ask,say,new AbortController().signal);
    expect(ask).toHaveBeenNthCalledWith(5,expect.stringContaining("unsourced"),["photo","view1"]);
    expect(steps[1].set).toEqual({[path]:1});
    expect(head).toBe(0);
    expect(say).toHaveBeenLastCalledWith("Done");
    await expect(execute({tool:"capture_view"},tools,1)).rejects.toThrow("stale-step");
  });
  it("waits for a delayed render and refuses stale frames on failure",async()=>{
    vi.stubGlobal("requestAnimationFrame",(cb:()=>void)=>queueMicrotask(cb));
    let count=0;
    const stage={working:base,stats:null,error:null,busy:false,canvas:null};
    const result=await rendered(base,()=>++count<4 ? {...stage,working:null} : stage);
    expect(result).toBe(stage);
    expect(count).toBeGreaterThan(4);
    await expect(rendered(base,()=>({...stage,error:"relation"}))).rejects.toThrow("build-refused");
  });
  it("uses a fresh S256 challenge, refuses forged state before exchange",async()=>{
    const oauth=router.oauth!;
    const pending=await pkce(oauth,"https://example.org/");
    const hash=await crypto.subtle.digest("SHA-256",new TextEncoder().encode(pending.verifier));
    expect(pending.url.searchParams.get("code_challenge")).toBe(Buffer.from(hash).toString("base64url"));
    expect(pending.url.href).not.toContain(pending.verifier);
    expect((await pkce(oauth,"https://example.org/")).state).not.toBe(pending.state);
    const fetch=vi.fn(async()=>Response.json({key:"session-only"}));
    vi.stubGlobal("fetch",fetch);
    const query=new URLSearchParams({code:"sample",state:"forged"});
    await expect(exchange(oauth,pending,query)).rejects.toThrow("Invalid");
    expect(fetch).not.toHaveBeenCalled();
    query.set("state",pending.state);
    expect(await exchange(oauth,pending,query)).toBe("session-only");
    expect(fetch).toHaveBeenCalledWith(oauth.exchange,expect.objectContaining({body:expect.stringContaining(pending.verifier)}));
  });
  it.each(providers)("sends images and credentials directly to $name",async p=>{
    const fetch=vi.fn(async()=>Response.json({choices:[{message:{content:"ok"}}],content:[{type:"text",text:"ok"}]}));
    vi.stubGlobal("fetch",fetch);
    expect(await p.complete({key:"test-only",model:p.model,prompt:"message",photos:["data:image/png;base64,abc"],
      signal:new AbortController().signal})).toBe("ok");
    expect(fetch).toHaveBeenCalledWith(expect.stringMatching(/^https:\/\//),expect.objectContaining({
      redirect:"error",body:expect.stringContaining("abc"),
    }));
  });
});

it("clears optional rows without treating null as zero or a missing patch",()=>{
  const path="/supernatural/material/leafFrontRed";
  const set=applyPatch(base,{[path]:0.5}).params;
  const cleared=applyPatch(set,{[path]:null}).params;
  expect(getDials(cleared,path)[0].value).toBeNull();
  expect(branch([branch([],0,set,"set")],0,cleared,"clear").set).toEqual({[path]:null});
  expect(()=>applyPatch(base,{"/traits/form/shootMaxM":null})).toThrow("wrong-kind");
});

it("requires a new citation when a saved recipe reintroduces a wood override",()=>{
  const {params,rows}=applyPatch(base,{[wood]:600},"paper");
  const restored=fromRecipe(recipe(params));
  expect(guardedOverrides(restored)).toEqual([wood]);
  expect(guardedOverrides(fromRecipe("?species=european-beech"))).toEqual([]);
  const old=branch([],0,params,"Fit",rows);
  const link=branch([old],0,restored,"Restored");
  expect(uncited(link)).toEqual([wood]);
  const cited=branch([old,link],1,restored,"Studio",rows);
  expect(cited.set).toEqual({});
  expect(uncited(cited)).toEqual([]);
});
