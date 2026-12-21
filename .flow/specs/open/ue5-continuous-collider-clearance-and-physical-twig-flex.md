# UE5 Continuous Live Collider Clearance and Physical Twig-Flex Parting

## Goal

Eliminate the intermittent every-4th-frame branch snap-back (`P0.1`) and unnatural radial force-field leaf stretching (`P1.1`) during UE 5.9 real-time branch/twig interaction, so moving colliders smoothly part branches, twigs, and rigidly attached leaf blades on **every single frame** with natural elastic bending and rebound at 40–52 FPS HWRT Lumen.

## Root Cause (Verified in QA Audit `s-1857` on `752d4084a`)

1. **Every-4th-frame clearance dropout (`P0.1`):**
   - Core's twig impulse ring (`crates/telperion-core/src/wind/twig/ring.rs:107–111, 181–195`) reuses an existing impulse slot's saved position while the stroke stays within `0.25 * radius` (e.g. `21.5–22 cm` for `86–88 cm` influence radius).
   - `TelperionTreeComponent.cpp:815–826, 3103–3120` only associates a physical clearance radius when a saved impulse slot center is within **`18 cm`** of the current live contact.
   - For a collider moving `~6.8 cm/frame`, on every 4th frame (`~20.5 cm` lag), the solver reuses the old slot while UE5 drops physical clearance to `0`, causing the shader (`TelperionDefaultMaterials.cpp:451–460`) to skip clearance and snap the crimson maple straight back into the camera/collider for 1 frame before popping away again.
2. **Force-field bubble & leaf blade stretching (`P1.1`):**
   - `TelperionDefaultMaterials.cpp:458–479` adds `+5.5 cm` skin, biases radial direction by `+50.75 cm`, adds up to `14 cm` directional push over an `86–88 cm` influence envelope, and applies that radial push **independently to each final leaf vertex after blade rotation**, stretching/shearing individual leaf blades into a curved shell and hiding the actual elastic limb/twig flex (`TelperionDefaultMaterials.cpp:393–438`).

## Acceptance Criteria

1. **Separate Live Physical Collider(s) from Historical Twig Impulses (`P0.1`):**
   - Represent active live physical collider(s) (continuous local/world center, physical clearance radius, and velocity/push direction) independently from the 8-slot historical twig impulse ring (`TelperionTwigImpulseSlot`), uploading the live collider position and physical radius **continuously every frame** whenever contact is active (zero distance-threshold coupling to retained impulse slot origins!).
   - Keep the 8-slot twig impulse ring strictly for damped elastic spring whip and trailing rebound dynamics.
   - Ensure exact mathematical parity between GPU HLSL WPO (`TelperionDefaultMaterials.cpp`) and CPU fallback evaluation (`TelperionTreeComponent.cpp`) for both wood and foliage.
   - Preserve multi-contact support (e.g., player capsule/sphere + custom contacts via `bHasPendingCustomContacts` / live contact list) cleanly with zero per-frame allocations or mesh rebuilds.
2. **Physical Twig/Limb Bending Primary + Rigid-Blade Narrow Clearance (`P1.1`):**
   - Let limb bend + twig flex (`M:393–438` + `LimbPoseTex`) carry the primary sweeping displacement and natural elastic rebound along the collider's motion direction.
   - Narrow the residual hard-clearance safety envelope so it acts as a tight, smooth C1 physical exclusion surface around the actual collider (no `+50.75 cm` artificial radial bubble or giant `88 cm` shell), and on **foliage blades apply the clearance displacement rigidly from the leaf blade's attachment/pivot origin** (or rigid blade center + subtle hinge bend) rather than shearing individual leaf corners independently — keeping every leaf blade 100% rigid, unstretched, and visually attached to its twig!
3. **Recooked Default Materials & Preserved Real-Time Performance:**
   - Recook all 4 UE 5.9 default `.uasset` materials (`0` errors, `0` warnings) keeping PR #309's Vulkan RT-safe `Texture2DSample` + `RayTracingQualitySwitch` + `M_TelperionDefaultFoliageRt.uasset` intact.
   - Confirm 48-tree 1080p Vulkan HWRT Lumen grove stays `>= 40 FPS` (`0 ms` CPU twig bake, `< 0.4 ms` `SetSeason`, `0` material fallbacks).
4. **Every-Single-Frame Regression Proof (Zero Snap-Back & Zero Blade Stretch):**
   - Add automated unit/C++ regression tests verifying that a collider sweeping at `6.8 cm/frame` (and `1..15 cm/frame`) across `0..100 cm` produces **strictly continuous, monotonically smooth clearance with zero dropouts on all modulo-4 phases (`0, 1, 2, 3`)**, exact GPU/CPU parity, and **zero blade edge-length distortion (`max_stretch_ratio <= 1.01`)**.
   - Run an instrumented UE 5.9 consecutive-frame contact capture (every single frame across approach → peak contact → pass-through → rebound, `>= 30` consecutive frames) logging per-frame live collider center, min deformed wood distance, min deformed leaf vertex distance, and max blade stretch, proving **zero 1-frame snap-backs** and **zero penetration on every frame**.
   - Assemble and visually inspect a **1-frame-per-tile consecutive contact sheet** (e.g. frames `k=85..112`) and Before/After comparison under `.flow/evidence/ue5-continuous-collider-clearance-and-physical-twig-flex/` (raw outputs in `raw/`).
5. **Full Verification & Cross-Family Review:**
   - Pass `scripts/ue-visual-qa.sh`, `telperion-ffi` tests, C++ `ffi_smoke`, `generation_limit_guard`, `compile_size`, `cargo fmt --all --check`, and `telperion-heavy 8 --threads 4 -- python3 scripts/gate.py`.
   - Pass cross-family Flow-Next One review (`2nd` / `gemini-4-neon`) to `SHIP` on final HEAD, watch all 14/14 hosted GitHub CI checks green, and open a **Draft PR**.

## Boundaries

- Do NOT modify `crates/telperion-materials/`, `crates/telperion-render/`, or bark fragment shading in `TelperionDefaultMaterials.cpp` (owned by parallel `s-1856`).
- Do NOT break PR #309's multi-LOD `UStaticMesh`, opaque RT foliage proxy, or zero-rebuild `SetSeason`.
- Open a **Draft PR** only (do NOT merge).

## Decision Context

- **2026-12-21 (Owner):** Operator approved Astra 6.3's QA recommendation (`s-1857`) to fix `P0.1` (every-4th-frame clearance dropout) and `P1.1` (force-field radial bubble & leaf blade stretching) in the UE5 plugin in parallel with `s-1856` bark work before reshooting the flagship Cut A showcase.
