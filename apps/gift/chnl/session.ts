// Adapted from CHNL protocol (MIT, see LICENSE). Two peers, relay text only.
import { chacha20poly1305 } from "@noble/ciphers/chacha.js";
import {
  concatBytes,
  u64BeDecode,
  u64BeEncode,
  utf8Decode,
  utf8Encode,
  zeroBytes,
} from "./encoding";
import { ProtocolError } from "./errors";

export const FRAME_DATA = 0x10;
export const DIR_INITIATOR_TO_RESPONDER = 0x01;
export const DIR_RESPONDER_TO_INITIATOR = 0x02;

export const MAX_MESSAGE_BYTES = 128 * 1024;
export const MAX_ENVELOPE_BYTES = 800 * 1024;
export const MAX_DATA_FRAME_BYTES = 1 + 8 + MAX_ENVELOPE_BYTES + 16;

const HEADER_BYTES = 1 + 8; // frame_type + u64_be(seq)
const AEAD_TAG_BYTES = 16;
export const MAX_SEQ = 0xffff_ffff_ffff_ffffn; // exact u64 max to prevent wraparound
export const P2P_CAP_ACK_ID = "__chnl_v3_p2p__";
/** Pairwise capability advertisement: "this endpoint can receive text file artifacts". */
export const ARTIFACT_CAP_ACK_ID = "__chnl_artifact_v1__";
export const MESSAGE_ID_RE = /^[A-Za-z0-9_-]{1,64}$/;
export const ISO_TIMESTAMP_RE =
  /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2}):(\d{2})(?:\.\d{1,9})?(?:Z|([+-])(\d{2}):(\d{2}))$/;

export function isValidMessageId(value: unknown): value is string {
  return typeof value === "string" && MESSAGE_ID_RE.test(value);
}

/** Capability ids travel as `ack` envelopes and are never valid message ids. */
export function isReservedAckId(value: unknown): boolean {
  return value === P2P_CAP_ACK_ID || value === ARTIFACT_CAP_ACK_ID;
}

export function isValidIsoTimestamp(value: unknown): value is string {
  if (typeof value !== "string" || value.length > 64) {
    return false;
  }
  const match = ISO_TIMESTAMP_RE.exec(value);
  if (!match) {
    return false;
  }
  const year = Number(match[1]);
  const month = Number(match[2]);
  const day = Number(match[3]);
  const hour = Number(match[4]);
  const minute = Number(match[5]);
  const second = Number(match[6]);
  if (month < 1 || month > 12 || day < 1 || hour > 23 || minute > 59 || second > 59) {
    return false;
  }
  if (match[7] !== undefined) {
    const tzHour = Number(match[8]);
    const tzMin = Number(match[9]);
    if (tzHour > 23 || tzMin > 59) {
      return false;
    }
  }
  const isLeap = (year % 4 === 0 && year % 100 !== 0) || year % 400 === 0;
  const daysInMonth = [31, isLeap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][month - 1]!;
  if (day > daysInMonth) {
    return false;
  }
  return Number.isFinite(Date.parse(value));
}
export type PeerRole = "initiator" | "responder";

export interface MsgEnvelope {
  readonly type: "msg";
  readonly id: string;
  readonly text: string;
  readonly sent_at: string;
}

export interface AckEnvelope {
  readonly type: "ack";
  readonly id: string;
}

export interface CloseEnvelope {
  readonly type: "close";
  readonly reason?: string;
}

export interface LeaveEnvelope {
  readonly type: "leave";
  readonly reason?: string;
}

export type ChannelEnvelope = MsgEnvelope | AckEnvelope | CloseEnvelope | LeaveEnvelope;

function makeNonce(seqBytes: Uint8Array): Uint8Array {
  const nonce = new Uint8Array(12);
  nonce.set(seqBytes, 4);
  return nonce;
}

function makeAad(channelIdBytes: Uint8Array, dirByte: number, seqBytes: Uint8Array): Uint8Array {
  const out = new Uint8Array(channelIdBytes.length + 1 + 8 + 1);
  out.set(channelIdBytes, 0);
  out[channelIdBytes.length] = dirByte;
  out.set(seqBytes, channelIdBytes.length + 1);
  out[channelIdBytes.length + 9] = FRAME_DATA;
  return out;
}

function validateEnvelope(raw: unknown): ChannelEnvelope {
  if (typeof raw !== "object" || raw === null || !("type" in raw)) {
    throw new ProtocolError("INVALID_ENVELOPE", "Envelope must be an object with a type");
  }
  const obj = raw as Record<string, unknown>;
  if (obj.type === "msg") {
    if (
      !isValidMessageId(obj.id) ||
      isReservedAckId(obj.id) ||
      typeof obj.text !== "string" ||
      !isValidIsoTimestamp(obj.sent_at)
    ) {
      throw new ProtocolError("INVALID_ENVELOPE", "Invalid msg envelope fields");
    }
    if (utf8Encode(obj.text).length > MAX_MESSAGE_BYTES) {
      throw new ProtocolError(
        "MESSAGE_TOO_LARGE",
        `Message exceeds maximum size of ${MAX_MESSAGE_BYTES} bytes`,
      );
    }
    return {
      type: "msg",
      id: obj.id,
      text: obj.text,
      sent_at: obj.sent_at,
    };
  }
  if (obj.type === "ack") {
    if (!isValidMessageId(obj.id)) {
      throw new ProtocolError("INVALID_ENVELOPE", "Invalid ack envelope fields");
    }
    return { type: "ack", id: obj.id };
  }
  if (obj.type === "close") {
    if (
      obj.reason !== undefined &&
      (typeof obj.reason !== "string" || utf8Encode(obj.reason).length > 1024)
    ) {
      throw new ProtocolError("INVALID_ENVELOPE", "Invalid close envelope reason");
    }
    return obj.reason === undefined
      ? { type: "close" }
      : { type: "close", reason: obj.reason };
  }
  if (obj.type === "leave") {
    if (
      obj.reason !== undefined &&
      (typeof obj.reason !== "string" || utf8Encode(obj.reason).length > 1024)
    ) {
      throw new ProtocolError("INVALID_ENVELOPE", "Invalid leave envelope reason");
    }
    return obj.reason === undefined
      ? { type: "leave" }
      : { type: "leave", reason: obj.reason };
  }
  throw new ProtocolError("INVALID_ENVELOPE", "Unsupported envelope");
}

