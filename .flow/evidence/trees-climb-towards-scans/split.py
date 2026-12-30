"""The split, drawn before any scan was looked at: every tree of a street list, halved within each size band."""
import json, random, csv, sys
name, ids, edges = sys.argv[1], open(sys.argv[2]).read().split(), [float(x) for x in sys.argv[3].split(',')]
t = {o[0]: o for o in csv.reader(open('/var/tmp/climb/all.csv'))}
rng = random.Random(1); fit, unseen = [], []
for lo, hi in zip(edges, edges[1:]):
    b = sorted(i for i in ids if lo <= float(t[i][2]) < hi); rng.shuffle(b)
    k = (len(b) + (len(fit) <= len(unseen))) // 2
    fit += b[:k]; unseen += b[k:]
json.dump({"fit": sorted(fit), "unseen": sorted(unseen)}, open(f'/var/tmp/climb/{name}.split.json', 'w'), indent=1)
print(name, len(fit), len(unseen))
