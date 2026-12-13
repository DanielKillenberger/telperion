/* The slice of the Workers runtime the relay uses, typed here so the code
 * checks without the runtime's global types and runs under Vitest with an
 * in-memory stand-in. */

export interface Socket {
  send(message: string): void;
  close(code?: number, reason?: string): void;
}

export interface Storage {
  get<T>(key: string): Promise<T | undefined>;
  put(key: string, value: unknown): Promise<void>;
  deleteAll(): Promise<void>;
  setAlarm(time: number): Promise<void>;
}

/** A Durable Object's state, with the hibernation WebSocket API. */
export interface State {
  storage: Storage;
  acceptWebSocket(socket: Socket): void;
  getWebSockets(): Socket[];
  setWebSocketAutoResponse?(pair: unknown): void;
}

export interface Stub { fetch(request: Request): Promise<Response> }
export interface Namespace {
  idFromName(name: string): unknown;
  get(id: unknown): Stub;
}

export interface Env {
  SESSIONS: Namespace;
  /** The Workers rate-limiting binding, keyed by client address. */
  CREATE_LIMIT?: { limit(options: { key: string }): Promise<{ success: boolean }> };
}

/** Accepts a WebSocket upgrade: the server end and the 101 response. */
export type Upgrade = (protocol: string) => { server: Socket; response: Response };
