"""Measure the old fog pattern in unscaled 2560 × 1440 PNGs with Pillow and NumPy."""
import sys
from pathlib import Path

import numpy as np
from PIL import Image


def strength(patch):
    """Amplitude at the predicted bin relative to nearby spatial frequencies."""
    # The old interleaved gradient repeated at the nearest integer alias.
    # Each fog tap spanned four display pixels along each axis.
    cycles = 52.9829189 * np.array([0.06711056, 0.00583715])
    x, y = (cycles - np.rint(cycles)) / 4
    height, width = patch.shape
    window = np.outer(np.hanning(height), np.hanning(width))
    magnitude = np.abs(np.fft.fft2(window * (patch - patch.mean())))
    u, v = np.meshgrid(np.fft.fftfreq(width), np.fft.fftfreq(height))
    band = np.abs(np.hypot(u, v) - np.hypot(x, y)) < 0.004
    return magnitude[round(y * height), round(x * width)] / magnitude[band].mean()


if __name__ == "__main__":
    for path in map(Path, sys.argv[1:]):
        with Image.open(path) as image:
            if image.size != (2560, 1440):
                raise ValueError(f"{path} has been resized")
            light = np.asarray(image.convert("L"), dtype=float)
        bank = strength(light[448:960, 316:1084])
        reeds = strength(light[600:984, 810:1322])
        print(f"{path.name}  bank {bank:.2f}  reeds {reeds:.2f}")
