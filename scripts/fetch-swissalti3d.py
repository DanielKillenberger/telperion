#!/usr/bin/env python3
"""Fetch Swiss Alpine 2 m LiDAR elevation tiles from swisstopo's official Open
Government Data STAC API (`swissALTI3D`) and convert them into:
  1. An Unreal Engine 5 Landscape 16-bit grayscale PNG heightmap
  2. An ecological slope/altitude tree-placement JSON for Telperion (`© swisstopo`)

Pure Python 3 standard library (no Pillow, GDAL, or rasterio required).
"""

from __future__ import annotations

import argparse
import hashlib
import json
import math
import os
import struct
import sys
import urllib.parse
import urllib.request
import zlib
from dataclasses import dataclass
from pathlib import Path
from typing import Dict, List, Optional, Sequence, Tuple

STAC_API_BASE = "https://data.geo.admin.ch/api/stac/v1"
SWISSALTI3D_COLLECTION = "ch.swisstopo.swissalti3d"
ATTRIBUTION = "© swisstopo (swissALTI3D 2 m Open Government Data)"

# Recommended UE5 Landscape heightmap dimensions (quads per section * sections + 1).
UE5_VALID_SIZES = (505, 1009, 2017, 4033)

# Curated Swiss Alpine valley bounding boxes (WGS84 lon_min, lat_min, lon_max, lat_max).
VALLEY_PRESETS: Dict[str, Dict[str, object]] = {
    "lauterbrunnen": {
        "name": "Lauterbrunnen Valley (Bernese Oberland)",
        "bbox": [7.895, 46.575, 7.925, 46.605],
        "description": "Glacial U-shaped valley floor (~800 m) rising into steep limestone walls (>1,800 m).",
    },
    "val-fex": {
        "name": "Val Fex (Upper Engadin)",
        "bbox": [9.755, 46.395, 9.795, 46.425],
        "description": "High-altitude subalpine valley (~1,800–2,400 m) with conifer treeline transition.",
    },
    "val-verzasca": {
        "name": "Val Verzasca (Ticino)",
        "bbox": [8.820, 46.245, 8.855, 46.275],
        "description": "Steep southern Alpine gorge (~500–1,900 m) transitioning from oak/beech to spruce.",
    },
}


@dataclass
class ElevationGrid:
    """Regular 2D elevation raster in metres (row-major, row 0 = north/top).

    Uncovered cells in sparse multi-tile mosaics are stored as `math.nan`.
    """

    width: int
    height: int
    cell_size_m: float
    elevations: List[float]
    min_m: float
    max_m: float
    origin_x_m: float = 0.0
    origin_y_m: float = 0.0  # North edge (top row) in projected metres (e.g. Swiss LV95)
    cell_size_y_m: Optional[float] = None

    def effective_cell_y_m(self) -> float:
        return self.cell_size_m if self.cell_size_y_m is None else self.cell_size_y_m


def query_stac_geotiff_urls(
    bbox: Sequence[float],
    limit: int = 12,
    timeout_s: float = 20.0,
) -> List[str]:
    """Query swisstopo STAC API for 2 m swissALTI3D GeoTIFF asset URLs intersecting bbox."""
    if len(bbox) != 4:
        raise ValueError(f"bbox must have 4 values [west, south, east, north], got {bbox}")
    bbox_param = ",".join(f"{v:.6f}" for v in bbox)
    query = urllib.parse.urlencode({"bbox": bbox_param, "limit": str(limit)})
    url = f"{STAC_API_BASE}/collections/{SWISSALTI3D_COLLECTION}/items?{query}"
    req = urllib.request.Request(url, headers={"User-Agent": "telperion-fetch-swissalti3d/1.0"})
    with urllib.request.urlopen(req, timeout=timeout_s) as resp:
        payload = json.loads(resp.read().decode("utf-8"))

    urls: List[str] = []
    for feat in payload.get("features", []):
        assets = feat.get("assets", {})
        best_url: Optional[str] = None
        for key, asset in assets.items():
            href = asset.get("href", "")
            if not href.lower().endswith(".tif"):
                continue
            # Prefer 2 m resolution COG tiles over 0.5 m tiles for valley-scale landscapes.
            if "_2_" in href or "2m" in key.lower():
                best_url = href
                break
            if best_url is None:
                best_url = href
        if best_url:
            urls.append(best_url)
    return urls


