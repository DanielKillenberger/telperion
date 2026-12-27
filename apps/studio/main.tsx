import { callback } from "./fit/providers";
import { StrictMode } from "react";
import { flushSync } from "react-dom";
import { createRoot } from "react-dom/client";

import { numberOf, walkOf } from "./explore/address";
import { decodeRoute } from "./router";
import { SafeStart } from "../site/Recovery";
import { GrowerDev } from "./GrowerDev";

function sharedFind() {
  const { route } = decodeRoute(location.pathname, location.search);
  const walk = route.mode === "explore" && route.key ? walkOf(route.key) : null;
  return !!walk && !!numberOf(walk.origin);
}

/* StrictMode on purpose, and it is not decoration: it double-mounts
   every effect in development, which is exactly the condition that
   once left the stage unframed and the camera 12 cm off the ground.
   Running under it here is what keeps that fixed. */
if (!callback()) flushSync(() => createRoot(document.getElementById("root")!).render(
  <StrictMode>
    <SafeStart place="trees" sharedFind={sharedFind}><GrowerDev /></SafeStart>
  </StrictMode>,
));
