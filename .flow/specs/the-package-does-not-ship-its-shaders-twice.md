---
id: the-package-does-not-ship-its-shaders-twice
title: The package does not ship its shaders twice
---

## Goal

TypeScript gave each shader of the Three.js entry its whole text as a type, so the package's declaration files held about 130 KB of GLSL and WGSL a second time. No page loads them, but every install downloads them and every editor reads them. The audit of work nobody needs found it (branch `work-nobody-needs`, `AUDIT.md`, 7); the parent chat ordered this first half on 27 Dec 2026.

## Acceptance Criteria

- **R1:** The package's declarations name a shader constant's type and not its text.
- **R2:** The JavaScript of the package stays the same to the byte.
- **R3:** The packed and unpacked size before and after are stated.

## Boundaries

- No shader changes. Whether a page that draws with one renderer still loads the other's shader text is the second half of the audit's proposal E and not part of this.

## Decision Context

- The generated files are internal: no public entry names their constants, so no public type gets wider.
- The generator writes the type, so the next generation keeps it. The marks already had theirs.
- Figures: `.flow/evidence/the-package-does-not-ship-its-shaders-twice/RESULT.md`.

## Open Questions

None.
