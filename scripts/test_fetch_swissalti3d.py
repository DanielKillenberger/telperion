#!/usr/bin/env python3
"""Unit tests for scripts/fetch-swissalti3d.py (GeoTIFF parsing, 16-bit PNG
encoding, UE5 Z-scale math, and Swiss Alpine ecological tree classification).
"""

from __future__ import annotations

import importlib.util
import json
import struct
import sys
import tempfile
import unittest
import zlib
from pathlib import Path

SCRIPT_PATH = Path(__file__).resolve().parent / "fetch-swissalti3d.py"
SPEC = importlib.util.spec_from_file_location("fetch_swissalti3d", SCRIPT_PATH)
assert SPEC and SPEC.loader
MOD = importlib.util.module_from_spec(SPEC)
sys.modules[SPEC.name] = MOD
SPEC.loader.exec_module(MOD)


def make_synthetic_geotiff(
    width: int, height: int, elevations: list[float], compressed: bool = False, cell_size_m: float = 2.0
) -> bytes:
    """Builds a minimal classic little-endian float32 striped GeoTIFF."""
    raw = struct.pack(f"<{len(elevations)}f", *elevations)
    payload = zlib.compress(raw) if compressed else raw

    # Header (8 bytes) + IFD (2 + 9*12 + 4 = 114 bytes) + ModelPixelScale (24 bytes) + strip payload.
    ifd_offset = 8
    num_entries = 9
    scale_offset = ifd_offset + 2 + num_entries * 12 + 4
    strip_offset = scale_offset + 24

    entries = [
        (256, 4, 1, width),                          # ImageWidth
        (257, 4, 1, height),                         # ImageLength
        (258, 3, 1, 32),                             # BitsPerSample = 32
        (259, 3, 1, 8 if compressed else 1),         # Compression (Deflate / None)
        (273, 4, 1, strip_offset),                   # StripOffsets
        (278, 4, 1, height),                         # RowsPerStrip
        (279, 4, 1, len(payload)),                   # StripByteCounts
        (339, 3, 1, 3),                              # SampleFormat = IEEE float
        (33550, 12, 3, scale_offset),                # ModelPixelScaleTag (2 m)
    ]

    buf = bytearray()
    buf.extend(b"II")
    buf.extend(struct.pack("<HI", 42, ifd_offset))
    buf.extend(struct.pack("<H", num_entries))
    for tag, ftype, count, val in entries:
        buf.extend(struct.pack("<HHII", tag, ftype, count, val))
    buf.extend(struct.pack("<I", 0))  # next IFD = 0
    buf.extend(struct.pack("<3d", cell_size_m, cell_size_m, 0.0))
    buf.extend(payload)
    return bytes(buf)


