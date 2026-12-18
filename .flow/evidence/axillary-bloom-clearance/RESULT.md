# Blade and sibling clearance · 18 Dec 2026

Visual QA on 26d657d8b found rosemary leaves through the filaments and lip, intersecting siblings, a leaf through jasmine and a forsythia petal through a blade. [Before and after](clearance.jpg) shows rosemary, jasmine and forsythia in that order. The top row predates the fix. The bottom uses the same gallery program and parameters. Its exterior-floret selector can pick another flower as the axes move.

## Attachment and separation

The forward-leaf regression at e0101daf1 failed on the previous placement. Run cargo test --profile ci -p telperion-core --lib axillary_corollas_clear_their_blade_and_sibling -- --nocapture. The signed projected gaps in metres were

    2 florets, blade -0.021454636111883477 m, sibling -0.016004954407827218 m

Using the upper blade normal and opening the cymule across the blade gave the following minima. The strengthened test checks every vertex, both opposite stations, every pair of flowers and the rachis and pedicel contacts across 24 keys.

    2 florets, blade 0.007212543956731173 m, sibling 0.009008921128900251 m
    1 florets, blade 0.015653042900906244 m, sibling 0.024273072100710072 m

A packed-mesh spot check found no proper triangle crossings on nine gallery targets. These covered the four rosemary and four jasmine views and the forsythia profile, against leaf origins within 0.5 m and flower origins within 0.08 m. It excludes shader deformation and coplanar contact. This sample cannot establish clearance throughout an arbitrary crown.

## Gallery and Studio

[Capture source](../botanical-axillary-flowering/gallery.rs) and [comparison sheets](../botanical-axillary-flowering/RESULT.md) use the original evidence directory. Its ignored raw/gallery contains seven RTX 3080 studies. The rosemary and jasmine repeats in raw/gallery0, raw/gallery2 and raw/gallery4 bring the total to 69 full-resolution 1024×1024 PNGs. All 13 Forest renders promoted one Hero. The revised focal throats and filaments are visible. Foreground leaves still obscure parts of some views, especially gallery4/rosemary-pair.png. Use gallery/rosemary-pair.png to inspect the attachment.

Live Studio screenshots in the same raw/browser directory show both parameters set to 0.8 with supernatural disabled. The Flowers labels, values and controls fit at 1280×900, 390×844 and 375×812. The bundled headless browser ran with Vulkan because the session browser lacked a WebGPU adapter.

## Verification

All 53 bloom tests, 15 opposite attachment tests, 15 scale spray tests, both guards and 183 core tests without default features passed. The package build and artifact budgets passed. All twelve seed-42 outputs matched e33c4a721. Wasm grew by 2,832 bytes to 1,325,403. For this follow-up the host revised the original 2,500-byte allowance to under 3,000. No artifact ceiling changed. The host retains independent visual QA and the full local gate at integration.
