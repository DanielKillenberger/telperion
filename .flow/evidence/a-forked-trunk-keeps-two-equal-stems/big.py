# big.py INDEX OUTDIR < spec lines: large stills into large/INDEX, the pair list and a sheet into OUTDIR
# spec (views/bINDEX.py): owner, views {name:(camera,size)}, rows [(photo or None, photo caption, view, age, [offsets], [last-round still names])], KF row file
import json,os,subprocess,sys,textwrap,math
from concurrent.futures import ThreadPoolExecutor
from run import *
i,out=sys.argv[1:]; G={}; exec(open(f'{W}views/b{i}.py').read(),G); L=f'{W}large/{i}/'; os.makedirs(L,exist_ok=True)
X=open(f'{out}/{i}-rows.txt').read().replace('\n',''); E={'PATH':'/usr/bin:/bin','HOME':'/tmp'}
import run
def fam2(age): # the row file holds every row, so the base rows of run.fam are only repeated
    return fam(i,X+f',age={age}')
OLD={}
for l in open(f'{W}last-{i}-pairs.tsv').read().split('\n')[1:]:
    r=l.split('\t'); [OLD.__setitem__(a,b) for a,b in zip(r[::2],r[1::2])]
def meas(a):
    age,o=a; t=f'{W}m/b{i}_{age}_{o}'; json.dump(fam2(age),open(t+'.json','w'))
    if os.path.exists(t+'.jsonl'): os.remove(t+'.jsonl')
    subprocess.run([W+'sm','--case',f's:oregon-white-oak:ordinary:{SEED[i]+o}','--family',t+'.json','--output',t+'.jsonl'],capture_output=True,env={**E,'RAYON_NUM_THREADS':'4'})
    m=next(d['metrics'] for d in map(json.loads,open(t+'.jsonl')) if d.get('metrics'))
    return a,(m['height_m']['value'],m['crown_width_m']['value'],(m['drawn_m'] or [0])[0]*100,m['fork'])
need=sorted({(r[3],o) for r in G['rows'] for o in r[4]})
with ThreadPoolExecutor(2) as p: M=dict(p.map(meas,need))
for k,v in M.items(): print(k,v,flush=True)
def draw(a):
    view,age,o=a; cam,(w,h)=G['views'][view]; cam=dict(cam); H=M[age,o][0]; q=f'{L}{i}_g{age}{"@%d"%o if o else ""}_{view}'
    person=cam.pop('person',None)
    if 'k' in cam: cam['distance']=round(cam.pop('k')*H,2)
    if 'at' in cam: cam['targetHeight']=min(1,cam.pop('at')/H)
    json.dump(fam2(age),open(f'{W}m/d{i}_{age}.json','w'))
    r=subprocess.run([W+'headless','--preset','ordinary','--seed',str(SEED[i]+o),'--family',f'{W}m/d{i}_{age}.json','--out',q+'.png','--size',f'{w}x{h}','--camera',json.dumps(cam)]+(['--figure-at',str(person)] if person else ['--no-figure']),capture_output=True,text=True,env={**E,'RAYON_NUM_THREADS':'4'})
    if r.returncode: print(a,(r.stdout+r.stderr)[-300:])
    return a,q+'.png'
J=sorted({(r[2],r[3],o) for r in G['rows'] for o in r[4]})
with ThreadPoolExecutor(1) as p: P=dict(p.map(draw,J))
T=[];C=[];n=max((r[0] is not None)+len(r[4])+len(r[5]) for r in G['rows'])
for ph,cap,view,age,offs,lasts in G['rows']:
    own=f'Owner: "{G["owner"]}". ' if ph else ''
    r=[f'/tmp/sp3/large/ph/{ph}.jpg',own+cap] if ph else ['','no photograph of known size at this stage']; c=[dict(img=r[0],lines=textwrap.wrap(cap,52))] if ph else []
    for k,s in enumerate(lasts):
        p=f'/tmp/sp3/large/{i}/{s}.png'; t=OLD[p]; t='LAST ROUND, seed %d. '%(int(s.split('@')[1].split('_')[0])//100+1 if '@' in s else 1)+t[t.index('ours,'):]; r+=[p,t]; c.append(dict(img=p,lines=t.split('. ',1)))
    for o in offs:
        h,w,d,f=M[age,o]; t=f'NEW, seed {o//100+1}. ours, {age} years: {h:.1f} m tall, trunk {d:.0f} cm at 1.3 m'; r+=[P[view,age,o],t]; c.append(dict(img=P[view,age,o],lines=t.split('. ',1)))
    T.append(r); C+=c+[dict(img=W+'blank.png',lines=[''])]*(n-len(c))
m=max(map(len,T)); head=['photograph','caption']+sum(([f'still {j}',f'caption {j}'] for j in range(1,m//2)),[])
open(f'{out}/{i}-pairs.tsv','w').write('\n'.join('\t'.join(r) for r in [head]+T)+'\n')
json.dump(dict(cols=n,w=420,h=440,q=.8,cells=C),open(f'{W}large/{i}.json','w')); subprocess.run([W+'cells',f'{out}/{i}-sheet.jpg',f'{W}large/{i}.json'],check=True)
