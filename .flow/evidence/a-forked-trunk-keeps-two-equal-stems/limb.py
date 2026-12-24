# limb.py out.jsonl < lines "name|preset or 71|extra rows"; seeds (offsets 0,100,200)
import json,os,subprocess,sys,statistics as S
from concurrent.futures import ThreadPoolExecutor
from run import *
def one(a):
    name,p,x,k=a; t=None; env={'RAYON_NUM_THREADS':'2',**{e:v for e,v in os.environ.items() if e.startswith('FORK_')}}
    if p in SEED: t=f'{W}m/l_{abs(hash(name))}_{k}.json'; json.dump(fam(p,x),open(t,'w')); c=[W+'limbs','ordinary',str(SEED[p]+k),t]
    else:
        if x: t=f'{W}m/l_{name}_{k}.json'; f={}; [f.update(json.loads(x))]; json.dump(f,open(t,'w'))
        c=[W+'limbs',p,str(1+k)]+([t] if t else [])
    e=subprocess.run(c,capture_output=True,text=True,env=env)
    if t: os.remove(t)
    return dict(name=name,seed=k//100+1,rows=x,**(json.loads(e.stdout) if e.returncode==0 else dict(failed=e.stderr[-200:])))
def show(R):
    L=[l for r in R for l in r['limbs']]; m=lambda k:S.median(l[k] for l in L); q=lambda k:[sorted(l[k] for l in L)[i] for i in (len(L)//4,3*len(L)//4)]
    g=lambda k:'%.2f (%.2f-%.2f)'%(m(k),*q(k))
    return f"forks {m('forks'):.0f} ({q('forks')[0]}-{q('forks')[1]}) wander {g('wander')} first leaf {m('first_leaf'):.2f} bare {g('leafy')} outer {S.mean(r['outer'] for r in R):.2f} | limb {m('length_m'):.0f} m, {m('cm'):.0f} cm, lean {m('lean'):.0f} | h {S.median(r['height'] for r in R):.1f} w {S.median(r['width'] for r in R):.1f} trunk {S.median(r['trunk_cm'] for r in R):.0f} leaves {S.median(r['leaves'] for r in R)/1000:.0f}k | thin {S.median(r['thin_trunk'] for r in R):.0f}+{S.median(r['thin_limbs'] for r in R):.0f} strong {S.median(r['strong'] for r in R):.0f} five {S.median(sum(l['leaves'] for l in r['limbs'])/r['leaves'] for r in R):.2f} LAI {S.median(r['lai'] for r in R):.1f}"
if __name__=='__main__':
    T=[l.rstrip('\n').split('|') for l in sys.stdin if l.strip()]
    J=[(n,p,x,k) for n,p,x in T for k in map(int,os.environ.get('SO','0,100,200').split(','))]
    with ThreadPoolExecutor(4) as e: R=list(e.map(one,J))
    with open(sys.argv[1],'a') as f: [f.write(json.dumps(r)+'\n') for r in R]
    for n,_,x in T:
        G=[r for r in R if r['name']==n]; ok=[r for r in G if 'limbs' in r]
        print(f'{n:12}',show(ok) if ok else G[0]['failed'],'' if len(ok)==len(G) else f'{len(ok)} of {len(G)}')
