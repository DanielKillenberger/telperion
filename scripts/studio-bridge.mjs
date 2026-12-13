// One process pairs one existing session. No command strings, shell or agent credentials.
import { execFile } from "node:child_process";
import { randomBytes } from "node:crypto";
import { mkdtemp, readFile, rm, stat, writeFile } from "node:fs/promises";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { join, resolve } from "node:path";
import { pathToFileURL } from "node:url";
import { promisify } from "node:util";

const run = promisify(execFile);
const local = /^http:\/\/(localhost|127\.0\.0\.1):\d+$/;
export function bridge(session, origin, announce = console.info) {
  if (!/^[a-z][a-z0-9]*(-[a-z0-9]+)*$/.test(session ?? "")) throw Error("Expected tune session name");
  if (origin && (!origin.startsWith("https://") || new URL(origin).origin !== origin))
    throw Error("Specify one exact HTTPS Studio origin");
  const token = randomBytes(24).toString("base64url");
  announce("Studio pairing code for " + session + ": " + token);
  const dir = resolve(".tune", session);
  const bin = resolve(process.env.CARGO_TARGET_DIR ?? "target", "ci/tune");
  async function tune(command, ...args) {
    const { stdout } = await run(bin, ["--root", process.cwd(), command, session, ...args], {
      maxBuffer: 16 * 1024 * 1024,
    }).catch(error => {
      if (error.stdout) return error;
      throw Error("Cannot run target/ci/tune. Build telperion-tune first.");
    });
    const { ok, error, ...result } = JSON.parse(stdout);
    if (!ok) throw Error([error.code, error.path, error.message].filter(Boolean).join(" · "));
    return result;
  }
  async function send({ text, photos, step }) {
    if (typeof text !== "string" || !Array.isArray(photos) || !Number.isSafeInteger(step))
      throw Error("Invalid message");
    const tmp = await mkdtemp(join(tmpdir(), "fit-"));
    try {
      const references = [];
      for (const photo of photos) {
        if (typeof photo !== "string" || !photo.startsWith("data:image/png;base64,")) throw Error("Expected PNG");
        const name = references.length + ".png";
        await writeFile(join(tmp,name), Buffer.from(photo.slice(22), "base64"));
        references.push(name);
      }
      const file = join(tmp,"brief.json");
      await writeFile(file,JSON.stringify({ references }));
      await tune("brief","--brief",file,"--note","Step " + step + " · " + text);
    } finally {
      await rm(tmp,{recursive:true,force:true});
    }
  }
  async function request(body) {
    const head = Number((await readFile(join(dir,"HEAD"),"utf8")).trim());
    const revision = head + "-" + (await stat(join(dir,"ledger.jsonl"))).size;
    switch (body.op) {
      case "sync":
        if (body.revision === revision) return { revision };
        break;
      case "apply_patch": {
        if (body.step !== head) throw Error("stale-step");
        const args = ["--from",String(head),"--metrics-only","--note","Studio"];
        for (const [path,value] of Object.entries(body.set)) {
          if (!/^\/[a-zA-Z0-9_/]+$/.test(path) || !(value === null || typeof value === "boolean" || Number.isFinite(value)))
            throw Error("wrong-kind · " + path);
          args.push("--set",path + "=" + value);
        }
        await tune("patch",...args);
        break;
      }
      case "revert_to_step":
        if (!Number.isSafeInteger(body.step)) throw Error("no-iteration");
        await tune("export","--iter",String(body.step));
        await tune("checkout",String(body.step));
        break;
      case "message": await send(body); break;
      default: throw Error("Unknown Fit operation");
    }
    const log = await tune("log");
    const payload = await tune("export","--iter",String(log.head));
    return { session, head:log.head, entries:log.entries, payload,
      revision: body.op === "sync" ? revision : undefined };
  }
  return async (req,res,next) => {
    if (req.url !== "/__fit") return next();
    const from = req.headers.origin;
    res.setHeader("Cache-Control","no-store");
    if (req.socket.localAddress !== "127.0.0.1" || req.socket.remoteAddress !== "127.0.0.1" ||
        !/^((127\.0\.0\.1)|localhost):\d+$/.test(req.headers.host) ||
        !from || !(local.test(from) || from === origin)) return res.writeHead(403).end();
    res.setHeader("Access-Control-Allow-Origin",from);
    res.setHeader("Access-Control-Allow-Headers","Authorization, Content-Type");
    res.setHeader("Access-Control-Allow-Methods","POST");
    res.setHeader("Access-Control-Allow-Private-Network","true");
    if (req.method === "OPTIONS") return res.writeHead(204).end();
    if (req.method !== "POST" || req.headers.authorization !== "Bearer " + token)
      return res.writeHead(403).end();
    res.setHeader("Content-Type","application/json");
    try {
      const chunks = [];
      let size = 0;
      for await (const part of req) {
        size += part.length;
        if (size > 32 * 1024 * 1024) throw Error("Send fewer or smaller photos (32 MB per message)");
        chunks.push(part);
      }
      res.end(JSON.stringify(await request(JSON.parse(Buffer.concat(chunks).toString()))));
    } catch (error) {
      res.writeHead(400).end(JSON.stringify({ error: error.message }));
    }
  };
}

if (process.argv[1] && import.meta.url === pathToFileURL(process.argv[1]).href) {
  const handle = bridge(process.argv[2],process.argv[3]);
  createServer((req,res) => handle(req,res,() => res.writeHead(404).end()))
    .listen(47831,"127.0.0.1",() => console.info("Studio bridge on 127.0.0.1:47831"));
}
