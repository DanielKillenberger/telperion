# Studio wind input · 29 Dec 2026

Source read at 3cba92a53. No runtime test or renderer change.

- Studio can vary the wind already. The dock calls a 0–1 strength control
  (apps/studio/Dock.tsx, WindSlider). GrowerDev.tsx merges it into the current
  scene. The stage schedules a frame for setScene and addWindEmitter
  (packages/render/rust-stage.ts, lines 673–685). The existing Scene panel
  sends a three-second pulse with addWindEmitter(0, 0, 16, 2).
- The single-tree renderer owns the time passed to the solver. In
  crates/telperion-render/src/web.rs, lines 609–645, it uses page_ms once
  a draw is due. WindClock::stop preserves elapsed seconds (redraw.rs,
  lines 77–96). setTime controls light and dew (web/pair.rs, lines 99–116).
  The separate forest binding exposes setWindTime, the Studio binding does not.
- In crates/telperion-core/src/wind.rs, lines 832–866 and 946–947, the
  solver integrates from its previous state using the time delta and calls
  turbulent_wind with the current time. wind/gust.rs, line 18, uses that
  time in the travelling gust phase.

The same drawn strength curve can therefore start at a different phase and
encounter different integration steps. Repeating the input alone cannot
guarantee R3's same movement. A possible next step, pending a decision, is
a Studio renderer entry for a controlled wind clock with a repeatable starting
state and fixed steps through the existing solver. No change to its wind law.
