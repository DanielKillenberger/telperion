"""The same figures for ours and the scans: same.py '<name>=<json rows on dome>' ...  env BASE"""
import sys, os, json; sys.path[:0]=["/var/tmp/beech-open/s"]
import joint as J, numpy as np
from concurrent.futures import ProcessPoolExecutor
m=lambda t,f: float(np.median(t["figures"][f])) if len(t["figures"].get(f,[])) else np.nan
def line(t):
    h=t["tree"]["height"]; w=2*h*np.nanmax([m(t,f) for f in J.C.FAMILIES["crown"]])
    return [h,t["tree"]["breast"],w,m(t,"lowest limb"),*[m(t,f) for f in ("angle at the trunk","angle, middle third","angle, last third")],h*m(t,"limb length, low crown"),h*m(t,"limb length, middle crown"),m(t,"limbs a metre of crown")]
if __name__=="__main__":
    base=json.load(open("/var/tmp/beech-open/s/dome.json")); sets={a.split("=",1)[0]:json.loads(a.split("=",1)[1]) for a in sys.argv[1:]}; S=(41,42,43,51,52,53)
    jobs=[((({} if n.startswith("today") else base)|r|{"neighbourCloseness":c}),s,J.AGE[pl],"wood") for n,r in sets.items() for pl,c in J.PLACES.items() for s in S]
    with ProcessPoolExecutor(4) as p: g=list(p.map(J.B.grow,jobs))
    print(f"{'':24} tall breast widest lowest | angle near mid far | limb m low mid | limbs/m | score")
    f=lambda ts:"{:5.1f} {:5.2f} {:6.1f} {:5.2f} | {:4.0f} {:4.0f} {:4.0f} | {:5.1f} {:5.1f} | {:4.1f}".format(*np.nanmedian([line(t) for t in ts],0))
    for k,pl in enumerate(J.PLACES):
        print(f"{pl:7}{'scans':17}",f(J.SCANS[pl]))
        for i,n in enumerate(sets):
            ts=[t for t in g[12*i+6*k:12*i+6*k+6] if t]; print(f"{pl:7}{n:17}",f(ts) if ts else "none", f"| {J.loss(ts,pl)[0]:.2f}" if ts else "")
