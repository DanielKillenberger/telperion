17 Dec 2026 — The baseline build has waited over 30 s for RAM admission while three other queued jobs hold reservations. Working on source in parallel. Staggering baseline collection or reusing signed baseline measurements for one revision would shorten this wait.

17 Dec 2026 — The two visual diagnostics waited over five minutes outside the queue while three other gap builds held memory reservations. Batched the next run with native checks and Wasm builds to reduce repeated admission waits. A reservation schedule per builder would make isolated GPU checks easier.