export class ChannelSession {
  readonly channelId: string;
  readonly role: PeerRole;

  private readonly channelIdBytes: Uint8Array;
  private readonly sendKey: Uint8Array;
  private readonly recvKey: Uint8Array;
  private readonly sendDirByte: number;
  private readonly recvDirByte: number;
  private sendSeq = 0n;
  private recvExpectedSeq = 0n;
  private closed = false;

  constructor(params: {
    channelId: string;
    aadContext?: string;
    role: PeerRole;
    sendKey: Uint8Array;
    recvKey: Uint8Array;
  }) {
    if (params.sendKey.length !== 32 || params.recvKey.length !== 32) {
      throw new ProtocolError("INVALID_PSK", "Session keys must be 32 bytes");
    }
    this.channelId = params.channelId;
    this.channelIdBytes = utf8Encode(params.aadContext ?? params.channelId);
    this.role = params.role;
    this.sendKey = params.sendKey;
    this.recvKey = params.recvKey;
    this.sendDirByte =
      params.role === "initiator" ? DIR_INITIATOR_TO_RESPONDER : DIR_RESPONDER_TO_INITIATOR;
    this.recvDirByte =
      params.role === "initiator" ? DIR_RESPONDER_TO_INITIATOR : DIR_INITIATOR_TO_RESPONDER;
  }


  encrypt(envelope: ChannelEnvelope): Uint8Array {
    if (this.closed) {
      throw new ProtocolError("SESSION_CLOSED", "Cannot encrypt on a closed session");
    }
    if (this.sendSeq > MAX_SEQ) {
      this.close();
      throw new ProtocolError("SESSION_CLOSED", "Sequence space exhausted");
    }
    const validated = validateEnvelope(envelope);
    const plaintext = utf8Encode(JSON.stringify(validated));
    if (plaintext.length > MAX_ENVELOPE_BYTES) {
      throw new ProtocolError(
        "MESSAGE_TOO_LARGE",
        `Encoded envelope exceeds ${MAX_ENVELOPE_BYTES} bytes`,
      );
    }

    const seq = this.sendSeq;
    const seqBytes = u64BeEncode(seq);
    const nonce = makeNonce(seqBytes);
    const aad = makeAad(this.channelIdBytes, this.sendDirByte, seqBytes);
    const ciphertext = chacha20poly1305(this.sendKey, nonce, aad).encrypt(plaintext);
    this.sendSeq = seq + 1n;

    return concatBytes(new Uint8Array([FRAME_DATA]), seqBytes, ciphertext);
  }

  decrypt(frame: Uint8Array): ChannelEnvelope {
    if (this.closed) {
      throw new ProtocolError("SESSION_CLOSED", "Cannot decrypt on a closed session");
    }
    if (this.recvExpectedSeq > MAX_SEQ) {
      this.close();
      throw new ProtocolError("SESSION_CLOSED", "Sequence space exhausted");
    }
    if (frame.length < HEADER_BYTES + AEAD_TAG_BYTES || frame.length > MAX_DATA_FRAME_BYTES) {
      throw new ProtocolError("INVALID_FRAME", "Encrypted frame has invalid length");
    }
    if (frame[0] !== FRAME_DATA) {
      throw new ProtocolError("INVALID_FRAME", `Unexpected frame type: 0x${frame[0]!.toString(16)}`);
    }

    const seqBytes = frame.subarray(1, HEADER_BYTES);
    const seq = u64BeDecode(seqBytes, 0);
    if (seq !== this.recvExpectedSeq) {
      throw new ProtocolError(
        "REPLAY_OR_OUT_OF_ORDER",
        `Expected sequence ${this.recvExpectedSeq}, received ${seq}`,
      );
    }

    const nonce = makeNonce(seqBytes);
    const aad = makeAad(this.channelIdBytes, this.recvDirByte, seqBytes);
    const ciphertext = frame.subarray(HEADER_BYTES);

    let plaintext: Uint8Array;
    try {
      plaintext = chacha20poly1305(this.recvKey, nonce, aad).decrypt(ciphertext);
    } catch (err) {
      throw new ProtocolError("DECRYPT_FAILED", "Failed to authenticate or decrypt frame", {
        cause: err,
      });
    }

    let parsed: unknown;
    try {
      parsed = JSON.parse(utf8Decode(plaintext));
    } catch (err) {
      throw new ProtocolError("INVALID_ENVELOPE", "Decrypted payload is not valid UTF-8 JSON", {
        cause: err,
      });
    }

    const envelope = validateEnvelope(parsed);
    this.recvExpectedSeq = seq + 1n;
    return envelope;
  }

  close(): void {
    if (this.closed) {
      return;
    }
    this.closed = true;
    zeroBytes(this.sendKey, this.recvKey);
  }

  destroy(): void {
    this.close();
  }
}
