# Result: exported legendary trees keep their leaf colours

The export takes its colours from `Family::applied`, which lays the legendary rows over the natural ones, instead of the natural `/material` rows.

- **R1:** `materials` in `crates/telperion-export/tests/roundtrip.rs` compares the colour and roughness of every material in the file with those rows, for every preset. On the base it fails for Laurelin and Telperion, whose leaves were 0.021, 0.0158, 0.0067. They are now 0.031, 0.16, 0.013 and 0.003, 0.032, 0.016.
- **R2:** the renderer's `drawn_material` starts from the same `applied` and only scales the bark's lengths, which the export does not write. Taking `drawn_material` itself made the export refuse a large tree whose scaled shoot radius passes the 2 m a family may state (review, S1); a test holds that.
- **R3:** SHA-1 of 24 exports before and after, each preset with and without a skin. The 20 of the ten presets without the legendary group are identical; the four of Laurelin and Telperion changed.
- **R4:** `before-after-studio.jpg`, looked at: both exports in three.js before and now, beside the live Studio. Laurelin's leaves are green and Telperion's dark green. The trees differ in shape because the export has the preset's own seed and Studio opens seed 1.

Still missing in the file, as the spec says: the mirror under Telperion's leaf and along Laurelin's leaf edge, and the glow of the flowers. Telperion therefore looks darker than in Studio.
