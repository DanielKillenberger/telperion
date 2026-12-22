from sheets import ids,sheet
import re,json
ids+=['19x','20px']
data=[line.strip().split('|') for line in open('findings')]
def norm(x):return ' '.join(x.lower().split()[:2])
p=[norm(t) for t in open('parallel.txt')]
t=[norm(x[1]) for x in data]
s=set(map(norm,re.findall('"([A-Z][a-z]+ (?:× )?[a-z]+)"',open('../../../../crates/telperion-core/src/presets.rs').read().split('pub const CATALOGUE:')[1].split('];')[0])))
print('catalogue',s)
assert len(p)==100 and len(t)==len(set(t))==32
assert not s.intersection(t) and set(t)&set(p)=={'cedrus atlantica','salix alba'}
assert not set(t[:18]+t[20:]).intersection(p)
print('disjoint',len(set(t)-set(p)))
m={l.split()[0]:l.split()[1:] for l in open("metrics")}
C=json.load(open('cases.json'))
assert set(m)==set(C)
g=open('../../../../src/browser/parameters.generated.ts').read()
ranges={a:(b,c) for a,b,c in re.findall(r'path: "([^"]+)".*? low: ([^,]+), high: ([^,]+),',g)}
print(len(ranges),len(C))
for i in C:
 j=json.load(open(i+'.json'))
 for k,v in C[i][1].items():
  o=j
  for a in k[1:].split('/'):o=o[a]
  assert v==o
def fmt(k,v):
 l,h=ranges[k]
 return k.split('/')[-1]+'='+json.dumps(v)+('↑' if h!='null' and v==float(h) else '↓' if l!='null' and v==float(l) else '')
from collections import Counter,defaultdict
import pathlib
print(Counter(d[2] for d in data[:30]),Counter(d[2] for d in data[:18]+data[20:]))
for i in C:
 for n in range(len(C[i][2])):assert pathlib.Path(f'{i}-{n}.png').stat().st_size>5000 or i in ['28a','28b'],i
def patch(i):
 a=defaultdict(list)
 for k,x in C[i][1].items():
  a[k.rsplit('/',1)[0]].append(fmt(k,x))
 return ' '.join((g+' ' if g else '')+' '.join(l) for g,l in a.items())
with open('table','w') as f:
 for n,(i,(name,taxon,status,notes)) in enumerate(zip(ids,data)):
  if n in [0,30]:
   if n:print('\n### Two additional probes for the disjoint set\n',file=f)
   print('| ID and target | Verdict | H × W (m) | Controls at limits | Measured and observed |\n|---|---|---:|---|---|',file=f)
  h,w,*_=m[i]
  verdict=dict(R='REACHABLE TODAY',P='PARTIAL',G='GENUINE GAP')[status]
  controls=' '.join(x for x in patch(i).split() if x.endswith(('↑','↓')))
  print(f'| **{i}** {name} *{taxon}* | {verdict} | {h} × {w} | `{controls}` | {notes} |',file=f)
with open('patches','w') as f:
 for i in ids+['4','6c','7','9a','11e','12','13','14','15','16v','18','19f','20pv','21g','21h','23','24a','26']:
  print(f'- **{i}** `{C[i][0]}` · `{patch(i)}`',file=f)
