# lm.py < lines "index|name|rows" : s-48's limb measure (py/limbs.rs), seeds 1 to 3, medians over the five thickest limbs; low forks from sm_fork
import json,os,subprocess,sys,statistics as S
sys.path.insert(0,'/tmp/sp3/py'); import fk
from concurrent.futures import ThreadPoolExecutor
def one(a):
    i,n,x,k=a; t=f'/tmp/sp2/m/lm_{i}_{n}_{k}.json'.replace(' ','_'); json.dump(fk.fam(i,x),open(t,'w'))
    e=subprocess.run(['/tmp/sp3/limbs','ordinary',str(int(fk.seeds[i])+k),t],capture_output=True,text=True,env={'RAYON_NUM_THREADS':'2'}); os.remove(t)
    if e.returncode: return dict(failed=e.stderr[-200:])
    r=json.loads(e.stdout); q,_=fk.measure(i,f'{n}@{k}',x); f=q['fork']; r['fork']=(round(f['at'],2) if f['at'] is not None else None,f['count']); return r
if __name__=='__main__':
    T=[l.rstrip('\n').split('|') for l in sys.stdin if l.strip()]; so=[int(x) for x in os.environ.get('SO','0,100,200').split(',')]
    with ThreadPoolExecutor(3) as e: R=list(e.map(one,[(*t,k) for t in T for k in so]))
    for j,(i,n,_) in enumerate(T):
        G=R[j*len(so):(j+1)*len(so)]; ok=[r for r in G if 'limbs' in r]
        if not ok: print(n,G[0]['failed']); continue
        L=[l for r in ok for l in r['limbs']]; m=lambda k:S.median(l[k] for l in L); M=lambda k:S.median(r[k] for r in ok)
        five=S.median(sum(l['leaves'] for l in r['limbs'])/max(1,r['leaves']) for r in ok)
        print(f"{i} {n:10} forks {m('forks'):.0f} wander {m('wander'):.2f} bare {m('leafy'):.2f} outer {S.mean(r['outer'] for r in ok):.2f} five {five:.2f} lean {m('lean'):.0f} | h {M('height'):.1f} w {M('width'):.1f} trunk {M('trunk_cm'):.0f} leaves {M('leaves')/1000:.0f}k | low fork {[r['fork'] for r in ok]}",flush=True)
