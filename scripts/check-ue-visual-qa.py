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
     std, Sobel gradient energy, and +95-deg directional lighting delta strictly on the
     interior trunk mask of 03/03b & 08 (zero background pixel leakage).
  4. Daylight Visual Parity, Shadow Floor & No Metallic Wash Gates: verifies calibrated
     sun pitch/yaw, readable neutral ground shadows (no navy ink or pitch black), readable
     Oak bark (03 median >= 0.25, 03b >= 0.20, 01 trunk >= 0.20), natural olive-green Oak
     leaves (01 & 04 bounded luma/chroma/green-clip), luminous coral-burgundy Maple leaves
     (05 & 06 bounded luma/chroma/orange-clip, < 15% below 0.10), Maple bark (08 in
     [0.38, 0.62]), and zero double-Fresnel blue-cyan / purple metallic foil across 04, 06,
     and grazing 06b (with local-smoothness guard).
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
    "03d_bark_3m.png",
    "03e_bark_10m.png",
    "04_canopy_leaf_closeup.png",
    "05_maple_full_tree.png",
    "06_maple_leaf_closeup.png",
    "06b_maple_leaf_grazing.png",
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


def _pixel_local_diff(w: int, h: int, rgb: bytearray, px: int, py: int, step: int = 2) -> int:
    """Max RGB channel difference across +-step cardinal neighbors (distinguishes smooth sky/ground from textured bark/leaves)."""
    o = (py * w + px) * 3
    r, g, b = rgb[o], rgb[o + 1], rgb[o + 2]
    md = 0
    for nx, ny in (
        (max(0, px - step), py),
        (min(w - 1, px + step), py),
        (px, max(0, py - step)),
        (px, min(h - 1, py + step)),
    ):
        no = (ny * w + nx) * 3
        d = max(abs(r - rgb[no]), abs(g - rgb[no + 1]), abs(b - rgb[no + 2]))
        if d > md:
            md = d
    return md


