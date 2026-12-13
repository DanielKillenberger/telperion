import type { Plugin } from "vite";
import { bridge } from "../../scripts/studio-bridge.mjs";

export function studioBridge(session?: string): Plugin {
  return {
    name: "telperion:fit",
    apply: "serve",
    configResolved(config) {
      if (session && config.server.host !== "127.0.0.1")
        throw Error("Studio pairing requires --host 127.0.0.1");
    },
    configureServer(server) {
      if (session) server.middlewares.use(bridge(session));
    },
  };
}
