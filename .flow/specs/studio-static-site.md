---
id: studio-static-site
title: Standalone Telperion site and attribution
after: [studio-tree-previews]
---

## Goal

Let visitors move between Tree Studio and the valley and find Daniel's homepage.

## Acceptance Criteria

- **R1** Studio and Landscape link to each other and to https://killenberger.com with a legible, unobtrusive credit on desktop and phone. The homepage opens in an isolated tab.
- **R2** npm run site:build produces a self-contained dist-site/ with all three pages, both worker entries and both Wasm modules. Leave the npm library output and budgets alone.
- **R3** Serve the output and check navigation, render, thumbnails and requests on desktop and phone. Run the repository gate and independent review. [Evidence](../evidence/studio-harness-ui/SITE.md).

## Boundaries

Prepare locally. No push, merge, deployment, renderer changes or edits to the Landscape or Grove harness modules.

## Decision Context

[inferred] Keep the existing valley density selector and default. Use HTML and CSS for valley navigation. Use separate Vite application entry points since the library configuration emits a package. The operator requested this follow-up on the existing Studio branch, with Main Codex building and reviewing at high effort.
