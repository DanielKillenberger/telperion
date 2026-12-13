---
id: site-social-og-cards
title: Social previews for Telperion
after: [studio-static-site]
---

## Goal

Give shared Studio, Valley and Grove links a preview of the trees visitors will see.

## Acceptance Criteria

- **R1** Use the supplied creek and mountain frames and requested copy for two 1200×630 JPEGs under 250 KB each. Inspect full-size cards and 300 px thumbnails, plus the botanical SVG at 16 and 32 px.
- **R2** Serve static descriptions, theme colors, canonical URLs, favicon links, Open Graph website and large Twitter Card tags on all three pages. Use absolute production URLs and image alt text. Studio and Grove share the creek card.
- **R3** Emit the three assets at the site root without changing library output. Test metadata and assets, build and serve the site, run independent review and the repository gate. [Proof](../evidence/site-social-og-cards/SUMMARY.md)

## Boundaries

Site HTML, site build configuration, static artwork, tests and Flow records only. The host handles publication and deployment.

## Decision Context

[inferred] Keep each document's existing title for social links. Vite already builds the three HTML files together, so one public directory can serve their assets. The operator chose Main Codex gpt-6.3-astra high for build and review.

## Friction

The session browser stalled for over a minute opening Studio. Headless Chromium verified the same local build. A bounded navigation timeout would help in MergeFoundry, outside this repository.

The read-only review environment could not open the heavy queue lock. The reviewer inspected files and Git objects directly without launching tests. A writable queue lock for sandboxed reviews belongs in local tooling.