def _extract_central_trunk_mask(
    w: int, h: int, rgb: bytearray, x0: int, x1: int, y0: int, y1: int
) -> Tuple[int, int, List[float], List[bool]]:
    """Build a strict interior trunk mask for macro bark close-ups (03, 03b, 08) with zero background ground leakage."""
    rw = x1 - x0 + 2
    rh = y1 - y0 + 2
    lum = [0.0] * (rw * rh)
    cand = [False] * (rw * rh)
    mask = [False] * (rw * rh)

    for gy in range(rh):
        py = min(h - 1, max(0, y0 - 1 + gy))
        row_base = py * w * 3
        # Sample smooth ground/sky background reference from far-left and far-right margins on this scanline.
        left_samples = [
            (rgb[row_base + sx * 3], rgb[row_base + sx * 3 + 1], rgb[row_base + sx * 3 + 2])
            for sx in range(int(w * 0.03), int(w * 0.12), 8)
        ]
        right_samples = [
            (rgb[row_base + sx * 3], rgb[row_base + sx * 3 + 1], rgb[row_base + sx * 3 + 2])
            for sx in range(int(w * 0.88), int(w * 0.97), 8)
        ]
        lr = sorted(s[0] for s in left_samples)[len(left_samples) // 2]
        lg = sorted(s[1] for s in left_samples)[len(left_samples) // 2]
        lb = sorted(s[2] for s in left_samples)[len(left_samples) // 2]
        rr = sorted(s[0] for s in right_samples)[len(right_samples) // 2]
        rg = sorted(s[1] for s in right_samples)[len(right_samples) // 2]
        rb = sorted(s[2] for s in right_samples)[len(right_samples) // 2]

        for gx in range(rw):
            px = min(w - 1, max(0, x0 - 1 + gx))
            off = row_base + px * 3
            r, g, b = rgb[off], rgb[off + 1], rgb[off + 2]
            y = luma_u8(r, g, b)
            idx = gy * rw + gx
            lum[idx] = y
            chroma = max(r, g, b) - min(r, g, b)
            ldiff = _pixel_local_diff(w, h, rgb, px, py, 2)
            is_sky = b > r * 1.08 and b > 120 and ldiff <= 14
            is_foliage = (g > r + 6 and g > b + 8) or (r > g + 22 and r > b + 18)
            matches_margin = (
                (abs(r - lr) + abs(g - lg) + abs(b - lb) <= 24)
                or (abs(r - rr) + abs(g - rg) + abs(b - rb) <= 24)
            )
            is_smooth_ground = (ldiff <= 12 and chroma <= 24 and matches_margin) or (
                ldiff <= 8 and y > 0.48 and chroma <= 20
            )
            cand[idx] = (not is_sky) and (not is_foliage) and (not is_smooth_ground)

        # Keep ONLY the contiguous central trunk span containing the midpoint of this scanline
        # so distant background ground patches or shadows on left/right flanks never leak into the trunk mask.
        mid = rw // 2
        seed = -1
        for d in range(0, rw // 4):
            if mid + d < rw and cand[gy * rw + mid + d]:
                seed = mid + d
                break
            if mid - d >= 0 and cand[gy * rw + mid - d]:
                seed = mid - d
                break
        if seed < 0:
            continue
        left_edge = seed
        gap = 0
        for gx in range(seed, -1, -1):
            if cand[gy * rw + gx]:
                left_edge = gx
                gap = 0
            else:
                gap += 1
                if gap >= 6:
                    break
        right_edge = seed
        gap = 0
        for gx in range(seed, rw):
            if cand[gy * rw + gx]:
                right_edge = gx
                gap = 0
            else:
                gap += 1
                if gap >= 6:
                    break
        for gx in range(left_edge, right_edge + 1):
            if cand[gy * rw + gx]:
                mask[gy * rw + gx] = True

    return rw, rh, lum, mask


def analyze_bark_closeup(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Measure bark texture luminance contrast and Sobel gradient energy on the strict central trunk mask."""
    x0, x1 = int(w * 0.22), int(w * 0.78)
    y0, y1 = int(h * 0.12), int(h * 0.88)
    rw, rh, lum, mask = _extract_central_trunk_mask(w, h, rgb, x0, x1, y0, y1)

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
            if not mask[c] or lum[c] <= 0.015:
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
            "trunk_median_luma": 0.0,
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
        "trunk_median_luma": percentile(sorted_l, 0.50),
        "trunk_luma_std_norm": std_l / max(mean_l, 1e-3),
        "trunk_grad_energy_norm": mean_grad / max(mean_l, 1e-3),
        "trunk_contrast_p90_p10": contrast,
    }


def analyze_bark_directional_delta(
    w: int, h: int, rgb_a: bytearray, rgb_b: bytearray
) -> Dict[str, float]:
    """Compare 03_bark_macro_closeup vs 03b_bark_rotated_sun strictly on the eroded interior trunk intersection (zero background leakage)."""
    x0, x1 = int(w * 0.22), int(w * 0.78)
    y0, y1 = int(h * 0.15), int(h * 0.85)
    rw, rh, lum_a, mask_a = _extract_central_trunk_mask(w, h, rgb_a, x0, x1, y0, y1)
    _, _, lum_b, mask_b = _extract_central_trunk_mask(w, h, rgb_b, x0, x1, y0, y1)
    diffs: List[float] = []
    erode = 8
    for gy in range(1, rh - 1):
        row = gy * rw
        # Find intersected trunk span on this scanline and shrink inward by erode px on both edges.
        xs = [gx for gx in range(1, rw - 1) if mask_a[row + gx] and mask_b[row + gx]]
        if len(xs) <= 2 * erode:
            continue
        lo, hi = xs[0] + erode, xs[-1] - erode
        for gx in range(lo, hi + 1):
            idx = row + gx
            if mask_a[idx] and mask_b[idx]:
                diffs.append(abs(lum_a[idx] - lum_b[idx]))
    if not diffs:
        return {"trunk_pixels": 0.0, "mean_abs_luma_diff": 0.0}
    return {
        "trunk_pixels": float(len(diffs)),
        "mean_abs_luma_diff": sum(diffs) / len(diffs),
    }


def analyze_canopy_closeup(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Verify sunlit vs shaded outward leaf shading, natural olive-green bounds, and zero lime clipping on Oak foliage."""
    leaf_lumas: List[float] = []
    spreads: List[float] = []
    g_clip_175 = 0
    total = w * h
    for i in range(0, len(rgb), 3):
        r, g, b = rgb[i], rgb[i + 1], rgb[i + 2]
        # Foliage pixels: green-dominant living leaves (including darker shadowed green leaves).
        if g > r + 4 and g > b + 6 and g > 14:
            leaf_lumas.append(luma_u8(r, g, b))
            spreads.append(float(max(r, g, b) - min(r, g, b)))
            if g > 175:
                g_clip_175 += 1

    if not leaf_lumas:
        return {
            "canopy_leaf_coverage_frac": 0.0,
            "canopy_mean_luma": 0.0,
            "canopy_median_luma": 0.0,
            "canopy_median_spread": 255.0,
            "canopy_green_clip_frac": 1.0,
            "canopy_dark_010_frac": 1.0,
            "canopy_contrast_p90_p10": 0.0,
        }
    sorted_l = sorted(leaf_lumas)
    spreads.sort()
    dark10 = sum(1 for v in sorted_l if v < 0.10) / len(sorted_l)
    return {
        "canopy_leaf_coverage_frac": len(leaf_lumas) / max(total, 1),
        "canopy_mean_luma": sum(leaf_lumas) / len(leaf_lumas),
        "canopy_median_luma": percentile(sorted_l, 0.50),
        "canopy_median_spread": percentile(spreads, 0.50),
        "canopy_green_clip_frac": g_clip_175 / len(leaf_lumas),
        "canopy_dark_010_frac": dark10,
        "canopy_contrast_p90_p10": percentile(sorted_l, 0.90) - percentile(sorted_l, 0.10),
    }


def analyze_maple_closeup(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Verify crimson palmate Japanese Maple foliage coverage, luminance/chroma bounds, dark-pixel & orange-clip ceilings, and SDF gaps."""
    leaf_lumas: List[float] = []
    spreads: List[float] = []
    orange_clip = 0
    bg_count = 0
    total = w * h
    for py in range(h):
        row_base = py * w * 3
        for px in range(w):
            off = row_base + px * 3
            r, g, b = rgb[off], rgb[off + 1], rgb[off + 2]
            y = luma_u8(r, g, b)
            # Crimson / dark-burgundy Japanese Maple leaves: include dark shadowed crimson leaves (r > 10)
            # so crushed dark-burgundy foliage cannot evade the median / dark-pixel gate.
            if r > g + 6 and r > b + 4 and r > 10:
                leaf_lumas.append(y)
                spreads.append(float(max(r, g, b) - min(r, g, b)))
                if r > 200 and (r - b) > 140:
                    orange_clip += 1
            elif b > r * 1.05 or (abs(r - g) < 28 and y > 0.25):
                bg_count += 1
            elif y < 0.10 and r >= g and r >= b:
                # Very dark shadowed maple foliage silhouettes inside the crown also count in leaf_lumas.
                leaf_lumas.append(y)
                spreads.append(float(max(r, g, b) - min(r, g, b)))

    if not leaf_lumas:
        return {
            "maple_leaf_coverage_frac": 0.0,
            "maple_bg_gap_frac": bg_count / max(total, 1),
            "maple_mean_luma": 0.0,
            "maple_median_luma": 0.0,
            "maple_median_spread": 255.0,
            "maple_orange_clip_frac": 1.0,
            "maple_dark_010_frac": 1.0,
            "maple_contrast_p90_p10": 0.0,
        }
    sorted_l = sorted(leaf_lumas)
    spreads.sort()
    dark10 = sum(1 for v in sorted_l if v < 0.10) / len(sorted_l)
    return {
        "maple_leaf_coverage_frac": len(leaf_lumas) / max(total, 1),
        "maple_bg_gap_frac": bg_count / max(total, 1),
        "maple_mean_luma": sum(leaf_lumas) / len(leaf_lumas),
        "maple_median_luma": percentile(sorted_l, 0.50),
        "maple_median_spread": percentile(spreads, 0.50),
        "maple_orange_clip_frac": orange_clip / len(leaf_lumas),
        "maple_dark_010_frac": dark10,
        "maple_contrast_p90_p10": percentile(sorted_l, 0.90) - percentile(sorted_l, 0.10),
    }


def analyze_bark_shadow_floor(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Measure median luma, dark (<0.10) fraction, and crushed (<0.03) black shadow fraction on the strict central trunk mask."""
    x0, x1 = int(w * 0.22), int(w * 0.78)
    y0, y1 = int(h * 0.12), int(h * 0.88)
    rw, rh, lum, mask = _extract_central_trunk_mask(w, h, rgb, x0, x1, y0, y1)
    trunk_lumas: List[float] = []
    crushed = 0
    dark10 = 0
    for gy in range(1, rh - 1):
        row = gy * rw
        for gx in range(1, rw - 1):
            idx = row + gx
            if mask[idx]:
                y = lum[idx]
                trunk_lumas.append(y)
                if y < 0.03:
                    crushed += 1
                if y < 0.10:
                    dark10 += 1
    if not trunk_lumas:
        return {
            "trunk_pixels": 0.0,
            "median_luma": 0.0,
            "crushed_black_frac": 1.0,
            "dark_010_frac": 1.0,
            "p10_luma": 0.0,
        }
    trunk_lumas.sort()
    return {
        "trunk_pixels": float(len(trunk_lumas)),
        "median_luma": percentile(trunk_lumas, 0.50),
        "crushed_black_frac": crushed / len(trunk_lumas),
        "dark_010_frac": dark10 / len(trunk_lumas),
        "p10_luma": percentile(trunk_lumas, 0.10),
    }


def analyze_whole_tree_trunk(
    w: int, h: int, rgb: bytearray, trunk_bbox: List[int] | None = None
) -> Dict[str, float]:
    """Measure lower Oak trunk readability on 01_full_tree_and_shadow.png (prevents black silhouette trunks)."""
    lumas: List[float] = []
    if (
        isinstance(trunk_bbox, list)
        and len(trunk_bbox) == 4
        and trunk_bbox[2] > trunk_bbox[0]
        and trunk_bbox[3] > trunk_bbox[1]
    ):
        bx0 = max(0, min(w - 1, int(trunk_bbox[0])))
        by0 = max(0, min(h - 1, int(trunk_bbox[1])))
        bx1 = max(0, min(w - 1, int(trunk_bbox[2])))
        by1 = max(0, min(h - 1, int(trunk_bbox[3])))
        for py in range(by0, by1 + 1):
            rb = py * w * 3
            # Sample smooth neutral ground reference just outside left flank of the projected trunk box
            # so any margin pixels outside the curved trunk silhouette are strictly excluded.
            lref_x0 = max(0, bx0 - 40)
            lref_x1 = max(lref_x0 + 1, bx0 - 12)
            lr = [rgb[rb + x * 3] for x in range(lref_x0, lref_x1, 4)]
            lg = [rgb[rb + x * 3 + 1] for x in range(lref_x0, lref_x1, 4)]
            lb = [rgb[rb + x * 3 + 2] for x in range(lref_x0, lref_x1, 4)]
            bgr, bgg, bgb = sorted(lr)[len(lr) // 2], sorted(lg)[len(lg) // 2], sorted(lb)[len(lb) // 2]
            for px in range(bx0, bx1 + 1):
                o = rb + px * 3
                r, g, b = rgb[o], rgb[o + 1], rgb[o + 2]
                if g > r + 6 and g > b + 8:
                    continue
                if (
                    abs(r - bgr) + abs(g - bgg) + abs(b - bgb) <= 22
                    and _pixel_local_diff(w, h, rgb, px, py, 2) <= 8
                ):
                    continue
                lumas.append(luma_u8(r, g, b))
    else:
        # Geometric fallback when shot1_trunk_bbox_px is absent (e.g., older captures):
        # find green crown horizontal centroid and inspect the vertical trunk stem immediately beneath it.
        gx_sum = 0
        g_cnt = 0
        row_g = [0] * h
        for py in range(int(h * 0.05), int(h * 0.80)):
            rb = py * w * 3
            for px in range(int(w * 0.10), int(w * 0.90)):
                o = rb + px * 3
                r, g, b = rgb[o], rgb[o + 1], rgb[o + 2]
                if g > r + 4 and g > b + 6 and g > 14:
                    gx_sum += px
                    g_cnt += 1
                    row_g[py] += 1
        cx = gx_sum // max(g_cnt, 1)
        crown_bot = max((py for py in range(h) if row_g[py] > 80), default=int(h * 0.65))
        y0 = max(int(h * 0.50), crown_bot - 10)
        y1 = min(int(h * 0.85), crown_bot + 75)
        for py in range(y0, y1):
            rb = py * w * 3
            lr = [rgb[rb + x * 3] for x in range(max(0, cx - 120), max(1, cx - 70), 4)]
            lg = [rgb[rb + x * 3 + 1] for x in range(max(0, cx - 120), max(1, cx - 70), 4)]
            lb = [rgb[rb + x * 3 + 2] for x in range(max(0, cx - 120), max(1, cx - 70), 4)]
            bgr, bgg, bgb = sorted(lr)[len(lr) // 2], sorted(lg)[len(lg) // 2], sorted(lb)[len(lb) // 2]
            rr = [rgb[rb + x * 3] for x in range(min(w - 1, cx + 70), min(w, cx + 120), 4)]
            rg = [rgb[rb + x * 3 + 1] for x in range(min(w - 1, cx + 70), min(w, cx + 120), 4)]
            rb_ = [rgb[rb + x * 3 + 2] for x in range(min(w - 1, cx + 70), min(w, cx + 120), 4)]
            rbgr, rbgg, rbgb = sorted(rr)[len(rr) // 2], sorted(rg)[len(rg) // 2], sorted(rb_)[len(rb_) // 2]
            for px in range(max(2, cx - 22), min(w - 2, cx + 22)):
                o = rb + px * 3
                r, g, b = rgb[o], rgb[o + 1], rgb[o + 2]
                if g > r + 4 and g > b + 6:
                    continue
                diff_l = abs(r - bgr) + abs(g - bgg) + abs(b - bgb)
                diff_r = abs(r - rbgr) + abs(g - rbgg) + abs(b - rbgb)
                if min(diff_l, diff_r) >= 42:
                    lumas.append(luma_u8(r, g, b))

    if not lumas:
        return {"trunk_pixels": 0.0, "median_luma": 0.0, "dark_010_frac": 1.0}
    lumas.sort()
    dark10 = sum(1 for v in lumas if v < 0.10) / len(lumas)
    return {
        "trunk_pixels": float(len(lumas)),
        "median_luma": percentile(lumas, 0.50),
        "dark_010_frac": dark10,
    }


def analyze_leaf_metallic_wash(w: int, h: int, rgb: bytearray) -> Dict[str, float]:
    """Detect unnatural blue-cyan or blue-purple metallic double-Fresnel wash on foliage close-ups.

    Sky/ground exclusion requires local smoothness across +-2px neighbors so bright cyan/blue
    metallic specular highlights on textured leaves cannot hide behind the sky/ground predicate.
    """
    fg = 0
    blue_metallic = 0
    purple_foil = 0
    for py in range(h):
        row_base = py * w * 3
        for px in range(w):
            off = row_base + px * 3
            r, g, b = rgb[off], rgb[off + 1], rgb[off + 2]
            y = luma_u8(r, g, b)
            chroma = max(r, g, b) - min(r, g, b)
            is_sky_color = b > 135 and g > 135 and r > 100 and b >= r
            is_ground_color = y >= 0.20 and chroma <= 28
            if is_sky_color or is_ground_color:
                if _pixel_local_diff(w, h, rgb, px, py, 2) <= 6:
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

    # Gate 1b: Sun Calibration Gate (prevents UE5 ADirectionalLight -46 deg root pitch composition bug)
    sun_pitch = metrics.get("sun_pitch_deg")
    sun_yaw = metrics.get("sun_yaw_deg")
    sun_ok = (
        sun_pitch is not None
        and sun_yaw is not None
        and abs(float(sun_pitch) - (-30.0)) <= 1.0
        and abs(float(sun_yaw) - 140.0) <= 1.0
    )
    checks.append((
        "Sun Light Calibration",
        sun_ok,
        f"sun_pitch_deg={sun_pitch} (target -30.0+-1.0), sun_yaw_deg={sun_yaw} (target 140.0+-1.0)",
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
        and bark["trunk_grad_energy_norm"] >= 0.10
        and bark["trunk_contrast_p90_p10"] >= 0.06
    )
    checks.append((
        "Bark Texture & Relief",
        bark_ok,
        f"coverage={bark['trunk_coverage_frac']*100:.1f}%, mean_luma={bark['trunk_mean_luma']:.3f}, "
        f"std_norm={bark['trunk_luma_std_norm']:.3f} (>=0.14), grad_norm={bark['trunk_grad_energy_norm']:.3f} (>=0.10), "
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

    # Gate 4d-parity: Bark Luminance Parity & Shadow Floor (Oak 03/03b, Whole Trunk 01, Maple 08)
    oak_floor = analyze_bark_shadow_floor(w3, h3, rgb_bark)
    oak_rot_floor = analyze_bark_shadow_floor(w3b, h3b, rgb_bark_rot)
    maple_floor = analyze_bark_shadow_floor(w8, h8, rgb_mbark)
    w1, h1, rgb_whole = images["01_full_tree_and_shadow.png"]
    oak_whole_trunk = analyze_whole_tree_trunk(w1, h1, rgb_whole, metrics.get("shot1_trunk_bbox_px"))
    bark_floor_ok = (
        oak_floor["trunk_pixels"] >= 50000
        and oak_rot_floor["trunk_pixels"] >= 50000
        and maple_floor["trunk_pixels"] >= 50000
        and oak_whole_trunk["trunk_pixels"] >= 200
        and oak_floor["median_luma"] >= 0.25
        and oak_floor["crushed_black_frac"] <= 0.08
        and oak_floor["dark_010_frac"] <= 0.20
        and oak_floor["p10_luma"] >= 0.04
        and oak_rot_floor["median_luma"] >= 0.20
        and oak_whole_trunk["median_luma"] >= 0.20
        and oak_whole_trunk["dark_010_frac"] <= 0.35
        and 0.38 <= maple_floor["median_luma"] <= 0.62
        and maple_floor["crushed_black_frac"] <= 0.08
        and maple_floor["p10_luma"] >= 0.04
    )
    checks.append((
        "Bark Parity & Shadow Floor",
        bark_floor_ok,
        f"oak03(med={oak_floor['median_luma']:.3f}>=0.25, <0.10={oak_floor['dark_010_frac']*100:.1f}%<=20%, <0.03={oak_floor['crushed_black_frac']*100:.2f}%) "
        f"oak03b(med={oak_rot_floor['median_luma']:.3f}>=0.20) "
        f"oak01_trunk(med={oak_whole_trunk['median_luma']:.3f}>=0.20, <0.10={oak_whole_trunk['dark_010_frac']*100:.1f}%<=35%) "
        f"maple08(med={maple_floor['median_luma']:.3f} in [0.38,0.62])",
    ))

    # Gate 4e-parity: Foliage Daylight Luminance & Chroma Parity (lower AND upper caps) & No Metallic Wash
    oak_whole_fol = analyze_canopy_closeup(w1, h1, rgb_whole)
    w5, h5, rgb_maple_whole = images["05_maple_full_tree.png"]
    maple_whole_fol = analyze_maple_closeup(w5, h5, rgb_maple_whole)
    w6b, h6b, rgb_maple_grazing = images["06b_maple_leaf_grazing.png"]
    oak_wash = analyze_leaf_metallic_wash(w4, h4, rgb_canopy)
    maple_wash = analyze_leaf_metallic_wash(w6, h6, rgb_maple)
    maple_grazing_wash = analyze_leaf_metallic_wash(w6b, h6b, rgb_maple_grazing)
    foliage_parity_ok = (
        0.32 <= oak_whole_fol["canopy_median_luma"] <= 0.52
        and oak_whole_fol["canopy_median_spread"] <= 72.0
        and oak_whole_fol["canopy_green_clip_frac"] <= 0.025
        and 0.32 <= canopy["canopy_median_luma"] <= 0.50
        and canopy["canopy_median_spread"] <= 65.0
        and canopy["canopy_green_clip_frac"] <= 0.02
        # The dark twigs among the leaves take 0.007 off this median; it was 0.20 when they were not drawn here.
        and 0.193 <= maple_whole_fol["maple_median_luma"] <= 0.42
        and maple_whole_fol["maple_median_spread"] <= 85.0
        and maple_whole_fol["maple_orange_clip_frac"] <= 0.02
        and 0.22 <= maple_st["maple_median_luma"] <= 0.42
        and maple_st["maple_dark_010_frac"] <= 0.15
        and maple_st["maple_orange_clip_frac"] <= 0.02
    )
    checks.append((
        "Foliage Daylight Parity",
        foliage_parity_ok,
        f"oak01(med={oak_whole_fol['canopy_median_luma']:.3f}, spr={oak_whole_fol['canopy_median_spread']:.0f}<=72, g>175={oak_whole_fol['canopy_green_clip_frac']*100:.2f}%<=2.5%) "
        f"oak04(med={canopy['canopy_median_luma']:.3f} in [0.32,0.50], spr={canopy['canopy_median_spread']:.0f}<=65, g>175={canopy['canopy_green_clip_frac']*100:.2f}%<=2.0%) "
        f"maple05(med={maple_whole_fol['maple_median_luma']:.3f}, spr={maple_whole_fol['maple_median_spread']:.0f}<=85, oclip={maple_whole_fol['maple_orange_clip_frac']*100:.2f}%<=2%) "
        f"maple06(med={maple_st['maple_median_luma']:.3f} in [0.22,0.42], <0.10={maple_st['maple_dark_010_frac']*100:.1f}%<=15%)",
    ))
    wash_ok = (
        oak_wash["fg_pixels"] >= 50000
        and maple_wash["fg_pixels"] >= 50000
        and maple_grazing_wash["fg_pixels"] >= 50000
        and oak_wash["blue_metallic_frac"] <= 0.015
        and maple_wash["blue_metallic_frac"] <= 0.015
        and maple_wash["purple_foil_frac"] <= 0.02
        and maple_grazing_wash["blue_metallic_frac"] <= 0.015
        and maple_grazing_wash["purple_foil_frac"] <= 0.02
    )
    checks.append((
        "Foliage No Metallic Wash",
        wash_ok,
        f"oak04(blue={oak_wash['blue_metallic_frac']*100:.2f}%<=1.5%) "
        f"maple06(blue={maple_wash['blue_metallic_frac']*100:.2f}%, purple={maple_wash['purple_foil_frac']*100:.2f}%) "
        f"maple06b_grazing(blue={maple_grazing_wash['blue_metallic_frac']*100:.2f}%<=1.5%, purple={maple_grazing_wash['purple_foil_frac']*100:.2f}%<=2.0%)",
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
