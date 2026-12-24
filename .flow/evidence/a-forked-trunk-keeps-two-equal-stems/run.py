# run.py: reads "species seedoffset r apical [extra rows]" lines, writes one JSON line per tree.
import json,os,subprocess,sys,time
from concurrent.futures import ThreadPoolExecutor
W='/tmp/forked-trunk/'
K={'F':'traits/form','M':'material','R':'traits/roots','S':'surface','E':'element','C':'canopy','B':'bloom','W':'traits/wood'}
SEED={'71':3,'185':2,'66':7,'111':8}; AGE={'71':180,'185':120,'66':150,'111':72}; C=json.load(open(W+'cat_new.json'))
def fam(i,extra=''):
    f=json.load(open(f'{W}fam/s_{int(i):03d}.json')); f['material'].setdefault('barkMoss',.5); f['canopy'].setdefault('leafletJoin',0)
    f['canopy']={k:v for k,v in f['canopy'].items() if k in C['canopy']}; f['element']={k:v for k,v in f['element'].items() if k in C['element']}
    rows=open(f'{W}K{i}.new').read().replace('\n','')+f',age={AGE[i]},'+extra
    for x in filter(None,rows.replace(' ','').split(',')):
        x=K[x[0]]+x[1:] if x[1:2]=='/' else x; p,v=x.split('='); *g,k=p.split('/'); o=f
        for a in g:o=o[a]
        if len(g)==1 and k not in C.get(g[0],{}): continue
        assert k in o,p; o[k]=int(v) if v.lstrip('-').isdigit() else float(v)
    return f
def measure(l):
    i,off,r,ac,*x=l.split(); t=f'{W}m/{i}_{off}_{r}_{ac}_{time.time_ns()}'
    json.dump(fam(i,f'F/apicalControl={ac},'+(x[0] if x else '')),open(t+'.json','w')); s=time.time()
    e=subprocess.run([W+'sm','--case',f's:oregon-white-oak:ordinary:{SEED[i]+int(off)}','--family',t+'.json','--output',t+'.jsonl'],capture_output=True,text=True,env={'RAYON_NUM_THREADS':'2','FORK_R':r,'FORK_LOG':'1',**{k:'1' for k in ('FORK_LIMB_STEER','FORK_NO_UPRIGHT') if os.environ.get(k)}})
    L=list(map(json.loads,open(t+'.jsonl'))) if os.path.exists(t+'.jsonl') else []
    q=next((d for d in L if d.get('metrics')),None)
    o=dict(species=i,off=int(off),r=float(r),ac=float(ac),extra=x,secs=round(time.time()-s,1))
    if not q: o['failed']=[d.get('reason') for d in L if d.get('event')=='failed'] or e.stderr[-300:]
    else:
        m=q['metrics']; v=lambda a:(m.get(a) or {}).get('value')
        o.update(h=v('height_m'),w=v('crown_width_m'),area=v('leaf_area_m2'),trunk=(m['drawn_m'] or [0])[0]*100,fork=m['fork'],timing=q.get('timing_ms'))
    # sisters born on a stem: year, height, share, parent recruitment, identity
    o['sisters']=[list(map(float,s.split()[1:])) for s in e.stderr.splitlines() if s.startswith('SISTER')]
    for z in ('.json','.jsonl'):
        if os.path.exists(t+z): os.remove(t+z)
    return o
if __name__=='__main__':
    n=int(os.environ.get('N','5'))
    with ThreadPoolExecutor(n) as p, open(sys.argv[1],'a') as f:
        for o in p.map(measure,[l for l in sys.stdin if l.strip()]):
            f.write(json.dumps(o)+'\n'); f.flush()
