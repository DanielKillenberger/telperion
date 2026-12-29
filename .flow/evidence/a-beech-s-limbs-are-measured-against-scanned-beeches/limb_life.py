"""One limb's books year by year, from TRY_LIMBS of stand-trial.diff: limb_life.py <file> [low|long]"""
import sys, collections
C="len leaf gross build upkeep ring leafl best reach out".split()
def read(f):
    L=collections.defaultdict(dict); T={}
    for r in open(f):
        w=r.split(); y=int(w[1])
        if w[0]=="T": T[y]=dict(h=float(w[2]),net=float(w[3]),leaf=float(w[4]))
        if w[0]=="L":
            v=list(map(float,w[7:])); L[w[3]][y]=dict(h=float(w[2]),born=int(w[4]),z=float(w[5]),debt=int(float(w[6])) if w[6][0].isdigit() else w[6],leaf=v[0],gross=v[1],build=v[2],keep=v[3],ring=v[4],mean=v[5]/v[0] if v[0] else 0,best=v[6],reach=v[7],len=v[8],out=v[9])
    return L,T
if __name__=="__main__":
    L,T=read(sys.argv[1]); end=max(T); live={k:v for k,v in L.items() if end in v}; how=sys.argv[2] if len(sys.argv)>2 else "low"
    big={k:v for k,v in live.items() if v[end]["leaf"]>.02*T[end]["leaf"]} or live
    k=min(big,key=lambda k:big[k][end]["z"]) if how=="low" else max(live,key=lambda k:live[k][end]["reach"])
    print(f"{sys.argv[1]}: living limbs at {end}: {len(live)}, foot over height:",[round(v[end]['z']/v[end]['h'],2) for v in sorted(live.values(),key=lambda v:v[end]['z'])])
    print(" year  tall foot/h reach leaf% | best light, of which left by the stand, mean on its leaf | a year: gain  leaves upkeep ring  owed to tree -> left | gain% of tree | debt")
    for y in sorted(L[k]):
        if y%5 and y!=end and y>L[k][y]["born"]+4: continue
        v=L[k][y]; t=T[y]; owed=.5*max(t["net"]/t["leaf"],0)*v["leaf"]; g=v["gross"] or 1e-12; left=v["gross"]-v["build"]-v["keep"]-v["ring"]
        print(f"{y:5} {v['h']:5.1f} {v['z']/v['h']:6.2f} {v['reach']:5.1f} {100*v['leaf']/t['leaf']:5.1f} | {v['best']:.2f} {v['out']:.2f} {v['mean']:.2f} | 100 {100*v['build']/g:5.0f} {100*v['keep']/g:5.0f} {100*v['ring']/g:5.0f} {100*owed/g:5.0f} -> {100*(left-owed)/g:4.0f} | {100*left/t['net'] if t['net'] else 0:5.1f} | {v['debt']}")
