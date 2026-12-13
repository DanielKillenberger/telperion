import { expect, it } from "vitest";
import { createServer } from "node:http";
import { once } from "node:events";
import { bridge } from "./studio-bridge.mjs";

it("pairs one exact Studio origin and local dev with a fresh session code",async()=>{
  const site="https://studio.example.org";
  let code;
  const handler=bridge("test",site,message=>code=message.split(" ").at(-1));
  const server=createServer(handler).listen(0,"127.0.0.1");
  await once(server,"listening");
  const url="http://127.0.0.1:"+server.address().port+"/__fit";
  const post=async (origin,token=code,method="POST")=>fetch(url,{method,headers:{Origin:origin,Authorization:"Bearer "+token}});
  try {
    for(const origin of ["null","http://localhost.attacker:5173",site+".evil","http://studio.example.org"]) {
      const res=await post(origin);
      expect(res.status).toBe(403);
      expect(res.headers.has("access-control-allow-origin")).toBe(false);
    }
    expect((await post(site,"bad")).status).toBe(403);
    expect((await post(site,code,"OPTIONS")).status).toBe(204);
    for(const origin of [site,"http://localhost:5173","http://127.0.0.1:5173"]) {
      const res=await post(origin);
      expect(res.status).toBe(400); // valid pairing, deliberately malformed body
      expect(res.headers.get("access-control-allow-origin")).toBe(origin);
    }
    bridge("test",site,message=>expect(message).not.toContain(code));
    expect(()=>bridge("../test")).toThrow();
  } finally { server.close(); }
});

it("ships Fit without the server or provider secrets in dist-site",async()=>{
  const { build }=await import("vite");
  const result=await build({configFile:"vite.site.config.ts",logLevel:"error",build:{write:false}});
  const chunks=result.output.filter(file=>file.type==="chunk").map(file=>file.code).join("\n");
  expect(chunks).toContain("capture_view");
  expect(chunks).not.toMatch(/Studio pairing code for|child_process|target\/ci\/tune|\.tune\/|sk-[A-Za-z0-9_-]{20,}|AIza[\w-]{34}/);
});
