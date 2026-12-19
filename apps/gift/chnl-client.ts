import { ResponderHandshake } from "./chnl/handshake";
import type { ChannelSession } from "./chnl/session";
import { parseInvite } from "./chnl/url";
import { GiftError, type GiftState } from "./gift-api";
import { designRequest, designUpdate, type Answer } from "./gift-design";

export interface Designer {
  ask(gift: GiftState, words: string, mcp?: { url: string; sessionCode: string }): Promise<Answer>;
  close(planted?: boolean): void;
}

const lost = () => new GiftError("Designer disconnected. Reconnect to keep designing.", 0);

/** The runner occupies slot zero and sends ClientHello. This browser joins
 *  slot one, sends ServerHello, then waits for authenticated Ready before
 *  sending any words. The fragment key never travels to the relay. */
export function join(url: string, disconnected: () => void): Promise<Designer> {
  return new Promise((resolve, reject) => {
    const invite = parseInvite(url);
    if (!invite) return reject(new GiftError("Invalid designer link.", 400));
    const handshake = new ResponderHandshake(invite);
    invite.psk.fill(0);
    const socket = new WebSocket("wss://chnl.dev/ws/" + invite.channelId);
    socket.binaryType = "arraybuffer";
    let hello = false, closed = false;
    let channel: ChannelSession | undefined;
    let pending: { requestId: string; code?: string; resolve(answer: Answer): void; reject(error: Error): void } | undefined;
    let timer = setTimeout(() => close(), 20_000);

    const send = (data: unknown) => {
      if (!channel || socket.readyState !== WebSocket.OPEN) throw lost();
      socket.send(channel.encrypt({
        type: "msg", text: JSON.stringify(data), id: crypto.randomUUID(), sent_at: new Date().toISOString(),
      }).slice());
    };

    function close(intentional = false, error = lost()) {
      if (closed) return;
      closed = true;
      clearTimeout(timer);
      handshake.destroy();
      channel?.close();
      socket.close();
      pending?.reject(error);
      pending = undefined;
      if (!channel) reject(error);
      if (!intentional) disconnected();
    }

    const designer: Designer = {
      ask(gift, words, mcp) {
        return new Promise((resolve, reject) => {
          if (closed || pending) return reject(lost());
          const request = { ...designRequest(gift, words), mcp };
          pending = { requestId: request.requestId, code: mcp?.sessionCode, resolve, reject };
          timer = setTimeout(() => close(false, new GiftError("No answer yet. Please reconnect.", 504)), 240_000);
          try { send(request); } catch { close(); }
        });
      },
      close(planted) {
        try { if (planted) send({ type: "gift_session_done" }); }
        catch { /* Planting has already succeeded, even if the runner left. */ }
        close(true);
      },
    };

    socket.onerror = socket.onclose = () => close();
    socket.onmessage = ({ data }) => {
      if (closed) return;
      try {
        if (!(data instanceof ArrayBuffer)) return close();
        const frame = new Uint8Array(data);
        if (!hello) {
          hello = true;
          socket.send(handshake.processClientHello(frame).slice());
        } else if (!channel) {
          channel = handshake.processReady(frame);
          clearTimeout(timer);
          resolve(designer);
        } else {
          const envelope = channel.decrypt(frame);
          if (envelope.type === "ack") return;
          if (envelope.type !== "msg") return close();
          socket.send(channel.encrypt({ type: "ack", id: envelope.id }).slice());
          if (!pending) return;
          const answer = designUpdate(envelope.text, pending.requestId);
          if (!answer) return;
          const compact = (text: string) =>
            text.toUpperCase().replace(/[^A-Z0-9]/g, "").replace(/[IL]/g, "1").replace(/O/g, "0");
          const code = pending.code && compact(pending.code);
          if (code && [answer.reply, answer.clue].some(text => compact(text).includes(code)))
            throw new GiftError("The designer returned private session details. Try again.", 422);
          clearTimeout(timer);
          pending.resolve(answer);
          pending = undefined;
        }
      } catch (error) {
        if (error instanceof GiftError && pending) {
          clearTimeout(timer);
          pending.reject(error);
          pending = undefined;
        } else close();
      }
    };
  });
}
