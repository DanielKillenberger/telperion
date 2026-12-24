# fk.py : lines "index name[@off] @KFILE,rows" -> one line per tree: height, width, drawn trunk, leaf area, first fork (share of height, count, lean, thickness), stems at 30/40/50/60 %
import sys,subprocess,json,os,time
from concurrent.futures import ThreadPoolExecutor
K={'F':'traits/form','M':'material','R':'traits/roots','S':'surface','E':'element','C':'canopy','B':'bloom','W':'traits/wood'}
seeds=dict(l.split() for l in open('/tmp/sp2/all.txt'))
def fam(i,r):
    while '@' in r:
        a=r.index('@'); f,_,rest=r[a+1:].partition(','); r=r[:a]+open('/tmp/sp3/'+f).read().replace('\n','')+','+rest
    f=json.load(open(f'/tmp/sp2/raw/fam6/s_{int(i):03d}.json')); f['material'].setdefault('barkMoss',.5); f['canopy'].setdefault('leafletJoin',0)
    C=json.load(open('/tmp/sp3/cat_new.json'))
    f['canopy']={k:v for k,v in f['canopy'].items() if k in C['canopy']}; f['element']={k:v for k,v in f['element'].items() if k in C['element']}
    for x in filter(None,r.replace(' ','').split(',')):
        x=K[x[0]]+x[1:] if x[1:2]=='/' else x; p,v=x.split('='); *g,k=p.split('/'); o=f
        for a in g:o=o[a]
        if len(g)==1 and k not in C.get(g[0],{}): continue
        assert k in o,p; o[k]=int(v) if v.lstrip('-').isdigit() else float(v)
    return f
def measure(i,n,r):
    f=fam(i,r); off=int(n.split('@')[1]) if '@' in n else 0; t=f'/tmp/sp2/m/f{i}_{time.time_ns()}'; json.dump(f,open(t+'.json','w'))
    e=subprocess.run(['/tmp/sp3/sm_fork','--case',f's:oregon-white-oak:ordinary:{int(seeds[i])+off}','--family',t+'.json','--output',t+'.jsonl'],capture_output=True,text=True,env={'RAYON_NUM_THREADS':'2'})
    q=next((x['metrics'] for x in map(json.loads,open(t+'.jsonl')) if x.get('metrics')),None)
    why=[x.get('reason') for x in map(json.loads,open(t+'.jsonl')) if x.get('event')=='failed']; os.remove(t+'.json'); os.remove(t+'.jsonl')
    return q,why
def one(l):
    i,n,r=(l.split(None,2)+[''])[:3]; q,why=measure(i,n,r.strip())
    if not q: return f'{i} {n} FAILED {why}'
    k=q['fork']; v=lambda a:q.get(a,{}).get('value') or 0
    a=f"{k['at']:.2f}" if k['at'] else ' -- '
    return f"{i} {n:14} h{v('height_m'):5.1f} w{v('crown_width_m'):5.1f} base{v('crown_base_m'):5.1f} trunk{(q['drawn_m'] or [0])[0]*100:4.0f} A{v('leaf_area_m2'):5.0f} | fork {a} n{k['count']} lean {k['lean']} thick {k['thick']} | stems {k['stems']}"
if __name__=='__main__':
  with ThreadPoolExecutor(2) as p:
      for r in p.map(one,[l for l in sys.stdin if l.strip()]): print(r,flush=True)
