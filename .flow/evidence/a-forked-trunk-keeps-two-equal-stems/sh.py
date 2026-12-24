# sh.py out.jpg w "age:off:dist:aim,..." < tries "name|sp|rows" : one row of pictures a try; a leading "ph" list with PH=71j,71k
import json,os,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
from run import *
from pic import cell
out,w,V=sys.argv[1:]; V=[v.split(':') for v in V.split(',')]; T=[l.rstrip('\n').split('|') for l in sys.stdin if l.strip()]
def one(a):
    (n,sp,x),(age,off,d,aim)=a; n=n.split()[0]
    os.environ_=None
    return sp,n,x,age,off,d,aim
def draw(a):
    sp,n,x,age,off,d,aim=one(a); env={**os.environ,'DIST':d,'AIM':aim}
    q=f'raw/s_{n}_{age}_{off}'
    subprocess.run([sys.executable,'pic.py',q+'.jpg','1','300','300'],input=f'{n}_{age}|{sp}|{x},age={age}|{off}|{n}: {age} y, seed +{off}\n',text=True,env=env,cwd=W,check=True)
    return json.load(open(W+q+'.jpg.json'))['cells'][0]
with ThreadPoolExecutor(3) as e: J=list(e.map(draw,[(t,v) for t in T for v in V]))
P=[dict(img=f'{W}ph/{p}.jpg',lines=[p]) for p in os.environ.get('PH','').split(',') if p]
P+=[dict(img=P[0]['img'],lines=['']) for _ in range((-len(P))%len(V))] if P else []
json.dump(dict(cols=len(V),w=int(w),h=int(os.environ.get('CH',w)),q=.75,cells=P+J),open(W+'sh.json','w')); subprocess.run([W+'cells',out,W+'sh.json'],check=True)
