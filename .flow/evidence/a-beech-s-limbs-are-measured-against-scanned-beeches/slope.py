"""How long side branches are by their distance behind the bough's tip. slope.py name=rows:place:age ... (scans first)"""
import sys
sys.path.insert(0, '/var/tmp/boughs')
import boughs as b
from boughs import *
ED = [0, 1, 2, 3, 4, 6, 8, 12]

def prof(P, par):
    ln, wood, far, kids = tidy(P, par); z = P[:, 2] - P[:, 2].min(); H = np.percentile(z, 99.99)
    foot = int(np.argmax(np.where(par < 0, wood, 0))); tr = way(foot, wood, kids); on = set(tr)
    B = sorted(((wood[c], c, t) for t in tr for c in kids[t] if c not in on and z[t] > .3 * H and far[c] + ln[c] > 3), reverse=True)[:12]; o = []
    for w, c, t in B:
        ax = way(c, wood, kids); a = set(ax); L = ln[ax].sum(); at = np.cumsum(ln[ax])
        for k, i in enumerate(ax):
            for x in kids[i]:
                if x not in a and far[x] + ln[x] >= SHORT: o.append((L - at[k], far[x] + ln[x]))
    o = np.array(o); r = []; nb = len(B)
    for lo, hi in zip(ED[:-1], ED[1:]):
        s = np.sort(o[(o[:, 0] >= lo) & (o[:, 0] < hi)][:, 1])[::-1]
        r.append((s[:nb * 2].mean() if len(s) else np.nan, len(s) / nb / (hi - lo)))
    return r

def sc(p):
    b.boughs = prof; return b.scan(p)

def gr(j):
    n, rows, seed, age = j; t = f"/var/tmp/boughs/p-{os.getpid()}"; json.dump({"traits": {"form": rows}}, open(t + ".json", "w"))
    subprocess.run([E, t + ".json", str(seed), str(age), t + ".l", "european-beech", t + ".w"], capture_output=True)
    d = np.fromfile(t + ".w", "<f4").reshape(-1, 6).astype(float); return prof(*bald(d[:, [1, 3, 2]], d[:, 0].astype(int), d[:, 5], .0015))

def say(n, g):
    m = np.nanmedian(np.array(g, float), 0)
    print(f"{n:22} longest two a bough: " + " ".join(f"{x:5.2f}" for x in m[:, 0]) + "  | side branches a metre: " + " ".join(f"{x:4.2f}" for x in m[:, 1]), flush=True)

if __name__ == "__main__":
    from ours import PLACE
    print(f"{'metres behind the tip':43}" + "  ".join(f"{a}-{c}" for a, c in zip(ED[:-1], ED[1:])))
    with ProcessPoolExecutor(6) as ex:
        F = {}
        for a in sys.argv[1:]:
            n, r = a.split("=", 1); r, p, y = r.rsplit(":", 2); f, *m = r.split("+")
            rows = json.load(open(f))["traits"]["form"] | {k: float(v) for k, v in (x.split("=") for x in m)} | PLACE[p]
            F[n] = [ex.submit(gr, (n, rows, s, int(y))) for s in (109, 110, 111, 112)]
        say("scans", list(ex.map(sc, sorted(glob.glob(D + "*.json")))))
        for n, f in F.items(): say(n, [x.result() for x in f])
