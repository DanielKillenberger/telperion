"""Check the fixed seed-42, 1280×720 paired gallery in docs/unreal-qa.md."""

from pathlib import Path
from runpy import run_path
from statistics import median
import sys

read_png = run_path(str(Path(__file__).with_name("check-ue-visual-qa.py")))["read_png_rgb"]


def pixels(path):
    width, height, rgb = read_png(str(path))
    if (width, height) != (1280, 720):
        raise ValueError(f"unexpected framing for {path}")
    return rgb


def box(rgb, x, y, width, height):
    for row in range(y, y + height):
        start = (1280 * row + x) * 3
        for i in range(start, start + width * 3, 3):
            yield tuple(rgb[i:i + 3])


def check(root):
    failures = []

    def require(condition, label):
        if not condition:
            failures.append(label)

    for engine in ("webgpu", "browser", "ue"):
        needles = pixels(root / engine / "norway-spruce/back.png")
        crop = list(box(needles, 525, 545, 65, 20))
        r, g, b = map(median, zip(*crop))
        dark = sum(max(p) <= 10 for p in crop) / len(crop)
        print(engine, "spruce", (r, g, b), f"{dark:.1%} dark")
        require(g > max(r, b, 30) and dark < 0.15, f"{engine} spruce crush")
        # In these seed-42 windows a dark branch crosses the sky. Before
        # camera feedback settled, the missing wood left zero dark pixels.
        for path, region in (
            ("oregon-white-oak/cluster.png", (300, 255, 240, 220)),
            ("japanese-maple/cluster.png", (650, 330, 180, 175)),
            ("silver-birch/interior.png", (130, 240, 300, 270)),
        ):
            frame = pixels(root / engine / path)
            wood = sum(max(p) < 60 for p in box(frame, *region))
            print(engine, path, "support pixels", wood)
            require(wood > 300, f"{engine} missing support in {path}")
            if path == "japanese-maple/cluster.png":
                reds = [r for r, g, b in box(frame, 0, 0, 1280, 720) if r > 1.25 * max(g, b)]
                print(engine, "clipped maple reds", reds.count(255), "of", len(reds))
                require(reds.count(255) < 0.01 * len(reds), f"{engine} maple highlights")
        if engine == "browser":
            continue  # Single-element fixtures use the native Studio renderer.
        oak = root / engine / "oregon-white-oak"
        require(max(pixels(oak / "dark.png")) == 0, f"{engine} dark control")
        def luma(frame, x, width):
            return median(0.2126*r + 0.7152*g + 0.0722*b
                          for r, g, b in box(frame, x, 305, width, 56))

        backlit = pixels(oak / "backlit.png")
        lamina = luma(backlit, 675, 34)
        rib = luma(backlit, 637, 6)
        opaque = luma(pixels(oak / "backlit-opaque.png"), 675, 34)
        sky = luma(pixels(oak / "sky-only.png"), 675, 34)
        print(engine, "oak tissue, rib, opaque, sky", lamina, rib, opaque, sky)
        require(lamina > rib + 35, f"{engine} backlit vein contrast")
        require(lamina > max(opaque, sky) + 50, f"{engine} weak transmission")
        green = {}
        for side in ("upper", "lower"):
            blade = pixels(oak / f"{side}.png")
            marker = pixels(oak / f"check-{side}.png")
            red, _, blue = map(median, zip(*box(marker, 525, 235, 230, 230)))
            require(red > blue if side == "upper" else blue > red, f"{engine} {side} winding")
            green[side] = median(p[1] for p in box(blade, 525, 235, 230, 230))
            tip = box(blade, 600, 120, 80, 85)
            spots = sum(0.2126*r + 0.7152*g + 0.0722*b < 55 for r, g, b in tip)
            print(engine, side, "green", green[side], "tip spots", spots, "marker R/B", red, blue)
            require(spots < 34, f"{engine} {side} tip shadow")
        require(green["lower"] > green["upper"], f"{engine} face ordering")

    if failures:
        raise SystemExit(", ".join(failures))


if __name__ == "__main__":
    check(Path(sys.argv[1]))
