---
id: extract-renderer-and-consumer-apps
title: Extract renderer and consumer apps
after: extract-renderer-from-npm-package
---

## Goal

Keep the published generator independent of the WebGPU binding and the four browser consumers in the source tree as well as in the tarball.

## Acceptance Criteria

- **R1:** Root src contains only generator code and tests. Preserve npm exports, dist-only packaging, zero runtime dependencies and artifact ceilings. Exclude only tests from the declaration build.
- **R2:** Private @telperion/render owns the binding, generated glue, renderer Wasm, shared helpers and their tests. Private Studio, Landscape and Grove own their pages and React dependencies. Use package imports across boundaries. Field Probe imports only telperion/field.
- **R3:** Root and workspace dev commands serve the apps. The static build leaves dist byte-identical and serves index.html, landscape.html and grove.html, workers and fingerprinted Wasm at the site root. Retain navigation and Daniel's attribution without failed requests or console errors.
- **R4:** Clean npm ci, package and site checks, typecheck, Vitest, bindings, static landscape telemetry, guards, local gate and independent review pass. Keep Jev isolation, look loading, benchmarks and suite keys aligned with the moves.

## Boundaries

Leave crates/telperion-render, README.md, CHANGELOG.md and release work to the parallel and subsequent changes. Preserve generation, rendering and app behaviour.

## Decision Context

The operator specified the workspace split and Main Codex gpt-6.3-astra high for implementation and review. Jev checks browser isolation and writes looks. Valley and Grove share camera input and frame statistics. Keep these consumers on one implementation.

[Verification summary](../evidence/extract-renderer-and-consumer-apps/SUMMARY.md)

The root export map stays unchanged. TypeScript, Vite and Vitest resolve generator entries to source in this workspace, including private aliases for the shared serializer, parameter table and Wasm loader. This lets the independent site build work without reading or writing dist. The field dev server supplies the four input families because the field entry accepts parameters and has no species lookup. The three React dev commands serve the same linked pages at their public paths.

The gate and GitHub Actions read the updated suite keys and run root npm commands, so neither needs a second workspace list. The two generator-only browser runners disable Vite dependency discovery because they serve their own blank test page and load source modules directly.

Existing local look files remain readable in dev when no copy exists in the new location. Both generations of ignored build output stay ignored so upgrading a checkout does not dirty the gate.

## Friction

- The built-in browser could not get a WebGPU adapter. The documented headless Vulkan path proved the pages. A hardware adapter for the session browser would save the extra 30-second check on this machine.
- A cold verification process ended with signal 15 after about two minutes during the species binary build. Isolating the test command let the build complete. The cause is unknown, with no repository change indicated.
