"""clips.py <log of steps.mjs> <folder of the walks>: each walk as an mp4, and
the pictures just before and just after its changes, one row a change."""
import math
import re
import subprocess
import sys

log, folder = sys.argv[1:]
walks, name = {}, None
for line in open(log):
    if found := re.match(r"(walk\S*) ", line):
        name = found[1]
        walks[name] = []
    elif name and (found := re.match(r"  ([\d.]+) m, ", line)):
        walks[name].append(float(found[1]))
for name, places in walks.items():
    rows = []
    for away in places:
        frame = round(239 * math.log(160 / away) / math.log(160 / 6))
        pair = [f"{folder}/{name}/{max(0, frame + k):04d}.jpg" for k in (-2, 1)]
        rows += ["(", *pair, "+append", ")"]
    subprocess.run(["magick", *rows, "-append", "-quality", "88", f"{folder}/cut-{name}.jpg"], check=True)
    subprocess.run(["ffmpeg", "-loglevel", "error", "-y", "-framerate", "30", "-i", f"{folder}/{name}/%04d.jpg",
                    "-c:v", "libx264", "-crf", "20", "-pix_fmt", "yuv420p", f"{folder}/{name}.mp4"], check=True)
    print(name, places)
