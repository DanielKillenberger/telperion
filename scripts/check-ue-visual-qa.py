#!/usr/bin/env python3
"""Deterministic offscreen UE 5.9 Vulkan Visual QA pixel & metric verifier.

Pure Python 3 stdlib (zero PIL/numpy dependency). Loads the 11 captured PNGs and
metrics.json produced by scripts/ue-visual-qa.sh and fails non-zero if ANY gate
fails:
  1. Material Slot Gate: leaf_section_material_index == 0 (and flower/cherry/maple == 0),
     material bound, shadow casting & WPO enabled.
  2. Leaf Shadow Gate (A/B Proof): compares 02/02b (Oak) and 07/07b (Maple) on sunlit
     neutral ground pixels to prove leaves cast substantial real VSM shadows.
  3. Bark Texture, Relief & Directional Response Gates: verifies normalized luminance
     std, Sobel gradient energy, and +95-deg directional lighting delta on 03/03b & 08.
  4. Shadow Floor, Bark Shadow Floor & No Metallic Wash Parity Gates: fails on crushed
     pitch-black / navy-ink / electric-blue ground shadows, obsidian-black trunk shadows
     (luma < 0.03 > 8%), or double-Fresnel blue-cyan / purple metallic foil on foliage.
  5. Outward Shading, Performance & Zero-Artifact Gate: verifies resolution >= 1280x720,
     non-black frames, zero magenta error pixels, and Age-40 Oak & Age-20 Maple >= 60 FPS.
"""

from __future__ import annotations

import json
import math
import os
import struct
import sys
import zlib
from typing import Dict, List, Tuple


REQUIRED_PNGS = [
    "01_full_tree_and_shadow.png",
    "02_ground_shadow_with_leaves.png",
    "02b_ground_shadow_trunk_only.png",
    "03_bark_macro_closeup.png",
    "03b_bark_rotated_sun.png",
    "04_canopy_leaf_closeup.png",
    "05_maple_full_tree.png",
    "06_maple_leaf_closeup.png",
    "07_maple_ground_shadow_with_leaves.png",
    "07b_maple_ground_shadow_trunk_only.png",
    "08_maple_bark_closeup.png",
]


def _paeth(a: int, b: int, c: int) -> int:
    p = a + b - c
    pa = abs(p - a)
    pb = abs(p - b)
    pc = abs(p - c)
    if pa <= pb and pa <= pc:
        return a
    if pb <= pc:
        return b
    return c


def read_png_rgb(path: str) -> Tuple[int, int, bytearray]:
    """Decode an 8-bit RGB or RGBA non-interlaced PNG into (width, height, rgb_bytes)."""
    with open(path, "rb") as f:
        data = f.read()
    if data[:8] != b"\x89PNG\r\n\x1a\n":
        raise ValueError(f"{path}: invalid PNG signature")

    pos = 8
    width = height = bit_depth = color_type = interlace = 0
    idat_chunks: List[bytes] = []
    while pos + 8 <= len(data):
        length, ctype = struct.unpack(">I4s", data[pos : pos + 8])
        pos += 8
        chunk = data[pos : pos + length]
        pos += length + 4  # skip CRC
        if ctype == b"IHDR":
            width, height, bit_depth, color_type, _comp, _filt, interlace = struct.unpack(
                ">IIBBBBB", chunk
            )
        elif ctype == b"IDAT":
            idat_chunks.append(chunk)
        elif ctype == b"IEND":
            break

    if bit_depth != 8 or color_type not in (2, 6) or interlace != 0:
        raise ValueError(
            f"{path}: unsupported PNG format (bit_depth={bit_depth}, color_type={color_type}, interlace={interlace})"
        )

    bpp = 3 if color_type == 2 else 4
    stride = width * bpp
    raw = zlib.decompress(b"".join(idat_chunks))
    if len(raw) < height * (stride + 1):
        raise ValueError(f"{path}: truncated PNG pixel stream")

    prev = bytearray(stride)
    rgb = bytearray(width * height * 3)
    in_off = 0
    out_off = 0

    for _y in range(height):
        ftype = raw[in_off]
        in_off += 1
        row = bytearray(raw[in_off : in_off + stride])
        in_off += stride

        if ftype == 1:  # Sub
            for i in range(bpp, stride):
                row[i] = (row[i] + row[i - bpp]) & 0xFF
        elif ftype == 2:  # Up
            for i in range(stride):
                row[i] = (row[i] + prev[i]) & 0xFF
        elif ftype == 3:  # Average
            for i in range(bpp):
                row[i] = (row[i] + (prev[i] >> 1)) & 0xFF
            for i in range(bpp, stride):
                row[i] = (row[i] + ((row[i - bpp] + prev[i]) >> 1)) & 0xFF
        elif ftype == 4:  # Paeth
            for i in range(bpp):
                row[i] = (row[i] + prev[i]) & 0xFF
            for i in range(bpp, stride):
                row[i] = (row[i] + _paeth(row[i - bpp], prev[i], prev[i - bpp])) & 0xFF
        elif ftype != 0:
            raise ValueError(f"{path}: unknown PNG filter type {ftype}")

        prev = row
        if bpp == 3:
            rgb[out_off : out_off + stride] = row
            out_off += stride
        else:
            # Strip alpha via fast slicing
            rgb[out_off : out_off + width * 3 : 3] = row[0::4]
            rgb[out_off + 1 : out_off + width * 3 : 3] = row[1::4]
            rgb[out_off + 2 : out_off + width * 3 : 3] = row[2::4]
            out_off += width * 3

    return width, height, rgb


