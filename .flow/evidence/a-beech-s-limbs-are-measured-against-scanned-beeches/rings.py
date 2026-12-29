"""What a year's growth money pays for: rings that replace worn-out sapwood, pipes for more leaf, leaf. And one probe of the sapwood rows."""
import json, os, subprocess
from concurrent.futures import ThreadPoolExecutor
import numpy as np
B, T = "/var/tmp/beech-try/target/ci/examples/beech_wood", "/tmp/beechtips/"
V = dict(l.split(" = ") for l in open("/var/tmp/beech-try/crates/telperion-core/presets/european-beech.values").read().splitlines() if " = " in l)
print({k: v for k, v in V.items() if any(w in k.lower() for w in ("sapwoodresp", "sapwoodrings", "leafpersap", "growthresp", "coarseroot", "fineshoot"))})
RESP = float(next((v for k, v in V.items() if k.lower().endswith("sapwoodresp")), "0.022"))  # the engine's default
W = {"TRY_TOP": "age", "TRY_GAP": ".13"}
ARMS = {"t-both": (W | {"TRY_SPACE": "strike+pull", "TRY_LAM": ".3"}, {}), "t-mid": ({"TRY_TOP": ".6"}, {}),
        "mid, 100 rings": ({"TRY_TOP": ".6"}, {"sapwoodRingsLo": 100., "sapwoodRingsHi": 100.})}


def go(j):
    n, s = j
    env, wood = ARMS[n]
    src = json.load(open(f"/var/tmp/beech-trace/{'t-mid' if n[0] == 'm' else n}-{s}.json"))
    src["traits"]["wood"] = wood
    p = f"{T}r-{n.replace(' ', '').replace(',', '')}-{s}"
    json.dump(src, open(p + ".json", "w"))
    if not os.path.exists(p + ".books"):
        g = subprocess.run([B, "european-beech", p + ".json", str(s), "100"], env=os.environ | env | {"TRY_BOOKS": p + ".books", "TRY_TIPS": p}, capture_output=True, text=True)
        if g.returncode: return n, g.stderr[-200:], None, None
        open(p + ".txt", "w").write(g.stdout)
    return n, open(p + ".txt").read().split(), [json.loads(l) for l in open(p + ".books")], np.loadtxt(p + ".year")


with ThreadPoolExecutor(3) as pool:
    got = list(pool.map(go, [(n, s) for n in ARMS for s in (4, 104, 504)]))
for n in ARMS:
    print("\n" + n, [(g[1][2], g[1][3]) if g[2] else g[1] for g in got if g[0] == n])
    for y in (40, 60, 80, 100):
        v = []
        for m, _, b, q in got:
            if m != n or not b: continue
            b = b[y - 5:y]; q = q[(q[:, 0] > y - 5) & (q[:, 0] <= y)]
            rings = 100. if "100" in n else 50.
            worn = np.mean([sum(x["sap"]) for x in b]) / RESP / rings * 1.3 * 1.25
            v.append((np.mean([x["area"] for x in b]), np.mean([x["flows"][0] for x in b]), np.mean([x["flows"][1] for x in b]), q[:, 2].mean(), worn, q[:, 3].mean()))
        m = np.median(v, 0)
        print(f"  {y}: leaf {m[0]:.0f} m2, gross {m[1]:.1f}, upkeep {m[2]:.1f}, to grow with {m[3]:.1f}: worn-out rings {m[4]:.1f}, leaf {m[5]:.2f}, the rest {m[3]-m[4]-m[5]:.1f}")
