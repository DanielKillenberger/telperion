"""The same rows in stands of other heights: stand.py <rows.json|today> <closeness> <TOP:GAP:LEAFBASE:LAYERS,...> <seeds> [age] ; read as the scans are"""
import sys,os,json; sys.path[:0]=["/var/tmp/beech-open/s"]
import down as D, joint as J, numpy as np
from concurrent.futures import ProcessPoolExecutor
from same import line
def one(j):
    r,s,age,a=j; os.environ.update(dict(zip(("TRY_TOP","TRY_GAP","TRY_LEAFBASE","TRY_LAYERS"),a.split(":")))); return J.B.grow((r,s,age,"wood"))
if __name__=="__main__":
    f,c,arms,seeds,*age=sys.argv[1:]; age=int(age[0]) if age else 100; ov=json.loads(os.environ.get("OVER","{}")); r=({} if f=="today" else json.load(open(f)))|ov|{"neighbourCloseness":float(c)}; S=seeds.split(","); A=arms.split(",")
    with ProcessPoolExecutor(int(os.environ.get("WORKERS",6))) as p: g=list(p.map(one,[(r,int(s),age,a) for a in A for s in S]))
    fm=lambda t:"{:5.1f} {:5.2f} {:6.1f} {:5.2f} | {:4.0f} {:4.0f} {:4.0f} | {:5.1f} {:5.1f} | {:4.1f}".format(*np.nanmedian([line(x) for x in t],0))
    print(f"{f.split('/')[-1]} {ov}\n{'top:gap:base:layers':20} tall breast widest lowest | angles | limb m low mid | per m | score\n{'scans':20}",fm(J.SCANS["forest"]))
    for i,a in enumerate(A):
        t=[x for x in g[i*len(S):(i+1)*len(S)] if x]; print(f"{a:20}",(fm(t)+f" | {J.loss(t,'forest')[0]:.2f} | lowest each {[round(float(line(x)[3]),2) for x in t]}") if t else "none grew",len(t))
