"""Sheets of twelve stills: python3 -I sheets.py <stills dir> <sheet binary> <out prefix> <columns> <tile> <quality> <index ...>"""
import json, os, subprocess, sys
src, binary, prefix, columns, tile, quality = sys.argv[1:7]
manifest = {e["index"]: e for e in json.load(open(os.path.expanduser("~/Projects/telperion-species/all200_manifest.json")))}
rows = {}
for line in open(src + "/rows.jsonl"):
    r = json.loads(line); rows[r["index"]] = r
per = int(os.environ.get("PER", 12))
wanted = [int(i) for i in sys.argv[7:]]
for n in range(0, len(wanted), per):
    args = []
    for i in wanted[n:n + per]:
        h = rows.get(i, {}).get("height_m")
        args += [f"{src}/s_{i:03d}.png", f"{i} {manifest[i]['common_name']} · {manifest[i]['age']} y · {h or 0:.1f} m"]
    subprocess.run([binary, f"{prefix}{n // per + 1:02d}.jpg", columns, tile, quality, *args], check=True)
