# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.6.0", "opencv-python-headless==5.1.0.95"]
# ///
"""Check the outward creek turn on uncompressed browser captures.

uv run scripts/check-forest-motion.py control.rgb live.rgb [another.rgb ...]

Use packed RGB24, 2560 × 1440, seconds 5 through 6 inclusive at 30 Hz.
The first file supplies motion for every comparison. On its own the
control is measured too. With candidates only the candidates must pass.
"""

import argparse
from pathlib import Path

import cv2 as cv
import numpy as np

REGIONS = (("crown", 1250, 100, 3.55), ("stems", 300, 500, 1.58), ("grass", 1710, 1080, 1.59))
SHAPE = (31, 1440, 2560, 3)
LUMA = np.array([0.2126, 0.7152, 0.0722], dtype=np.float32) * (219 / 255)


def capture(path):
    if path.stat().st_size != np.prod(SHAPE):
        raise ValueError(f"{path} needs exactly {SHAPE[0]} complete RGB24 frames")
    return np.memmap(path, dtype=np.uint8, mode="r", shape=SHAPE)


def tracks(reference):
    # Estimate travel on broad structure. Measure on the untouched pixels.
    gray = [np.rint(cv.GaussianBlur(frame, (9, 9), 1.35)).astype(np.uint8) for frame in reference]
    flow = cv.DISOpticalFlow_create(cv.DISOPTICAL_FLOW_PRESET_MEDIUM)
    flow.setFinestScale(0)
    xy = np.indices(gray[0].shape, dtype=np.float32)[::-1].transpose(1, 2, 0)
    for before, centre, after in zip(gray, gray[1:], gray[2:]):
        previous = flow.calc(centre, before, None)
        following = flow.calc(centre, after, None)
        # Reject newly exposed surfaces and uncertain correspondences.
        # Use one velocity for both neighbours so a pulse cannot steer
        # the two measurements independently towards a better match.
        velocity = (following - previous) * 0.5
        speed = np.linalg.norm(velocity, axis=2)
        valid = (np.linalg.norm(previous + following, axis=2) < 0.6) & (speed < 12)
        valid[:16] = valid[-16:] = False
        valid[:, :16] = valid[:, -16:] = False
        yield xy - velocity, xy + velocity, valid, speed


def reversal(before, centre, after):
    left, right = centre - before, centre - after
    return np.where(left * right > 0, np.minimum(abs(left), abs(right)), 0)


def measure(region, frames):
    name, x, y, limit = region
    views = [f[:, y:y + 320, x:x + 420] @ LUMA + 16 for f in frames]
    energy = np.zeros(len(views))
    used = 0
    travel = 0
    for i, (past, future, valid, speed) in enumerate(tracks(views[0]), 1):
        used += valid.sum()
        travel += np.sum(speed[valid])
        for j, view in enumerate(views):
            pulse = reversal(
                cv.remap(view[i - 1], past, None, cv.INTER_CUBIC),
                view[i],
                cv.remap(view[i + 1], future, None, cv.INTER_CUBIC),
            )[valid]
            energy[j] += np.sum(pulse * pulse, dtype=np.float64)
    coverage = used / ((len(views[0]) - 2) * (320 - 32) * (420 - 32))
    if coverage < 0.5 or travel / used < 0.1:
        raise ValueError(f"{name} has insufficient tracked motion")
    for view in views:
        if any(np.array_equal(a, b) for a, b in zip(view, view[1:])):
            raise ValueError(f"{name} contains a repeated picture")
    rms = np.sqrt(energy / used)
    print(f"{name} tracked {coverage:.1%}, limit {limit:.2f}, RMS", *(f"{v:.4f}" for v in rms))
    return bool(np.all(rms[1 if len(rms) > 1 else 0:] <= limit))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("captures", nargs="+", type=Path)
    cv.setNumThreads(2)
    inputs = [capture(path) for path in parser.parse_args().captures]
    checks = [measure(region, inputs) for region in REGIONS]
    raise SystemExit(0 if all(checks) else 1)