def _decompress_tiff_lzw(data: bytes) -> bytes:
    """TIFF 6.0 MSB-first LZW decompressor (compression tag = 5, early-change by 1)."""
    out = bytearray()
    bit_buf = 0
    bit_count = 0
    pos = 0
    n = len(data)
    code_size = 9

    def next_code() -> int:
        nonlocal bit_buf, bit_count, pos
        while bit_count < code_size:
            if pos >= n:
                return 257
            bit_buf = (bit_buf << 8) | data[pos]
            pos += 1
            bit_count += 8
        bit_count -= code_size
        code = (bit_buf >> bit_count) & ((1 << code_size) - 1)
        bit_buf &= (1 << bit_count) - 1
        return code

    table: List[bytes] = [bytes([i]) for i in range(256)] + [b"", b""]
    old_entry = b""
    while True:
        code = next_code()
        if code == 257:  # EOI
            break
        if code == 256:  # Clear
            table = [bytes([i]) for i in range(256)] + [b"", b""]
            code_size = 9
            code = next_code()
            if code == 257:
                break
            entry = table[code]
            out.extend(entry)
            old_entry = entry
            continue
        if code < len(table):
            entry = table[code]
        elif code == len(table):
            entry = old_entry + old_entry[:1]
        else:
            raise ValueError(f"Corrupt TIFF LZW stream: code {code} >= table size {len(table)}")
        out.extend(entry)
        if len(table) < 4096:
            table.append(old_entry + entry[:1])
            next_len = len(table)
            if next_len == 511:
                code_size = 10
            elif next_len == 1023:
                code_size = 11
            elif next_len == 2047:
                code_size = 12
        old_entry = entry
    return bytes(out)


