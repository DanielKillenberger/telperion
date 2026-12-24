/* One live Studio session: the tab's WebSocket and the tool calls waiting
 * on it. The tab is accepted with the hibernation API, so an idle session
 * costs nothing; its token hash and expiry are the object's only storage,
 * deleted by the alarm when the session goes quiet. */

import {
  base64Bytes, byteLength, CALL_TIMEOUT_MS, JSON_MAX, SCREENSHOT_MAX, SESSION_TTL_MS, SUBPROTOCOL,
  type Call, type Image, type Reply,
} from "./protocol";
import type { Socket, State, Upgrade } from "./types";

interface Record { tokenHash: string; expiresAt: number }
export type Outcome = { ok: true; result: { [key: string]: unknown }; image?: Image; note?: string }
  | { ok: false; error: string };

declare const WebSocketPair: new () => { 0: unknown; 1: Socket };
declare const WebSocketRequestResponsePair: new (request: string, response: string) => unknown;
const workerd: Upgrade = protocol => {
  const pair = new WebSocketPair();
  const init = { status: 101, webSocket: pair[0], headers: { "Sec-WebSocket-Protocol": protocol } };
  return { server: pair[1], response: new Response(null, init as ResponseInit) };
};

export async function sha256(text: string) {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return [...new Uint8Array(digest)].map(b => b.toString(16).padStart(2, "0")).join("");
}

const json = (body: unknown, status = 200) => Response.json(body, { status });

export class StudioSession {
  private pending = new Map<string, (outcome: Outcome) => void>();

  constructor(private state: State, _env: unknown, private upgrade: Upgrade = workerd) {
    // Keepalive pings are answered without waking the object.
    if (typeof WebSocketRequestResponsePair === "function") {
      state.setWebSocketAutoResponse?.(new WebSocketRequestResponsePair("ping", "pong"));
    }
  }

  async fetch(request: Request): Promise<Response> {
    const path = new URL(request.url).pathname;
    if (path === "/create") return this.create(await request.json() as { tokenHash: string });
    if (path === "/call") return json(await this.call(await request.json() as Pick<Call, "tool" | "args">));
    if (path === "/allow") return json({ allowed: await this.allow((await request.json() as { token: string }).token) });
    if (path.endsWith("/ws")) return this.connect(request);
    return json({ error: "not_found" }, 404);
  }

  private record() { return this.state.storage.get<Record>("session"); }

  private async touch(record: Record) {
    record.expiresAt = Date.now() + SESSION_TTL_MS;
    await this.state.storage.put("session", record);
    await this.state.storage.setAlarm(record.expiresAt);
    return record.expiresAt;
  }

  private async create({ tokenHash }: { tokenHash: string }) {
    if (await this.record()) return json({ error: "exists" }, 409);
    return json({ expiresAt: await this.touch({ tokenHash, expiresAt: 0 }) });
  }

  /** Whether this is the token of the tab the session belongs to. */
  private async allow(token: string) {
    return await sha256(token) === (await this.record())?.tokenHash;
  }

  private async connect(request: Request) {
    if (request.headers.get("Upgrade")?.toLowerCase() !== "websocket") return json({ error: "Expected a WebSocket upgrade" }, 426);
    const record = await this.record();
    if (!record) return json({ error: "unknown_session" }, 404);
    const [protocol, token] = (request.headers.get("Sec-WebSocket-Protocol") ?? "").split(",").map(s => s.trim());
    if (protocol !== SUBPROTOCOL || !token || await sha256(token) !== record.tokenHash) {
      return json({ error: "Wrong host token" }, 403);
    }
    // A reloaded or second tab takes the session over.
    for (const old of this.state.getWebSockets()) old.close(4001, "Replaced by a newer Studio tab");
    this.settle({ ok: false, error: "session_offline" });
    const { server, response } = this.upgrade(SUBPROTOCOL);
    this.state.acceptWebSocket(server);
    await this.touch(record);
    return response;
  }

  private async call({ tool, args }: Pick<Call, "tool" | "args">): Promise<Outcome> {
    const record = await this.record();
    if (!record) return { ok: false, error: "unknown_session" };
    const [socket] = this.state.getWebSockets();
    if (!socket) return { ok: false, error: "session_offline" };
    await this.touch(record);
    const id = crypto.randomUUID();
    const outcome = new Promise<Outcome>(resolve => {
      const timer = setTimeout(() => finish({ ok: false, error: "timeout" }), CALL_TIMEOUT_MS);
      const finish = (result: Outcome) => {
        clearTimeout(timer);
        this.pending.delete(id);
        resolve(result);
      };
      this.pending.set(id, finish);
    });
    try {
      socket.send(JSON.stringify({ type: "call", id, tool, args } satisfies Call));
    } catch {
      this.pending.get(id)?.({ ok: false, error: "session_offline" });
    }
    return outcome;
  }

  /** Ends every call in flight with one outcome. */
  private settle(outcome: Outcome) {
    for (const finish of [...this.pending.values()]) finish(outcome);
  }

  webSocketMessage(socket: Socket, message: string | ArrayBuffer) {
    if (typeof message !== "string") return;
    if (message === "ping") return socket.send("pong");
    let reply: Reply;
    try { reply = JSON.parse(message); } catch { return; }
    const finish = this.pending.get(reply?.id);
    if (!finish) return;
    if (!reply.ok) return finish({ ok: false, error: String(reply.error).slice(0, 2000) });
    const { image, result } = reply;
    let note: string | undefined;
    let kept: Image | undefined;
    // Everything the tab sent but the screenshot's bytes counts against the JSON cap.
    const rest = image && typeof image === "object" ? { ...image, data: undefined } : image;
    if (byteLength(JSON.stringify({ ...reply, image: rest })) > JSON_MAX) {
      return finish({ ok: false, error: "reply_too_large: the tab's reply exceeded 64 KiB." });
    }
    if (image !== undefined) {
      const { mimeType, data } = (image ?? {}) as Partial<Image>;
      const valid = typeof data === "string" && typeof mimeType === "string" && /^image\/(webp|jpeg|png)$/.test(mimeType);
      if (!valid) note = "screenshot_invalid: the tab's screenshot was not a WebP, JPEG or PNG and was dropped.";
      else if (base64Bytes(data) > SCREENSHOT_MAX) note = "screenshot_too_large: the tab's screenshot exceeded 256 KiB and was dropped.";
      else kept = { mimeType, data };
    }
    finish({ ok: true, result, image: kept, note });
  }

  webSocketClose(socket: Socket, code: number) {
    try { socket.close(code === 1005 ? 1000 : code, "Closed"); } catch { /* already closed */ }
    if (!this.state.getWebSockets().some(other => other !== socket)) this.settle({ ok: false, error: "session_offline" });
  }

  webSocketError(socket: Socket) { this.webSocketClose(socket, 1011); }

  async alarm() {
    for (const socket of this.state.getWebSockets()) socket.close(4000, "Session expired");
    this.settle({ ok: false, error: "unknown_session" });
    await this.state.storage.deleteAll();
  }
}
