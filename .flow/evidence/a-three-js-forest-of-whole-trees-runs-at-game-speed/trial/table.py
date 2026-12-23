"""python3 -I table.py rows.jsonl: medians of the runs' medians, with their range, as Markdown."""
import json, sys, statistics as st
from collections import defaultdict
g = defaultdict(list)
for l in open(sys.argv[1]):
    r = json.loads(l)
    if r.get("failed") or r["fn"] not in ("ways", "proposal", "baseline"): continue
    k = {"ways": lambda: (r["way"], r["step"]), "proposal": lambda: (f"{r['camera']}, {r['group']} px / {r['edge']} px", "shadows" if r["shadows"] else "no shadows"), "baseline": lambda: (f"{r['count']} spruce", "shadows" if r["shadows"] else "no shadows")}[r["fn"]]()
    g[(r["fn"], r["api"], *k)].append(r)
for k, v in g.items():
    m = [r["ms"] for r in v]; f = lambda n: st.median(r.get(n, 0) for r in v)
    print(f"| {' | '.join(k)} | {st.median(m)} ({min(m)} to {max(m)}) | {max(r['p99'] for r in v)} | {f('submit')} | {f('update')} | {f('calls')} | {f('Mtri')} | n={len(v)}")
print("load", min(json.loads(l)["load"] for l in open(sys.argv[1])), "to", max(json.loads(l)["load"] for l in open(sys.argv[1])), sorted({json.loads(l)["before"] for l in open(sys.argv[1])}))