def read_geotiff_float32(data: bytes) -> ElevationGrid:
    """Minimal pure-stdlib GeoTIFF reader for uncompressed or Deflate float32/int16 rasters.

    Supports classic striped and tiled single-band DEMs (such as swisstopo swissALTI3D 2 m).
    """
    if len(data) < 8:
        raise ValueError("TIFF buffer too small")
    byte_order = data[:2]
    if byte_order == b"II":
        endian = "<"
    elif byte_order == b"MM":
        endian = ">"
    else:
        raise ValueError(f"Unsupported TIFF byte order: {byte_order!r}")

    magic, ifd_offset = struct.unpack_from(f"{endian}HI", data, 2)
    if magic != 42:
        raise ValueError(f"Unsupported TIFF magic {magic} (expected classic TIFF 42)")

    (num_entries,) = struct.unpack_from(f"{endian}H", data, ifd_offset)
    type_sizes = {1: 1, 2: 1, 3: 2, 4: 4, 5: 8, 6: 1, 7: 1, 8: 2, 9: 4, 10: 8, 11: 4, 12: 8}
    type_fmts = {1: "B", 3: "H", 4: "I", 6: "b", 8: "h", 9: "i", 11: "f", 12: "d"}

    tags: Dict[int, List[float]] = {}
    pos = ifd_offset + 2
    for _ in range(num_entries):
        tag, field_type, count, value_raw = struct.unpack_from(f"{endian}HHII", data, pos)
        pos += 12
        elem_size = type_sizes.get(field_type, 1)
        fmt = type_fmts.get(field_type)
        if fmt is None:
            continue
        total_bytes = elem_size * count
        raw_offset = (pos - 4) if total_bytes <= 4 else value_raw
        vals = list(struct.unpack_from(f"{endian}{count}{fmt}", data, raw_offset))
        tags[tag] = vals

    width = int(tags[256][0])
    height = int(tags[257][0])
    bits_per_sample = int(tags.get(258, [32])[0])
    compression = int(tags.get(259, [1])[0])
    sample_format = int(tags.get(339, [3])[0])  # 3 = IEEE float, 2 = signed int, 1 = uint
    predictor = int(tags.get(317, [1])[0])
    pixel_scale = tags.get(33550, [2.0, 2.0, 0.0])
    cell_size_m = float(abs(pixel_scale[0])) if pixel_scale else 2.0
    tiepoint = tags.get(33922)
    origin_x_m = float(tiepoint[3]) if tiepoint and len(tiepoint) >= 6 else 0.0
    origin_y_m = float(tiepoint[4]) if tiepoint and len(tiepoint) >= 6 else float(height) * cell_size_m

    if bits_per_sample == 32 and sample_format == 3:
        sample_fmt = f"{endian}f"
        bps_bytes = 4
    elif bits_per_sample == 16 and sample_format == 2:
        sample_fmt = f"{endian}h"
        bps_bytes = 2
    elif bits_per_sample == 16 and sample_format == 1:
        sample_fmt = f"{endian}H"
        bps_bytes = 2
    else:
        raise ValueError(
            f"Unsupported DEM sample format: bits={bits_per_sample}, format={sample_format}"
        )

    def decode_chunk(raw: bytes, row_w: int, row_h: int) -> List[float]:
        if compression == 1:
            buf = raw
        elif compression == 5:
            buf = _decompress_tiff_lzw(raw)
        elif compression in (8, 32946):
            buf = zlib.decompress(raw)
        else:
            raise ValueError(f"Unsupported TIFF compression {compression} (expected 1, LZW 5, or Deflate 8)")

        if predictor == 3 and bps_bytes == 4:
            # Floating-point horizontal differencing predictor (TIFF Tech Note 3).
            out_bytes = bytearray(len(buf))
            row_bytes = row_w * 4
            for r in range(row_h):
                base = r * row_bytes
                row_slice = bytearray(buf[base : base + row_bytes])
                for i in range(1, row_bytes):
                    row_slice[i] = (row_slice[i] + row_slice[i - 1]) & 0xFF
                # Re-interleave big-endian byte planes into target endianness.
                for x in range(row_w):
                    b0 = row_slice[x]
                    b1 = row_slice[row_w + x]
                    b2 = row_slice[2 * row_w + x]
                    b3 = row_slice[3 * row_w + x]
                    dst = base + x * 4
                    if endian == "<":
                        out_bytes[dst : dst + 4] = bytes((b3, b2, b1, b0))
                    else:
                        out_bytes[dst : dst + 4] = bytes((b0, b1, b2, b3))
            buf = bytes(out_bytes)
        elif predictor == 2 and bps_bytes == 2:
            vals = list(struct.unpack_from(f"{endian}{row_w * row_h}{'h' if sample_format == 2 else 'H'}", buf))
            for r in range(row_h):
                base = r * row_w
                for x in range(1, row_w):
                    vals[base + x] = (vals[base + x] + vals[base + x - 1]) & 0xFFFF
            return [float(v) for v in vals]

        count = row_w * row_h
        return [float(v) for v in struct.unpack_from(f"{endian}{count}{sample_fmt[1]}", buf, 0)]

    elevations = [0.0] * (width * height)
    if 322 in tags and 323 in tags:
        # Tiled GeoTIFF (standard for Cloud-Optimized GeoTIFFs on swisstopo).
        tile_w = int(tags[322][0])
        tile_h = int(tags[323][0])
        offsets = [int(v) for v in tags[324]]
        counts = [int(v) for v in tags[325]]
        tiles_across = math.ceil(width / tile_w)
        for idx, (off, cnt) in enumerate(zip(offsets, counts)):
            tx = (idx % tiles_across) * tile_w
            ty = (idx // tiles_across) * tile_h
            tile_vals = decode_chunk(data[off : off + cnt], tile_w, tile_h)
            for ry in range(tile_h):
                gy = ty + ry
                if gy >= height:
                    break
                copy_w = min(tile_w, width - tx)
                dst_off = gy * width + tx
                src_off = ry * tile_w
                elevations[dst_off : dst_off + copy_w] = tile_vals[src_off : src_off + copy_w]
    else:
        # Striped GeoTIFF.
        rows_per_strip = int(tags.get(278, [height])[0])
        offsets = [int(v) for v in tags[273]]
        counts = [int(v) for v in tags[279]]
        row_cursor = 0
        for off, cnt in zip(offsets, counts):
            strip_rows = min(rows_per_strip, height - row_cursor)
            strip_vals = decode_chunk(data[off : off + cnt], width, strip_rows)
            dst_off = row_cursor * width
            elevations[dst_off : dst_off + width * strip_rows] = strip_vals
            row_cursor += strip_rows

    finite = [v for v in elevations if math.isfinite(v) and v > -1000.0]
    if not finite:
        raise ValueError("GeoTIFF contains no finite elevation values")
    min_m = min(finite)
    max_m = max(finite)
    cleaned = [v if (math.isfinite(v) and v > -1000.0) else min_m for v in elevations]
    return ElevationGrid(width, height, cell_size_m, cleaned, min_m, max_m, origin_x_m, origin_y_m)


def mosaic_grids(grids: Sequence[ElevationGrid]) -> ElevationGrid:
    """Mosaics multiple GeoTIFF tiles sharing a cell size by their projected LV95 origins."""
    if not grids:
        raise ValueError("mosaic_grids requires at least one tile")
    if len(grids) == 1:
        return grids[0]

    cell_x = grids[0].cell_size_m
    cell_y = grids[0].effective_cell_y_m()
    west = min(g.origin_x_m for g in grids)
    north = max(g.origin_y_m for g in grids)
    east = max(g.origin_x_m + g.width * g.cell_size_m for g in grids)
    south = min(g.origin_y_m - g.height * g.effective_cell_y_m() for g in grids)

    out_w = max(2, int(round((east - west) / cell_x)))
    out_h = max(2, int(round((north - south) / cell_y)))
    # Leave uncovered tiles as NaN so missing coverage is never fabricated as flat terrain.
    elev = [math.nan] * (out_w * out_h)

    for g in grids:
        ox = int(round((g.origin_x_m - west) / cell_x))
        oy = int(round((north - g.origin_y_m) / cell_y))
        for ry in range(g.height):
            gy = oy + ry
            if gy < 0 or gy >= out_h:
                continue
            src = ry * g.width
            dst = gy * out_w + ox
            copy_start = max(0, -ox)
            copy_end = min(g.width, out_w - ox)
            if copy_end > copy_start:
                elev[dst + copy_start : dst + copy_end] = g.elevations[src + copy_start : src + copy_end]

    finite = [v for v in elev if math.isfinite(v)]
    if not finite:
        raise ValueError("mosaic contains no finite elevation values")
    return ElevationGrid(out_w, out_h, cell_x, elev, min(finite), max(finite), west, north, cell_y)


def resample_bilinear(grid: ElevationGrid, target_size: int) -> ElevationGrid:
    """Resamples an ElevationGrid to a square UE5 Landscape grid (`target_size x target_size`)
    while preserving independent X/Y world spacing and NaN missing-coverage masks."""
    if target_size < 2:
        raise ValueError("target_size must be >= 2")
    out = [math.nan] * (target_size * target_size)
    scale_x = (grid.width - 1) / (target_size - 1)
    scale_y = (grid.height - 1) / (target_size - 1)
    for y in range(target_size):
        sy = y * scale_y
        y0 = min(int(math.floor(sy)), grid.height - 1)
        y1 = min(y0 + 1, grid.height - 1)
        fy = sy - y0
        row0 = y0 * grid.width
        row1 = y1 * grid.width
        dst = y * target_size
        for x in range(target_size):
            sx = x * scale_x
            x0 = min(int(math.floor(sx)), grid.width - 1)
            x1 = min(x0 + 1, grid.width - 1)
            fx = sx - x0
            v00 = grid.elevations[row0 + x0]
            v10 = grid.elevations[row0 + x1]
            v01 = grid.elevations[row1 + x0]
            v11 = grid.elevations[row1 + x1]
            if not (math.isfinite(v00) and math.isfinite(v10) and math.isfinite(v01) and math.isfinite(v11)):
                continue
            top = v00 + (v10 - v00) * fx
            bot = v01 + (v11 - v01) * fx
            out[dst + x] = top + (bot - top) * fy

    finite = [v for v in out if math.isfinite(v)]
    min_m = min(finite) if finite else grid.min_m
    max_m = max(finite) if finite else grid.max_m
    new_cell_x_m = ((grid.width - 1) * grid.cell_size_m) / (target_size - 1)
    new_cell_y_m = ((grid.height - 1) * grid.effective_cell_y_m()) / (target_size - 1)
    return ElevationGrid(
        target_size,
        target_size,
        new_cell_x_m,
        out,
        min_m,
        max_m,
        grid.origin_x_m,
        grid.origin_y_m,
        new_cell_y_m,
    )


def encode_png_16bit_grayscale(width: int, height: int, samples_u16: Sequence[int]) -> bytes:
    """Encodes a big-endian 16-bit grayscale PNG using pure Python stdlib zlib + struct."""
    if len(samples_u16) != width * height:
        raise ValueError(f"Expected {width * height} samples, got {len(samples_u16)}")

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    # Bit depth 16, color type 0 (grayscale), compression 0, filter 0, interlace 0.
    ihdr = struct.pack(">IIBBBBB", width, height, 16, 0, 0, 0, 0)
    raw = bytearray()
    row_fmt = f">{width}H"
    for y in range(height):
        raw.append(0)  # Filter type None
        row = samples_u16[y * width : (y + 1) * width]
        raw.extend(struct.pack(row_fmt, *row))

    compressed = zlib.compress(bytes(raw), level=6)
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", compressed) + chunk(b"IEND", b"")


def grid_to_ue5_heightmap_u16(grid: ElevationGrid) -> Tuple[List[int], Dict[str, float]]:
    """Quantizes elevations to UE5 16-bit heightmap values and computes exact Landscape scale_cm.

    UE5 maps uint16 [0..65535] across [-256..+256] local units (512 total units), so:
      Z_scale_cm = (max_m - min_m) * 100.0 / 512.0
    """
    span = max(grid.max_m - grid.min_m, 1e-3)
    inv_span = 65535.0 / span
    samples = [
        0 if not math.isfinite(z) else max(0, min(65535, int(round((z - grid.min_m) * inv_span))))
        for z in grid.elevations
    ]
    scale_cm = {
        "x": round(grid.cell_size_m * 100.0, 3),
        "y": round(grid.effective_cell_y_m() * 100.0, 3),
        "z": round((span * 100.0) / 512.0, 4),
    }
    return samples, scale_cm


def classify_alpine_species(elevation_m: float, slope_deg: float, hash_unit: float) -> Optional[Tuple[str, int]]:
    """Swiss Alpine ecological species & age classifier by altitude (m a.s.l.) and slope (deg).

    Returns `(preset_id, age_years)` or `None` above treeline or on sheer rock cliffs.
    """
    if slope_deg > 42.0 or elevation_m > 2150.0:
        return None
    if elevation_m < 900.0:
        # Colline / lower montane valley floor: oak, beech, pioneer birch.
        if hash_unit < 0.45:
            return ("oregon-white-oak", 35 + int(hash_unit * 80))
        if hash_unit < 0.80:
            return ("european-beech", 30 + int((hash_unit - 0.45) * 90))
        return ("silver-birch", 18 + int((hash_unit - 0.80) * 60))
    if elevation_m < 1500.0:
        # Montane mixed belt: beech + spruce + birch clearings.
        if slope_deg > 28.0 or hash_unit < 0.55:
            return ("norway-spruce", 30 + int(hash_unit * 70))
        if hash_unit < 0.85:
            return ("european-beech", 25 + int((hash_unit - 0.55) * 80))
        return ("silver-birch", 16 + int((hash_unit - 0.85) * 50))
    # Subalpine conifer belt (1,500–2,150 m): wind-sculpted Norway spruce tapering near treeline.
    treeline_factor = max(0.0, 1.0 - (elevation_m - 1500.0) / 650.0)
    if hash_unit > 0.25 + 0.75 * treeline_factor:
        return None
    age = max(10, int(18 + treeline_factor * 55 * (0.6 + 0.4 * hash_unit)))
    return ("norway-spruce", age)


def generate_ecological_placements(
    grid: ElevationGrid,
    spacing_m: float = 18.0,
    max_trees: int = 1200,
) -> List[Dict[str, object]]:
    """Generates deterministic ecological tree placements distributed uniformly across the full grid."""
    if spacing_m <= 0.0:
        raise ValueError("spacing_m must be positive")
    cell_x = max(grid.cell_size_m, 0.1)
    cell_y = max(grid.effective_cell_y_m(), 0.1)
    step_x = max(1, int(round(spacing_m / cell_x)))
    step_y = max(1, int(round(spacing_m / cell_y)))
    mid_elev_m = 0.5 * (grid.min_m + grid.max_m)
    candidates: List[Tuple[int, Dict[str, object]]] = []

    for gy in range(step_y, grid.height - step_y, step_y):
        for gx in range(step_x, grid.width - step_x, step_x):
            h_digest = hashlib.blake2b(f"{gx}:{gy}".encode("ascii"), digest_size=8).digest()
            h1, h2 = struct.unpack("<II", h_digest)
            u1 = (h1 & 0xFFFFFF) / float(0x1000000)
            u2 = (h2 & 0xFFFFFF) / float(0x1000000)

            jx = max(1, min(grid.width - 2, gx + int(round((u1 - 0.5) * step_x * 0.7))))
            jy = max(1, min(grid.height - 2, gy + int(round((u2 - 0.5) * step_y * 0.7))))

            idx = jy * grid.width + jx
            z = grid.elevations[idx]
            z_l = grid.elevations[idx - 1]
            z_r = grid.elevations[idx + 1]
            z_u = grid.elevations[idx - grid.width]
            z_d = grid.elevations[idx + grid.width]
            if not (
                math.isfinite(z)
                and math.isfinite(z_l)
                and math.isfinite(z_r)
                and math.isfinite(z_u)
                and math.isfinite(z_d)
            ):
                continue
            dz_dx = (z_r - z_l) / (2.0 * grid.cell_size_m)
            dz_dy = (z_d - z_u) / (2.0 * grid.effective_cell_y_m())
            slope_deg = math.degrees(math.atan(math.hypot(dz_dx, dz_dy)))

            classified = classify_alpine_species(z, slope_deg, u1)
            if classified is None:
                continue
            preset, age = classified
            candidates.append(
                (
                    h2,
                    {
                        "x_m": round(jx * grid.cell_size_m, 2),
                        "y_m": round(jy * grid.effective_cell_y_m(), 2),
                        "elevation_m": round(z, 2),
                        "ue5_local_z_cm": round((z - mid_elev_m) * 100.0, 2),
                        "slope_deg": round(slope_deg, 1),
                        "preset": preset,
                        "age": age,
                        "seed": int(h1 % 100000) + 1,
                    },
                )
            )

    # Subsample uniformly across the full eligible landscape rather than truncating by row scan.
    if len(candidates) > max_trees:
        candidates.sort(key=lambda item: item[0])
        candidates = candidates[:max_trees]
    return [item[1] for item in candidates]


def export_ue5_valley(
    grid: ElevationGrid,
    out_dir: Path,
    target_size: int = 1009,
    preset_name: str = "custom",
    spacing_m: float = 18.0,
    max_trees: int = 1200,
) -> Dict[str, object]:
    """Resamples grid, writes 16-bit PNG heightmap and ecological placements JSON."""
    out_dir.mkdir(parents=True, exist_ok=True)
    resampled = resample_bilinear(grid, target_size)
    samples_u16, scale_cm = grid_to_ue5_heightmap_u16(resampled)

    png_path = out_dir / "heightmap_16bit.png"
    png_path.write_bytes(encode_png_16bit_grayscale(resampled.width, resampled.height, samples_u16))

    placements = generate_ecological_placements(resampled, spacing_m=spacing_m, max_trees=max_trees)
    mid_elev_m = 0.5 * (resampled.min_m + resampled.max_m)
    manifest = {
        "attribution": ATTRIBUTION,
        "preset": preset_name,
        "ue5_landscape": {
            "resolution": resampled.width,
            "scale_cm": scale_cm,
            "origin_z_cm": round(mid_elev_m * 100.0, 2),
            "elevation_min_m": round(resampled.min_m, 2),
            "elevation_max_m": round(resampled.max_m, 2),
            "heightmap_file": png_path.name,
        },
        "tree_count": len(placements),
        "trees": placements,
    }
    json_path = out_dir / "placements.json"
    json_path.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    return manifest


def parse_args(argv: Optional[Sequence[str]] = None) -> argparse.Namespace:
    parser = argparse.ArgumentParser(
        description="Fetch swisstopo swissALTI3D 2 m LiDAR DEMs and export UE5 heightmap + Telperion placements."
    )
    parser.add_argument(
        "--preset",
        choices=sorted(VALLEY_PRESETS.keys()),
        default="lauterbrunnen",
        help="Built-in Swiss Alpine valley preset.",
    )
    parser.add_argument(
        "--bbox",
        type=float,
        nargs=4,
        metavar=("WEST", "SOUTH", "EAST", "NORTH"),
        help="Custom WGS84 bounding box overriding --preset.",
    )
    parser.add_argument(
        "--local-tif",
        type=Path,
        help="Skip network STAC fetch and convert an already-downloaded swissALTI3D GeoTIFF.",
    )
    parser.add_argument(
        "--size",
        type=int,
        default=1009,
        choices=UE5_VALID_SIZES,
        help="Output UE5 Landscape heightmap resolution (default: 1009).",
    )
    parser.add_argument("--spacing", type=float, default=18.0, help="Target tree spacing in metres.")
    parser.add_argument("--max-trees", type=int, default=1200, help="Maximum ecological placements to emit.")
    parser.add_argument("--max-tiles", type=int, default=9, help="Maximum STAC GeoTIFF tiles to mosaic.")
    parser.add_argument("--out", type=Path, default=Path("./swissalti3d_ue5"), help="Output directory.")
    return parser.parse_args(argv)


def main(argv: Optional[Sequence[str]] = None) -> int:
    args = parse_args(argv)
    if args.local_tif:
        grid = read_geotiff_float32(args.local_tif.read_bytes())
        label = args.local_tif.stem
    else:
        bbox = args.bbox if args.bbox else VALLEY_PRESETS[args.preset]["bbox"]
        label = "custom" if args.bbox else args.preset
        print(f"Querying swisstopo STAC API for {label} bbox={bbox} ...")
        urls = query_stac_geotiff_urls(bbox, limit=max(1, args.max_tiles))  # type: ignore[arg-type]
        if not urls:
            print("No swissALTI3D GeoTIFF tiles found for bounding box.", file=sys.stderr)
            return 1
        tiles: List[ElevationGrid] = []
        for idx, tile_url in enumerate(urls[: max(1, args.max_tiles)], start=1):
            print(f"Downloading tile {idx}/{min(len(urls), max(1, args.max_tiles))}: {tile_url} ...")
            req = urllib.request.Request(tile_url, headers={"User-Agent": "telperion-fetch-swissalti3d/1.0"})
            with urllib.request.urlopen(req, timeout=60.0) as resp:
                tiles.append(read_geotiff_float32(resp.read()))
        grid = mosaic_grids(tiles)
    manifest = export_ue5_valley(
        grid,
        out_dir=args.out,
        target_size=args.size,
        preset_name=label,
        spacing_m=args.spacing,
        max_trees=args.max_trees,
    )
    ue = manifest["ue5_landscape"]
    print(
        f"Exported {args.out / 'heightmap_16bit.png'} ({ue['resolution']}x{ue['resolution']}, "
        f"scale_cm={ue['scale_cm']}, trees={manifest['tree_count']}) — {ATTRIBUTION}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