class TestFetchSwissAlti3D(unittest.TestCase):
    def test_presets_present_and_valid_wgs84_swiss_bboxes(self) -> None:
        for key in ("lauterbrunnen", "val-fex", "val-verzasca"):
            self.assertIn(key, MOD.VALLEY_PRESETS)
            bbox = MOD.VALLEY_PRESETS[key]["bbox"]
            self.assertEqual(len(bbox), 4)
            w, s, e, n = bbox
            self.assertTrue(5.9 <= w < e <= 10.6)
            self.assertTrue(45.8 <= s < n <= 47.9)

    def test_tiff_lzw_decompressor(self) -> None:
        # Encode ASCII "ABABABA" with TIFF MSB-first 9-bit LZW: Clear(256), 'A'(65), 'B'(66), 258("AB"), 258("AB"), 'A'(65), EOI(257).
        codes = [256, 65, 66, 258, 258, 65, 257]
        bits = 0
        nbits = 0
        out = bytearray()
        for c in codes:
            bits = (bits << 9) | c
            nbits += 9
            while nbits >= 8:
                nbits -= 8
                out.append((bits >> nbits) & 0xFF)
                bits &= (1 << nbits) - 1
        if nbits > 0:
            out.append((bits << (8 - nbits)) & 0xFF)
        self.assertEqual(MOD._decompress_tiff_lzw(bytes(out)), b"ABABABA")

    def test_geotiff_roundtrip_uncompressed_and_deflate(self) -> None:
        w, h = 16, 16
        elev = [750.0 + x * 45.0 + y * 55.0 for y in range(h) for x in range(w)]
        for comp in (False, True):
            tif = make_synthetic_geotiff(w, h, elev, compressed=comp)
            grid = MOD.read_geotiff_float32(tif)
            self.assertEqual((grid.width, grid.height), (w, h))
            self.assertAlmostEqual(grid.cell_size_m, 2.0)
            self.assertAlmostEqual(grid.min_m, min(elev), places=3)
            self.assertAlmostEqual(grid.max_m, max(elev), places=3)

    def test_png_16bit_encoding_and_ue5_z_scale(self) -> None:
        # Synthetic valley spanning 800 m to 2,300 m (1,500 m relief).
        w, h = 32, 32
        elev = [800.0 + (x / (w - 1)) * 1500.0 for y in range(h) for x in range(w)]
        grid = MOD.ElevationGrid(w, h, 2.0, elev, 800.0, 2300.0)
        samples, scale = MOD.grid_to_ue5_heightmap_u16(grid)
        self.assertEqual(min(samples), 0)
        self.assertEqual(max(samples), 65535)
        self.assertAlmostEqual(scale["z"], (1500.0 * 100.0) / 512.0, places=3)

        png = MOD.encode_png_16bit_grayscale(w, h, samples)
        self.assertTrue(png.startswith(b"\x89PNG\r\n\x1a\n"))
        # Verify IHDR width, height, 16-bit grayscale (bit_depth=16, color_type=0).
        ihdr_w, ihdr_h, depth, ctype = struct.unpack_from(">IIBB", png, 16)
        self.assertEqual((ihdr_w, ihdr_h, depth, ctype), (w, h, 16, 0))

    def test_ecological_elevation_and_slope_classification(self) -> None:
        # Sheer cliff (>42 deg) and above alpine treeline (>2150 m) yield no trees.
        self.assertIsNone(MOD.classify_alpine_species(1200.0, 48.0, 0.2))
        self.assertIsNone(MOD.classify_alpine_species(2300.0, 10.0, 0.2))
        # Valley floor (<900 m) yields broadleaf oak/beech/birch.
        low = MOD.classify_alpine_species(780.0, 8.0, 0.2)
        self.assertIsNotNone(low)
        self.assertEqual(low[0], "oregon-white-oak")
        # Subalpine belt (1500-2150 m) yields Norway spruce.
        high = MOD.classify_alpine_species(1750.0, 15.0, 0.2)
        self.assertIsNotNone(high)
        self.assertEqual(high[0], "norway-spruce")

    def test_full_export_pipeline_from_synthetic_valley(self) -> None:
        w, h = 64, 64
        # Realistic 1,260 m wide valley (20 m cells): floor at 750 m rising gently through
        # forested slopes (10-30 deg) up to an alpine ridge above 2,350 m.
        elev = [
            750.0 + ((x / (w - 1)) ** 1.4) * 1650.0 + 30.0 * (y / (h - 1))
            for y in range(h)
            for x in range(w)
        ]
        tif = make_synthetic_geotiff(w, h, elev, compressed=True, cell_size_m=20.0)
        grid = MOD.read_geotiff_float32(tif)
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp)
            manifest = MOD.export_ue5_valley(
                grid, out_dir, target_size=65, preset_name="lauterbrunnen", spacing_m=40.0
            )
            self.assertIn("© swisstopo", manifest["attribution"])
            self.assertTrue((out_dir / "heightmap_16bit.png").exists())
            self.assertTrue((out_dir / "placements.json").exists())
            parsed = json.loads((out_dir / "placements.json").read_text(encoding="utf-8"))
            self.assertGreater(parsed["tree_count"], 10)
            mid_m = 0.5 * (parsed["ue5_landscape"]["elevation_min_m"] + parsed["ue5_landscape"]["elevation_max_m"])
            self.assertAlmostEqual(parsed["ue5_landscape"]["origin_z_cm"], round(mid_m * 100.0, 2), places=1)
            # Confirm no tree was placed above treeline (2,150 m) or on >42 deg cliffs, and local Z matches.
            for t in parsed["trees"]:
                self.assertLessEqual(t["elevation_m"], 2150.0)
                self.assertLessEqual(t["slope_deg"], 42.0)
                self.assertAlmostEqual(t["ue5_local_z_cm"], (t["elevation_m"] - mid_m) * 100.0, delta=1.5)

    def test_mosaic_and_uniform_spatial_sampling_under_max_trees(self) -> None:
        # Two horizontally adjacent 16x16 tiles (origin_x = 0 m and 32 m).
        t1 = MOD.ElevationGrid(16, 16, 2.0, [850.0] * 256, 850.0, 850.0, origin_x_m=2634000.0, origin_y_m=1159000.0)
        t2 = MOD.ElevationGrid(16, 16, 2.0, [950.0] * 256, 950.0, 950.0, origin_x_m=2634032.0, origin_y_m=1159000.0)
        mosaic = MOD.mosaic_grids([t1, t2])
        self.assertEqual((mosaic.width, mosaic.height), (32, 16))
        self.assertAlmostEqual(mosaic.elevations[0], 850.0)
        self.assertAlmostEqual(mosaic.elevations[16], 950.0)

        # Uniform spatial subsampling must cover all four quadrants even when capped by max_trees.
        flat = MOD.ElevationGrid(100, 100, 10.0, [900.0] * 10000, 900.0, 900.0)
        trees = MOD.generate_ecological_placements(flat, spacing_m=20.0, max_trees=120)
        self.assertEqual(len(trees), 120)
        quads = {(t["x_m"] >= 500.0, t["y_m"] >= 500.0) for t in trees}
        self.assertEqual(len(quads), 4, "capped placements must span all four quadrants uniformly")

    def test_rectangular_mosaic_preserves_aspect_ratio_and_excludes_missing_tiles(self) -> None:
        # 1. Two vertically stacked 100x100 tiles at 2 m -> 198 m east-west x 398 m north-south.
        n_tile = MOD.ElevationGrid(100, 100, 2.0, [1000.0] * 10000, 1000.0, 1000.0, 2634000.0, 1159200.0)
        s_tile = MOD.ElevationGrid(100, 100, 2.0, [1000.0] * 10000, 1000.0, 1000.0, 2634000.0, 1159000.0)
        rect = MOD.mosaic_grids([n_tile, s_tile])
        self.assertEqual((rect.width, rect.height), (100, 200))
        resampled = MOD.resample_bilinear(rect, 101)
        _, scale_cm = MOD.grid_to_ue5_heightmap_u16(resampled)
        self.assertAlmostEqual(scale_cm["x"], 198.0, delta=0.5)
        self.assertAlmostEqual(scale_cm["y"], 398.0, delta=0.5)

        # 2. L-shaped 3-tile mosaic (NW, NE, SW present; SE quadrant missing) must place ZERO trees in SE!
        nw = MOD.ElevationGrid(50, 50, 4.0, [900.0] * 2500, 900.0, 900.0, 2634000.0, 1159400.0)
        ne = MOD.ElevationGrid(50, 50, 4.0, [900.0] * 2500, 900.0, 900.0, 2634200.0, 1159400.0)
        sw = MOD.ElevationGrid(50, 50, 4.0, [900.0] * 2500, 900.0, 900.0, 2634000.0, 1159200.0)
        l_mosaic = MOD.mosaic_grids([nw, ne, sw])
        l_res = MOD.resample_bilinear(l_mosaic, 101)
        l_trees = MOD.generate_ecological_placements(l_res, spacing_m=12.0, max_trees=500)
        self.assertGreater(len(l_trees), 50)
        se_trees = [t for t in l_trees if t["x_m"] > 200.0 and t["y_m"] > 200.0]
        self.assertEqual(len(se_trees), 0, "missing SE tile must receive zero fabricated tree placements")


if __name__ == "__main__":
    unittest.main()
