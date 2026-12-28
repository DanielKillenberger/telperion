import { afterEach, describe, expect, it, vi } from "vitest";
import { OPENING_PARAMS } from "@telperion/render/params";
import { applyPatch, branch, guardedOverrides, uncited, execute, getParameters, loop, type Tools } from "./tools";
import { ALIASES, dormantNow, searchParameters, stem, words } from "./parameter-search";
import { shownRows } from "@telperion/render/rows";
import { exchange, pkce, providers, router } from "./providers";
import { fromRecipe, recipe } from "../trees";
import { rendered } from "./session";

afterEach(()=>vi.unstubAllGlobals());
const base=OPENING_PARAMS;
const path="/traits/form/shootMaxM";
const wood="/traits/wood/rhoDry";
describe("Fit",()=>{
  it("admits only live typed values and requires sources",()=>{
    const [row]=getParameters(base,path);
    expect(row.value).toBe(base.family.traits.form.shootMaxM);
    expect(row.unit).toBeTruthy();
    expect(row.dormant).toBeDefined();
    expect(()=>applyPatch(base,{[path]:row.high+1})).toThrow("out-of-bounds");
    expect(()=>applyPatch(base,{[path]:true})).toThrow("wrong-kind");
    expect(()=>applyPatch(base,{[wood]:600})).toThrow("unsourced");
    expect(()=>applyPatch(base,{"/__proto__/x":1})).toThrow("unknown-row");
    expect(()=>applyPatch(base,{"/material/plateElongation":1})).toThrow("is now /material/plateStretch");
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
    const calls=[{tool:"get_parameters",filter:path},{tool:"apply_patch",set:{[wood]:600}},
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
  expect(getParameters(cleared,path)[0].value).toBeNull();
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

describe("Parameter search",()=>{
  const top=(query:string,n=5)=>searchParameters(base,{query,limit:n}).rows.map(r=>r.path);
  it("splits paths and sentences into words and drops plural and participle endings",()=>{
    expect(words("/traits/wood/storageParenchyma")).toEqual(["traits","wood","storage","parenchyma"]);
    expect(words("Multi-stem, BASAL  reiteration (0…1), in m")).toEqual(["multi","stem","basal","reiteration","0","1","in","m"]);
    expect(["buttresses","peeling","leaves","roots","densities","weeping","buttress","moss"].map(stem))
      .toEqual(["buttress","peel","leaf","root","density","weep","buttress","moss"]);
  });
  it.each([
    ["bottle trunk parenchyma","/traits/wood/storageParenchyma"],
    ["multi stem basal","/traits/form/basitony"],
    ["plank buttress root","/traits/roots/buttress"],
    ["peeling bark","/material/peelCurl"],
    ["leaf translucency","/material/transmissionStrength"],
    ["buttresses","/traits/roots/buttress"],
    ["basitony","/traits/form/basitony"],
    ["PARENCHYMA","/traits/wood/storageParenchyma"],
    ["branch angle","/traits/form/lateralAngleTarget"],
    ["lichen","/material/lichenScale"],
    ["lenticels","/material/lenticelDensity"],
  ])("ranks %s first on %s",(query,path)=>expect(top(query,1)).toEqual([path]));
  it.each([
    ["weeping droop",["/traits/form/twigDroopLo","/traits/form/twigDroopHi"],4],
    ["wood density",["/traits/wood/rhoDry","/traits/wood/rhoGreen"],3],
    ["flower blossom",["/bloom/open","/bloom/petalCup"],2],
    ["root flare",["/surface/flareRadius","/surface/flareFalloff","/surface/flareDepth"],3],
    ["translucent leaves",["/material/transmissionStrength","/material/diffuseTransmission"],6],
    ["pendulous twigs",["/traits/form/twigDroopLo","/traits/form/twigDroopHi"],4],
    ["collar",["/traits/form/basitony","/traits/roots/buttress"],8],
    ["bark",["/material/barkRed"],25],
    ["leaf",["/material/leafFrontRed"],25],
    ["fluting",["/surface/cambialFluting"],3],
    ["musclewood",["/surface/cambialFluting"],3],
    ["sinew",["/surface/cambialFluting"],3],
    ["spiral grain",["/surface/spiralGrain"],3],
    ["twisted trunk",["/surface/spiralGrain"],5],
  ])("finds %s among the first rows",(query,paths,n)=>expect(top(query,n)).toEqual(expect.arrayContaining(paths)));
  it("answers in one call what paging the table takes eight for",()=>{
    const pages=Math.ceil(getParameters(base).length/60);
    expect(pages).toBe(8);
    const found=searchParameters(base,{query:"peeling bark"});
    expect(found.returned).toBe(25);
    expect(found.rows.slice(0,4).map(r=>r.path)).toEqual(["/material/peelCurl","/material/peelRed","/material/peelGreen","/material/peelBlue"]);
    expect(found.groups).toEqual(expect.arrayContaining([{name:"bark",count:128}]));
    expect(searchParameters(base,{query:"zzzz qqqq"})).toEqual({total_matches:0,returned:0,groups:[],rows:[]});
    const metres=searchParameters(base,{query:"m",limit:60});
    expect(metres.total_matches).toBeLessThan(getParameters(base).length);
    expect(metres.rows.filter(r=>r.unit==="m").length).toBeGreaterThan(30);
    expect(searchParameters(base,{}).total_matches).toBe(getParameters(base).length);
  });
  it("puts a row answering to every word before one answering to some, whatever their scores",()=>{
    // Each pair: a row holding both words, if only in its meaning, group or dormancy, and a row whose key holds one.
    for (const [query,both,one] of [["curl blade","/element/card","/bloom/petalCurl"],
      ["curl bark","/material/peelGreen","/element/curl"],["peel lichen","/material/plateEdgeShape","/material/peelCurl"]]) {
      const found=top(query,60);
      expect(found).toContain(one);
      expect(found.indexOf(both)).toBeGreaterThanOrEqual(0);
      expect(found.indexOf(both)).toBeLessThan(found.indexOf(one));
    }
    expect(top("peel lichen",1)).toEqual(["/material/plateEdgeShape"]);
  });
  it("reads no row or species from itself: every alias is a word the catalogue uses",()=>{
    const used=new Set(shownRows().flatMap(p=>words(p.path+" "+p.meaning)).map(stem));
    for (const [key,also] of Object.entries(ALIASES)) {
      expect([...used].some(w=>w.startsWith(key))).toBe(false);
      for (const w of also) expect(used).toContain(w);
    }
  });
  it("judges dormancy from the catalogue's own condition and leaves the rest awake",()=>{
    const family=base.family;
    expect(dormantNow(family,"/supernatural/bloom/droop")).toBe(true);
    expect(dormantNow(applyPatch(base,{"/supernatural/enabled":true}).params.family,"/supernatural/bloom/droop")).toBe(false);
    const glow=applyPatch(base,{"/material/transmissionStrength":0}).params.family;
    expect(dormantNow(glow,"/material/transmissionRed")).toBe(true);
    expect(dormantNow(applyPatch(base,{"/material/transmissionStrength":0.5}).params.family,"/material/transmissionRed")).toBe(false);
    expect(dormantNow(family,"/traits/form/twigDroopHi")).toBe(false);
    // A condition may name its row with dots: `canopy.shootRadius` zero.
    expect(dormantNow(applyPatch(base,{"/canopy/shootRadius":0}).params.family,"/radii/trunkRadius")).toBe(true);
    expect(dormantNow(applyPatch(base,{"/canopy/shootRadius":0.01}).params.family,"/radii/trunkRadius")).toBe(false);
    // "no flowering" names no row, so it is not judged.
    expect(dormantNow(family,"/bloom/open")).toBe(false);
    const shedding = {"/material/peelCurl":1,"/material/ridgeScale":0.04,"/material/plateCellScale":0.05};
    expect(dormantNow(applyPatch(base,shedding).params.family,"/material/peelEarlyRed")).toBe(true);
    expect(dormantNow(applyPatch(base,{...shedding,"/material/barkShedding":1}).params.family,"/material/peelEarlyRed")).toBe(false);
    const judged=shownRows().filter(p=>p.applies).filter(p=>
      dormantNow(family,p.path) || dormantNow(applyPatch(base,{"/supernatural/enabled":true}).params.family,p.path)).length;
    expect(judged).toBeGreaterThan(100);
  });
  it("matches get_parameters filters whatever the case, and several words together",()=>{
    const paths=(filter:string)=>getParameters(base,filter).map(r=>r.path);
    expect(paths("/traits/wood/")).toHaveLength(28);
    expect(paths("bark")).toHaveLength(128);
    expect(paths("bark")).toEqual(expect.arrayContaining(["/material/leafFormVariation","/material/leafChromaVariation","/material/leafBackPubescence"]));
    expect(paths("BARK")).toEqual(paths("bark"));
    // Several words read meanings too: two plate rows speak of peel, and long fibres sleep where a bark curls.
    expect(paths("peel curl")).toEqual(["/material/peelCurl","/material/barkFibre","/material/barkShedding"]);
    expect(paths("bark PEEL")).toEqual(["/material/plateStretch","/material/plateEdgeShape","/material/peelCurl","/material/peelRed","/material/peelGreen","/material/peelBlue","/material/barkFibre","/material/barkShedding",
      "/material/peelEarlyRed","/material/peelEarlyGreen","/material/peelEarlyBlue","/material/peelLateRed","/material/peelLateGreen","/material/peelLateBlue"]);
    expect(paths("leaf length")).toEqual(expect.arrayContaining(["/canopy/leafBaseLength","/canopy/rachisLength"]));
    expect(paths("multi-stem coppice")).toEqual(["/traits/form/basitony"]);
    expect(paths("coppice")).toEqual(["/traits/form/basitony"]);
    expect(paths("no-such-row")).toEqual([]);
  });
});
