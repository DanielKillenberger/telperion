import { afterEach, expect, it, vi } from "vitest";
import { join } from "./chnl-client";
import { toBase64Url } from "./chnl/encoding";
import { InitiatorHandshake } from "./chnl/handshake";
import { MAX_MESSAGE_BYTES } from "./chnl/session";
import { designUpdate } from "./gift-design";
import type { GiftState } from "./gift-api";

class Relay {
  static OPEN = 1;
  static latest: Relay;
  readyState = 1;
  frames: Uint8Array[] = [];
  onmessage!: (event: { data: ArrayBuffer }) => void;
  onclose!: () => void;
  constructor(readonly url: string) { Relay.latest = this; }
  send(bytes: Uint8Array) { this.frames.push(bytes); }
  deliver(bytes: Uint8Array) { this.onmessage({ data: bytes.slice().buffer }); }
  close() { this.readyState = 3; this.onclose(); }
}

afterEach(() => vi.unstubAllGlobals());

async function connect(length: number) {
  vi.stubGlobal("WebSocket", Relay);
  const channelId = "amber-lynx-4k9", psk = crypto.getRandomValues(new Uint8Array(length));
  const initiator = new InitiatorHandshake({ channelId, psk });
  const disconnected = vi.fn();
  const connected = join("https://chnl.dev/" + channelId + "#" + toBase64Url(psk), disconnected);
  const relay = Relay.latest;
  expect(relay.url).toBe("wss://chnl.dev/ws/" + channelId);
  relay.deliver(initiator.createClientHello());
  const { readyFrame, session } = initiator.processServerHello(relay.frames.shift()!);
  relay.deliver(readyFrame);
  return { relay, session, client: await connected, disconnected };
}

const gift = { species: null, age: null, family: null, seed: 42, id: "private-gift" } as GiftState;

it.each([16, 32])("completes a two-peer handshake (%i byte invite), design, ACK and lock-in", async length => {
  const { relay, session, client, disconnected } = await connect(length);
  const words = "🌲".repeat(250);
  const mcp = { sessionCode: "TREE-1234", url: "https://telperion.killenberger.com/mcp" };
  const answer = client.ask(gift, words, mcp);
  expect(new TextDecoder().decode(relay.frames[0])).not.toContain(mcp.sessionCode);
  const envelope = session.decrypt(relay.frames.shift()!);
  if (envelope.type !== "msg") throw new Error("Missing request");
  expect(new TextEncoder().encode(envelope.text).length).toBeLessThan(MAX_MESSAGE_BYTES);
  expect(envelope.text).not.toContain(gift.id);
  const request = JSON.parse(envelope.text);
  expect(request).toMatchObject({ type: "gift_design_request", words, mcp, seed: 42, ageRange: [12, 60] });
  expect(request.rows).toContainEqual(expect.objectContaining({ path: "/material/barkRed" }));
  const update = {
    type: "gift_design_update", requestId: request.requestId, reply: "Your maple.", clue: "Fire in the valley.",
    species: "japanese-maple", age: 999, rows: [
      { path: "/material/barkRed", value: 0.1 }, { path: "/material/barkBlue", value: 4 },
      { path: "/traits/wood/density", value: 1 }, { path: "/unknown", value: true },
    ],
  };
  const text = "Here you go\n```json\n" + JSON.stringify(update) + "\n```";
  expect(designUpdate(text, "other-request")).toBeNull();
  relay.deliver(session.encrypt({ type: "msg", id: "reply", sent_at: new Date().toISOString(), text }));
  expect(await answer).toMatchObject({ reply: update.reply, clue: update.clue,
    design: { species: update.species, age: undefined, rows: [update.rows[0]] } });
  expect(session.decrypt(relay.frames.shift()!)).toEqual({ type: "ack", id: "reply" });
  client.close(true);
  expect(session.decrypt(relay.frames.shift()!)).toMatchObject({
    type: "msg", text: JSON.stringify({ type: "gift_session_done" }),
  });
  expect(disconnected).not.toHaveBeenCalled();
  session.close();
});

it("settles a pending design on socket close so the page can reconnect", async () => {
  const { relay, session, client, disconnected } = await connect(16);
  const answer = client.ask(gift, "an oak");
  relay.close();
  await expect(answer).rejects.toThrow("Reconnect");
  expect(disconnected).toHaveBeenCalledOnce();
  session.close();
});

it("refuses an unusable update immediately instead of spending a turn", () => {
  const text = JSON.stringify({ type: "gift_design_update", requestId: "r", rows: [{ path: "/age", value: -1 }] });
  expect(() => designUpdate(text, "r")).toThrow("no usable changes");
});

it("gives the visual turn 240 seconds", async () => {
  vi.useFakeTimers();
  try {
    const { client, disconnected, session } = await connect(16);
    const result = expect(client.ask(gift, "a willow")).rejects.toThrow("No answer yet");
    vi.advanceTimersByTime(239_999);
    expect(disconnected).not.toHaveBeenCalled();
    vi.advanceTimersByTime(1);
    await result;
    session.close();
  } finally { vi.useRealTimers(); }
});

it("keeps age and seed out of the patch list and refuses a session code in a clue", async () => {
  for (const path of ["/skeleton/seed", "/age"]) {
    const update = { type: "gift_design_update", requestId: "r", rows: [{ path, value: 500 }] };
    expect(() => designUpdate(JSON.stringify(update), "r")).toThrow("no usable changes");
  }
  const { relay, client, session } = await connect(16);
  const pending = client.ask(gift, "oak", { url: "https://telperion.killenberger.com/mcp", sessionCode: "ABCD-1234" });
  const envelope = session.decrypt(relay.frames.shift()!);
  if (envelope.type !== "msg") throw Error();
  const update = { type: "gift_design_update", requestId: JSON.parse(envelope.text).requestId,
    age: 24, clue: "abcd I234" };
  relay.deliver(session.encrypt({ type: "msg", text: JSON.stringify(update), id: "r", sent_at: new Date().toISOString() }));
  await expect(pending).rejects.toThrow("private session details");
  client.close();
  session.close();
});
