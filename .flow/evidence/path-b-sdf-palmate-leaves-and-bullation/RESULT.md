# Leaf verification

Matched headless Studio captures under the GPU lock on NVIDIA GeForce RTX 3080, driver 620.85.02, Vulkan, 1920×1080 at 4× MSAA. Seed 1, whole view, 8 conditioning and 8 warmup frames, 120 measured samples each, cached shadows. Baseline ce16eb8c4. Values in milliseconds from the timing JSON. The total includes selection and surfacing.

| Preset | Foliage before | After | Delta | Total before | After | Delta |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Japanese maple | 1.6026 | 1.5421 | −0.0605 | 2.6186 | 2.5546 | −0.0640 |
| Oregon white oak | 0.5663 | 0.6748 | +0.1085 | 1.3420 | 1.4474 | +0.1054 |
| Yoshino cherry | 0.9073 | 1.0281 | +0.1208 | 1.6758 | 1.7951 | +0.1193 |
| European beech | 2.2036 | 2.2067 | +0.0031 | 3.3830 | 3.2384 | −0.1446 |
| Norway spruce | 1.2073 | 1.6241 | +0.4168 | 2.3063 | 2.6304 | +0.3241 |

The local gallery at `/tmp/telperion-gallery/path-b-sdf-leaves/` contains the capture script, timing JSON, 32 PNGs, 16 paired JPEGs and three overview sheets. Leaf camera azimuth 5°, elevation −6°, sun azimuth 35° or 175° at elevation 18°. Each pair has the baseline on the left. Inspected both lighting angles and crowns for each species plus Yoshino bloom. Maple has seven spreading rays, oak has rounded ends and deep sinuses, and cherry and beech have fine margins. Veins catch light and show through the blade. The maple and oak crowns look more open in these views. Spruce retains its narrow shafts. Restoring the petal coordinate convention kept flowers separate. Tightening the broadleaf carrier reduced overdraw after the first beech measurement exceeded budget.