def luma_u8(r: int, g: int, b: int) -> float:
    return (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255.0


def percentile(sorted_vals: List[float], p: float) -> float:
    if not sorted_vals:
        return 0.0
    idx = min(len(sorted_vals) - 1, max(0, int(p * (len(sorted_vals) - 1))))
    return sorted_vals[idx]


def analyze_frame_health(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Check resolution, non-black luminance stats, and magenta error pixel count."""
    n = w * h
    magenta = 0
    luma_sum = 0.0
    hist = [0] * 256
    for i in range(0, len(rgb), 3):
        r = rgb[i]
        g = rgb[i + 1]
        b = rgb[i + 2]
        if r > 200 and g < 40 and b > 200:
            magenta += 1
        y = int(0.2126 * r + 0.7152 * g + 0.0722 * b + 0.5)
        if y > 255:
            y = 255
        hist[y] += 1
        luma_sum += y / 255.0

    # Compute p95 from histogram in O(256)
    target95 = int(0.95 * n)
    acc = 0
    p95 = 0.0
    for val, cnt in enumerate(hist):
        acc += cnt
        if acc >= target95:
            p95 = val / 255.0
            break

    return {
        "width": float(w),
        "height": float(h),
        "magenta_pixels": float(magenta),
        "mean_luma": luma_sum / max(n, 1),
        "p95_luma": p95,
    }


def analyze_leaf_shadow_ab(
    w: int, h: int, rgb_with: bytearray, rgb_trunk: bytearray
) -> Dict[str, float]:
    """Compare 02_ground_shadow_with_leaves vs 02b_ground_shadow_trunk_only on sunlit ground pixels."""
    ground_pixels = 0
    newly_shadowed = 0
    drop_sum = 0.0
    luma_trunk_sum = 0.0
    luma_with_sum = 0.0
    shadow_lumas: List[float] = []
    shadow_r_sum = 0.0
    shadow_g_sum = 0.0
    shadow_b_sum = 0.0
    shadow_blue_excess_sum = 0.0

    for i in range(0, len(rgb_trunk), 3):
        rt, gt, bt = rgb_trunk[i], rgb_trunk[i + 1], rgb_trunk[i + 2]
        rw, gw, bw = rgb_with[i], rgb_with[i + 1], rgb_with[i + 2]

        yt = luma_u8(rt, gt, bt)
        yw = luma_u8(rw, gw, bw)

        # Sunlit matte neutral ground mask in 02b (low-saturation bright matte ground, not sky, foliage, or deep trunk shadow).
        # Because 02 and 02b keep leaves visible at the exact same frozen pose and toggle ONLY shadow casting,
        # foreground leaf pixels stay identical across both frames and cannot fake a ground shadow drop.
        chroma_t = max(rt, gt, bt) - min(rt, gt, bt)
        is_green_t = (gt > rt + 6) and (gt > bt + 10)
        is_sunlit_ground = yt >= 0.30 and chroma_t <= 48 and bt >= 20 and (not is_green_t)
        if not is_sunlit_ground:
            continue

        # Also guard against green foliage in 02.
        is_green_w = (gw > rw + 6) and (gw > bw + 10)
        if is_green_w:
            continue

        ground_pixels += 1
        luma_trunk_sum += yt
        luma_with_sum += yw

        if yw <= yt * 0.85 and (yt - yw) >= 0.04:
            newly_shadowed += 1
            drop_sum += (yt - yw) / max(yt, 1e-4)
            shadow_lumas.append(yw)
            shadow_r_sum += rw
            shadow_g_sum += gw
            shadow_b_sum += bw
            shadow_blue_excess_sum += (bw - 0.5 * (rw + gw)) / 255.0

    darkened_frac = newly_shadowed / max(ground_pixels, 1)
    mean_footprint_drop = drop_sum / max(newly_shadowed, 1)
    shadow_lumas.sort()
    mean_shadow_luma = sum(shadow_lumas) / max(len(shadow_lumas), 1)
    p10_shadow_luma = percentile(shadow_lumas, 0.10)
    mean_shadow_r = shadow_r_sum / max(newly_shadowed, 1)
    mean_shadow_g = shadow_g_sum / max(newly_shadowed, 1)
    mean_shadow_b = shadow_b_sum / max(newly_shadowed, 1)
    return {
        "ground_pixels": float(ground_pixels),
        "newly_shadowed_pixels": float(newly_shadowed),
        "darkened_ground_frac": darkened_frac,
        "mean_footprint_drop_frac": mean_footprint_drop,
        "mean_ground_luma_trunk_only": luma_trunk_sum / max(ground_pixels, 1),
        "mean_ground_luma_with_leaves": luma_with_sum / max(ground_pixels, 1),
        "mean_shadow_luma": mean_shadow_luma,
        "p10_shadow_luma": p10_shadow_luma,
        "mean_shadow_blue_excess": shadow_blue_excess_sum / max(newly_shadowed, 1),
        "shadow_b_over_r": mean_shadow_b / max(mean_shadow_r, 1.0),
        "mean_shadow_r": mean_shadow_r,
        "mean_shadow_g": mean_shadow_g,
        "mean_shadow_b": mean_shadow_b,
    }


def analyze_bark_closeup(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Measure bark texture luminance contrast and Sobel gradient energy on the trunk mask."""
    x0, x1 = int(w * 0.22), int(w * 0.78)
    y0, y1 = int(h * 0.12), int(h * 0.88)

    # Precompute full luminance grid for ROI + 1px border for Sobel
    rw = x1 - x0 + 2
    rh = y1 - y0 + 2
    lum = [0.0] * (rw * rh)
    mask = [False] * (rw * rh)

    for gy in range(rh):
        py = min(h - 1, max(0, y0 - 1 + gy))
        row_base = py * w * 3
        for gx in range(rw):
            px = min(w - 1, max(0, x0 - 1 + gx))
            off = row_base + px * 3
            r, g, b = rgb[off], rgb[off + 1], rgb[off + 2]
            y = luma_u8(r, g, b)
            idx = gy * rw + gx
            lum[idx] = y
            # Exclude bright blue sky, green/crimson foliage, and bright neutral matte background ground.
            chroma = max(r, g, b) - min(r, g, b)
            is_sky = b > r * 1.08 and b > 120
            is_foliage = (g > r + 6 and g > b + 8) or (r > g + 22 and r > b + 18)
            is_bright_ground = y > 0.45 and chroma <= 24
            mask[idx] = (not is_sky) and (not is_foliage) and (not is_bright_ground) and (y > 0.015)

    trunk_lumas: List[float] = []
    grad_sum = 0.0
    grad_count = 0
    roi_pixels = (x1 - x0) * (y1 - y0)

    for gy in range(1, rh - 1):
        row_m1 = (gy - 1) * rw
        row_0 = gy * rw
        row_p1 = (gy + 1) * rw
        for gx in range(1, rw - 1):
            c = row_0 + gx
            if not mask[c]:
                continue
            trunk_lumas.append(lum[c])
            # Only compute Sobel on interior bark pixels so silhouette edge doesn't inflate relief!
            if (
                mask[row_m1 + gx - 1]
                and mask[row_m1 + gx]
                and mask[row_m1 + gx + 1]
                and mask[row_0 + gx - 1]
                and mask[row_0 + gx + 1]
                and mask[row_p1 + gx - 1]
                and mask[row_p1 + gx]
                and mask[row_p1 + gx + 1]
            ):
                sx = (
                    -lum[row_m1 + gx - 1]
                    + lum[row_m1 + gx + 1]
                    - 2.0 * lum[row_0 + gx - 1]
                    + 2.0 * lum[row_0 + gx + 1]
                    - lum[row_p1 + gx - 1]
                    + lum[row_p1 + gx + 1]
                )
                sy = (
                    -lum[row_m1 + gx - 1]
                    - 2.0 * lum[row_m1 + gx]
                    - lum[row_m1 + gx + 1]
                    + lum[row_p1 + gx - 1]
                    + 2.0 * lum[row_p1 + gx]
                    + lum[row_p1 + gx + 1]
                )
                grad_sum += math.hypot(sx, sy) * 0.25
                grad_count += 1

    if not trunk_lumas:
        return {
            "trunk_coverage_frac": 0.0,
            "trunk_mean_luma": 0.0,
            "trunk_luma_std_norm": 0.0,
            "trunk_grad_energy_norm": 0.0,
            "trunk_contrast_p90_p10": 0.0,
        }

    mean_l = sum(trunk_lumas) / len(trunk_lumas)
    var_l = sum((v - mean_l) ** 2 for v in trunk_lumas) / len(trunk_lumas)
    std_l = math.sqrt(var_l)
    sorted_l = sorted(trunk_lumas)
    contrast = percentile(sorted_l, 0.90) - percentile(sorted_l, 0.10)
    mean_grad = grad_sum / max(grad_count, 1)

    return {
        "trunk_coverage_frac": len(trunk_lumas) / max(roi_pixels, 1),
        "trunk_mean_luma": mean_l,
        "trunk_luma_std_norm": std_l / max(mean_l, 1e-3),
        "trunk_grad_energy_norm": mean_grad / max(mean_l, 1e-3),
        "trunk_contrast_p90_p10": contrast,
    }


def analyze_bark_directional_delta(
    w: int, h: int, rgb_a: bytearray, rgb_b: bytearray
) -> Dict[str, float]:
    """Compare 03_bark_macro_closeup vs 03b_bark_rotated_sun on the trunk ROI to verify directional lighting & horizon response."""
    x0, x1 = int(w * 0.25), int(w * 0.75)
    y0, y1 = int(h * 0.15), int(h * 0.85)
    diffs: List[float] = []
    for py in range(y0, y1):
        row_base = py * w * 3
        for px in range(x0, x1):
            off = row_base + px * 3
            ra, ga, ba = rgb_a[off], rgb_a[off + 1], rgb_a[off + 2]
            rb, gb, bb = rgb_b[off], rgb_b[off + 1], rgb_b[off + 2]
            ya = luma_u8(ra, ga, ba)
            yb = luma_u8(rb, gb, bb)
            chroma_a = max(ra, ga, ba) - min(ra, ga, ba)
            is_sky = ba > ra * 1.08 and ba > 120
            is_foliage = ga > ra + 6 and ga > ba + 8
            is_bright_ground = ya > 0.40 and chroma_a <= 38
            if (not is_sky) and (not is_foliage) and (not is_bright_ground) and (ya > 0.015):
                diffs.append(abs(ya - yb))
    if not diffs:
        return {"trunk_pixels": 0.0, "mean_abs_luma_diff": 0.0}
    return {
        "trunk_pixels": float(len(diffs)),
        "mean_abs_luma_diff": sum(diffs) / len(diffs),
    }


def analyze_canopy_closeup(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Verify sunlit vs shaded outward leaf shading on 04_canopy_leaf_closeup.png."""
    leaf_lumas: List[float] = []
    total = w * h
    for i in range(0, len(rgb), 3):
        r, g, b = rgb[i], rgb[i + 1], rgb[i + 2]
        # Foliage pixels: green-dominant living leaves
        if g > r and g > b + 4 and g > 14:
            leaf_lumas.append(luma_u8(r, g, b))

    if not leaf_lumas:
        return {
            "canopy_leaf_coverage_frac": 0.0,
            "canopy_mean_luma": 0.0,
            "canopy_contrast_p90_p10": 0.0,
        }
    sorted_l = sorted(leaf_lumas)
    return {
        "canopy_leaf_coverage_frac": len(leaf_lumas) / max(total, 1),
        "canopy_mean_luma": sum(leaf_lumas) / len(leaf_lumas),
        "canopy_contrast_p90_p10": percentile(sorted_l, 0.90) - percentile(sorted_l, 0.10),
    }


def analyze_maple_closeup(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Verify crimson palmate Japanese Maple foliage coverage, shading contrast, and SDF silhouette sharpness."""
    leaf_lumas: List[float] = []
    bg_count = 0
    total = w * h
    for i in range(0, len(rgb), 3):
        r, g, b = rgb[i], rgb[i + 1], rgb[i + 2]
        # Crimson / red-warm Japanese Maple leaves: red clearly dominates green and blue.
        if r > g + 14 and r > b + 10 and r > 28:
            leaf_lumas.append(luma_u8(r, g, b))
        elif b > r * 1.05 or (abs(r - g) < 28 and luma_u8(r, g, b) > 0.25):
            bg_count += 1

    if not leaf_lumas:
        return {
            "maple_leaf_coverage_frac": 0.0,
            "maple_bg_gap_frac": bg_count / max(total, 1),
            "maple_mean_luma": 0.0,
            "maple_contrast_p90_p10": 0.0,
        }
    sorted_l = sorted(leaf_lumas)
    return {
        "maple_leaf_coverage_frac": len(leaf_lumas) / max(total, 1),
        "maple_bg_gap_frac": bg_count / max(total, 1),
        "maple_mean_luma": sum(leaf_lumas) / len(leaf_lumas),
        "maple_contrast_p90_p10": percentile(sorted_l, 0.90) - percentile(sorted_l, 0.10),
    }


def analyze_bark_shadow_floor(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Measure crushed obsidian-black shadow fraction on the trunk ROI (including luma <= 0.015)."""
    x0, x1 = int(w * 0.28), int(w * 0.72)
    y0, y1 = int(h * 0.12), int(h * 0.88)
    trunk_lumas: List[float] = []
    crushed = 0
    for py in range(y0, y1):
        row_base = py * w * 3
        for px in range(x0, x1):
            off = row_base + px * 3
            r, g, b = rgb[off], rgb[off + 1], rgb[off + 2]
            y = luma_u8(r, g, b)
            chroma = max(r, g, b) - min(r, g, b)
            is_sky = b > r * 1.08 and b > 120
            is_foliage = (g > r + 6 and g > b + 8) or (r > g + 22 and r > b + 18)
            is_bright_ground = y > 0.45 and chroma <= 24
            if (not is_sky) and (not is_foliage) and (not is_bright_ground):
                trunk_lumas.append(y)
                if y < 0.03:
                    crushed += 1
    if not trunk_lumas:
        return {"trunk_pixels": 0.0, "crushed_black_frac": 1.0, "p10_luma": 0.0}
    trunk_lumas.sort()
    return {
        "trunk_pixels": float(len(trunk_lumas)),
        "crushed_black_frac": crushed / len(trunk_lumas),
        "p10_luma": percentile(trunk_lumas, 0.10),
    }


def analyze_leaf_metallic_wash(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Detect unnatural blue-cyan or blue-purple metallic double-Fresnel wash on foliage close-ups."""
    fg = 0
    blue_metallic = 0
    purple_foil = 0
    for i in range(0, len(rgb), 3):
        r, g, b = rgb[i], rgb[i + 1], rgb[i + 2]
        y = luma_u8(r, g, b)
        chroma = max(r, g, b) - min(r, g, b)
        is_sky = b > 135 and g > 135 and r > 100
        is_bg_ground = y > 0.35 and chroma <= 24
        if is_sky or is_bg_ground:
            continue
        fg += 1
        if b > r + 18 and b >= g - 4 and y > 0.04:
            blue_metallic += 1
        if b > g + 16 and b > r * 0.85 and y > 0.04:
            purple_foil += 1
    return {
        "fg_pixels": float(fg),
        "blue_metallic_frac": blue_metallic / max(fg, 1),
        "purple_foil_frac": purple_foil / max(fg, 1),
    }


def main() -> int:
    out_dir = sys.argv[1] if len(sys.argv) > 1 else "/tmp/telperion-gallery/ue-visual-qa"
    metrics_path = os.path.join(out_dir, "metrics.json")
    if not os.path.isfile(metrics_path):
        print(f"FAIL: missing {metrics_path}", file=sys.stderr)
        return 1

    with open(metrics_path, "r", encoding="utf-8") as f:
        metrics = json.load(f)

    images: Dict[str, Tuple[int, int, bytearray]] = {}
    for name in REQUIRED_PNGS:
        p = os.path.join(out_dir, name)
        if not os.path.isfile(p):
            print(f"FAIL: missing required PNG {p}", file=sys.stderr)
            return 1
        images[name] = read_png_rgb(p)

    checks: List[Tuple[str, bool, str]] = []

    # Gate 1: Material Slot & Shadow Flag Gate
    leaf_idx = metrics.get("leaf_section_material_index", -1)
    flower_count = int(metrics.get("flower_instance_count", 0))
    flower_idx = metrics.get("flower_section_material_index", -1)
    cherry_flower_count = int(metrics.get("cherry_flower_instance_count", 0))
    cherry_leaf_idx = metrics.get("cherry_leaf_section_material_index", -1)
    cherry_flower_idx = metrics.get("cherry_flower_section_material_index", -1)
    maple_leaf_idx = metrics.get("maple_leaf_section_material_index", -1)
    maple_leaf_count = int(metrics.get("maple_leaf_instance_count", 0))
    maple_cast_shadow = bool(metrics.get("maple_leaf_cast_shadow", False))

    slot_ok = (
        bool(metrics.get("wood_material_bound"))
        and bool(metrics.get("leaf_material_bound"))
        and bool(metrics.get("leaf_cast_shadow"))
        and bool(metrics.get("leaf_evaluate_wpo"))
        and leaf_idx == 0
        and (flower_count == 0 or flower_idx == 0)
        and cherry_flower_count > 0
        and cherry_leaf_idx == 0
        and cherry_flower_idx == 0
        and maple_leaf_count > 0
        and maple_leaf_idx == 0
        and maple_cast_shadow
    )
    checks.append((
        "Material Slot & Shadow Flags",
        slot_ok,
        f"leaf_idx={leaf_idx}, cherry_leaf_idx={cherry_leaf_idx}, cherry_flower_idx={cherry_flower_idx} "
        f"(flowers={cherry_flower_count}), maple_leaf_idx={maple_leaf_idx} (leaves={maple_leaf_count}), "
        f"cast_shadow={metrics.get('leaf_cast_shadow')}, wpo={metrics.get('leaf_evaluate_wpo')}",
    ))

    # Gate 2: Leaf Shadow A/B Proof
    w2, h2, rgb_with = images["02_ground_shadow_with_leaves.png"]
    w2b, h2b, rgb_trunk = images["02b_ground_shadow_trunk_only.png"]
    ab = None
    if (w2, h2) != (w2b, h2b):
        checks.append(("Leaf Shadow A/B Proof", False, f"dimension mismatch {w2}x{h2} vs {w2b}x{h2b}"))
    else:
        ab = analyze_leaf_shadow_ab(w2, h2, rgb_with, rgb_trunk)
        ab_ok = (
            ab["ground_pixels"] >= 50000
            and ab["darkened_ground_frac"] >= 0.05
            and ab["mean_footprint_drop_frac"] >= 0.20
        )
        checks.append((
            "Leaf Shadow A/B Proof",
            ab_ok,
            f"darkened_ground={ab['darkened_ground_frac']*100:.2f}% (>=5%), "
            f"footprint_luma_drop={ab['mean_footprint_drop_frac']*100:.2f}% (>=20%), "
            f"ground_px={int(ab['ground_pixels'])}, shadowed_px={int(ab['newly_shadowed_pixels'])}",
        ))

    # Gate 3: Bark Texture & Relief Gate
    w3, h3, rgb_bark = images["03_bark_macro_closeup.png"]
    bark = analyze_bark_closeup(w3, h3, rgb_bark)
    bark_ok = (
        bark["trunk_coverage_frac"] >= 0.15
        and bark["trunk_luma_std_norm"] >= 0.14
        and bark["trunk_grad_energy_norm"] >= 0.14
        and bark["trunk_contrast_p90_p10"] >= 0.06
    )
    checks.append((
        "Bark Texture & Relief",
        bark_ok,
        f"coverage={bark['trunk_coverage_frac']*100:.1f}%, mean_luma={bark['trunk_mean_luma']:.3f}, "
        f"std_norm={bark['trunk_luma_std_norm']:.3f} (>=0.14), grad_norm={bark['trunk_grad_energy_norm']:.3f} (>=0.14), "
        f"p90-p10={bark['trunk_contrast_p90_p10']:.3f} (>=0.06)",
    ))

    # Gate 3b: Oak Bark Directional Sun Response (overall directional lighting + POM horizon self-shadowing delta)
    w3b, h3b, rgb_bark_rot = images["03b_bark_rotated_sun.png"]
    bark_dir = analyze_bark_directional_delta(w3, h3, rgb_bark, rgb_bark_rot) if (w3, h3) == (w3b, h3b) else {"trunk_pixels": 0.0, "mean_abs_luma_diff": 0.0}
    bark_dir_ok = bark_dir["trunk_pixels"] >= 50000 and bark_dir["mean_abs_luma_diff"] >= 0.04
    checks.append((
        "Bark Directional Response",
        bark_dir_ok,
        f"trunk_px={int(bark_dir['trunk_pixels'])}, mean_abs_luma_diff={bark_dir['mean_abs_luma_diff']:.3f} (>=0.04)",
    ))

    # Gate 4a: Canopy Outward Shading Gate
    w4, h4, rgb_canopy = images["04_canopy_leaf_closeup.png"]
    canopy = analyze_canopy_closeup(w4, h4, rgb_canopy)
    canopy_ok = (
        canopy["canopy_leaf_coverage_frac"] >= 0.12
        and canopy["canopy_mean_luma"] >= 0.08
        and canopy["canopy_contrast_p90_p10"] >= 0.10
    )
    checks.append((
        "Canopy Outward Shading",
        canopy_ok,
        f"leaf_cov={canopy['canopy_leaf_coverage_frac']*100:.1f}% (>=12%), "
        f"mean_luma={canopy['canopy_mean_luma']:.3f} (>=0.08), p90-p10={canopy['canopy_contrast_p90_p10']:.3f} (>=0.10)",
    ))

    # Gate 4a-maple: Japanese Maple 1024^2 SDF Palmate Leaf Cutout, Shading & Shadow A/B Proof
    w6, h6, rgb_maple = images["06_maple_leaf_closeup.png"]
    maple_st = analyze_maple_closeup(w6, h6, rgb_maple)
    w7, h7, rgb_m_with = images["07_maple_ground_shadow_with_leaves.png"]
    w7b, h7b, rgb_m_trunk = images["07b_maple_ground_shadow_trunk_only.png"]
    maple_ab = analyze_leaf_shadow_ab(w7, h7, rgb_m_with, rgb_m_trunk)
    maple_fps = float(metrics.get("maple_gpu_fps", 0.0))
    maple_ok = (
        maple_st["maple_leaf_coverage_frac"] >= 0.08
        and maple_st["maple_bg_gap_frac"] >= 0.08
        and maple_st["maple_mean_luma"] >= 0.06
        and maple_st["maple_contrast_p90_p10"] >= 0.08
        and maple_ab["ground_pixels"] >= 50000
        and maple_ab["darkened_ground_frac"] >= 0.03
        and maple_ab["mean_footprint_drop_frac"] >= 0.18
        and maple_fps >= 60.0
    )
    checks.append((
        "Japanese Maple SDF & Shadows",
        maple_ok,
        f"leaf_cov={maple_st['maple_leaf_coverage_frac']*100:.1f}%, bg_gaps={maple_st['maple_bg_gap_frac']*100:.1f}%, "
        f"p90-p10={maple_st['maple_contrast_p90_p10']:.3f}, shadow_ground={maple_ab['darkened_ground_frac']*100:.2f}% "
        f"(drop={maple_ab['mean_footprint_drop_frac']*100:.1f}%), fps={maple_fps:.1f}",
    ))

    # Gate 4b-maple: Japanese Maple Bark Close-Up
    w8, h8, rgb_mbark = images["08_maple_bark_closeup.png"]
    mbark = analyze_bark_closeup(w8, h8, rgb_mbark)
    mbark_ok = (
        mbark["trunk_coverage_frac"] >= 0.12
        and mbark["trunk_luma_std_norm"] >= 0.08
        and mbark["trunk_grad_energy_norm"] >= 0.05
    )
    checks.append((
        "Japanese Maple Bark Close-Up",
        mbark_ok,
        f"coverage={mbark['trunk_coverage_frac']*100:.1f}% (>=12%), mean_luma={mbark['trunk_mean_luma']:.3f}, "
        f"std_norm={mbark['trunk_luma_std_norm']:.3f} (>=0.08), grad_norm={mbark['trunk_grad_energy_norm']:.3f} (>=0.05)",
    ))

    # Gate 4c-parity: Shadow Floor & Neutral Daylight Cast (no pitch-black or navy/electric-blue ground shadows)
    shadow_floor_ok = (
        ab is not None
        and ab["newly_shadowed_pixels"] >= 10000
        and maple_ab["newly_shadowed_pixels"] >= 10000
        and ab["mean_shadow_luma"] >= 0.14
        and ab["p10_shadow_luma"] >= 0.06
        and ab["mean_shadow_blue_excess"] <= 0.085
        and ab["shadow_b_over_r"] <= 1.55
        and maple_ab["mean_shadow_luma"] >= 0.14
        and maple_ab["p10_shadow_luma"] >= 0.06
        and maple_ab["mean_shadow_blue_excess"] <= 0.085
        and maple_ab["shadow_b_over_r"] <= 1.55
    )
    oak_sh = ab if ab is not None else {
        "mean_shadow_luma": 0.0, "p10_shadow_luma": 0.0,
        "mean_shadow_blue_excess": 1.0, "shadow_b_over_r": 9.9,
    }
    checks.append((
        "Shadow Floor & Neutral Cast",
        shadow_floor_ok,
        f"oak(y={oak_sh['mean_shadow_luma']:.3f}, p10={oak_sh['p10_shadow_luma']:.3f}, b_ex={oak_sh['mean_shadow_blue_excess']:.3f}, B/R={oak_sh['shadow_b_over_r']:.2f}) "
        f"maple(y={maple_ab['mean_shadow_luma']:.3f}, p10={maple_ab['p10_shadow_luma']:.3f}, b_ex={maple_ab['mean_shadow_blue_excess']:.3f}, B/R={maple_ab['shadow_b_over_r']:.2f})",
    ))

    # Gate 4d-parity: Bark Shadow Floor (no obsidian-black crushed crevices on Oak or Maple macro)
    oak_floor = analyze_bark_shadow_floor(w3, h3, rgb_bark)
    maple_floor = analyze_bark_shadow_floor(w8, h8, rgb_mbark)
    bark_floor_ok = (
        oak_floor["trunk_pixels"] >= 50000
        and maple_floor["trunk_pixels"] >= 50000
        and oak_floor["crushed_black_frac"] <= 0.08
        and oak_floor["p10_luma"] >= 0.04
        and maple_floor["crushed_black_frac"] <= 0.08
        and maple_floor["p10_luma"] >= 0.04
    )
    checks.append((
        "Bark Shadow Floor (No Crush)",
        bark_floor_ok,
        f"oak(crushed={oak_floor['crushed_black_frac']*100:.2f}%<=8%, p10={oak_floor['p10_luma']:.3f}>=0.04) "
        f"maple(crushed={maple_floor['crushed_black_frac']*100:.2f}%<=8%, p10={maple_floor['p10_luma']:.3f}>=0.04)",
    ))

    # Gate 4e-parity: Foliage Metallic / Grazing Wash (catches double-Fresnel blue-cyan / purple foil)
    oak_wash = analyze_leaf_metallic_wash(w4, h4, rgb_canopy)
    maple_wash = analyze_leaf_metallic_wash(w6, h6, rgb_maple)
    wash_ok = (
        oak_wash["fg_pixels"] >= 50000
        and maple_wash["fg_pixels"] >= 50000
        and oak_wash["blue_metallic_frac"] <= 0.015
        and maple_wash["blue_metallic_frac"] <= 0.015
        and maple_wash["purple_foil_frac"] <= 0.02
    )
    checks.append((
        "Foliage No Metallic Wash",
        wash_ok,
        f"oak(blue={oak_wash['blue_metallic_frac']*100:.2f}%<=1.5%) "
        f"maple(blue={maple_wash['blue_metallic_frac']*100:.2f}%<=1.5%, purple={maple_wash['purple_foil_frac']*100:.2f}%<=2.0%)",
    ))

    # Gate 4b: Frame Health & Zero Magenta Artifact Gate across all 5 PNGs
    health_ok = True
    total_magenta = 0
    min_luma = 1.0
    min_dim = (99999, 99999)
    for name in REQUIRED_PNGS:
        w, h, rgb = images[name]
        st = analyze_frame_health(w, h, rgb)
        total_magenta += int(st["magenta_pixels"])
        min_luma = min(min_luma, st["mean_luma"])
        min_dim = (min(min_dim[0], w), min(min_dim[1], h))
        if w < 1280 or h < 720 or st["magenta_pixels"] > 0 or st["mean_luma"] < 0.04 or st["p95_luma"] < 0.15:
            health_ok = False
    checks.append((
        "Frame Health & Zero Magenta",
        health_ok,
        f"min_res={min_dim[0]}x{min_dim[1]} (>=1280x720), min_mean_luma={min_luma:.3f} (>=0.04), magenta_px={total_magenta} (==0)",
    ))

    # Gate 4c: Performance Gate (Age-40 Oak >= 60 FPS over >= 120 GPU-synced animated frames)
    preset_id = str(metrics.get("preset_id", ""))
    age_years = int(metrics.get("age_years", 0))
    bench_frames = int(metrics.get("bench_frames", 0))
    bench_sim_s = float(metrics.get("bench_sim_elapsed_s", 0.0))
    bench_gpu_synced = bool(metrics.get("bench_gpu_synced", False))
    gpu_fps = float(metrics.get("gpu_fps", 0.0))
    gpu_ms = float(metrics.get("gpu_frame_ms", 0.0))
    cpu_ms = float(metrics.get("cpu_tick_ms", 0.0))
    fps_ok = (
        preset_id == "oregon-white-oak"
        and age_years >= 40
        and bench_frames >= 120
        and bench_sim_s >= 1.9
        and bench_gpu_synced
        and gpu_fps >= 60.0
    )
    checks.append((
        "Age-40 Vulkan Performance",
        fps_ok,
        f"preset={preset_id} age={age_years} frames={bench_frames} sim={bench_sim_s:.2f}s "
        f"gpu_sync={bench_gpu_synced} gpu_fps={gpu_fps:.1f} (>=60), gpu_frame_ms={gpu_ms:.3f} ms, cpu_tick_ms={cpu_ms:.4f} ms",
    ))

    # Print crisp pass/fail summary table
    print("\n=== Telperion UE 5.9 Visual QA Verification Summary ===")
    print(f"Directory: {out_dir}")
    print(f"{'Gate':<30} | {'Status':<6} | Details")
    print("-" * 110)
    all_pass = True
    for name, ok, detail in checks:
        status = "PASS" if ok else "FAIL"
        if not ok:
            all_pass = False
        print(f"{name:<30} | {status:<6} | {detail}")
    print("-" * 110)
    print(f"OVERALL: {'PASS' if all_pass else 'FAIL'}\n")
    return 0 if all_pass else 1


if __name__ == "__main__":
    raise SystemExit(main())
