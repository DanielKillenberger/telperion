# Site social previews · 12 Dec 2026

The two supplied photoreal-bark-and-materials frames (4 at 14.5 s and 7 at 24.5 s) filled a 1200×630 Chromium viewport at 2× resolution, cropped at the top. I set the titles in Liberation Serif and the other lines in Adwaita Sans over a lower-left radial gradient. ImageMagick reduced the result to 1200×630 at JPEG quality 88.

- Inspected both final JPEGs at full size and 300 px wide. Both titles and single-line subtitles fit. The attribution is the smallest text at thumbnail size. The creek reflection remains visible behind the copy and the oak bough and peaks clear it. The leaf silhouette reads at 16 and 32 px.
- `npm run site:build` emitted byte-identical copies of og-telperion.jpg (238,307 bytes), og-landscape.jpg (170,024 bytes) and favicon.svg (280 bytes). The library dist/ directory remained absent. All three assets returned HTTP 200 with image/jpeg or image/svg+xml.
- All three tests in `tests/site-social.test.ts` passed. Both pre-gate Rust guards passed.
- Served dist-site/ on loopback. Headless Chromium on NVIDIA Ampere decoded both cards at 1200×630 and the root favicon, and verified both image URLs and the canonical and Open Graph URLs on all three pages.
