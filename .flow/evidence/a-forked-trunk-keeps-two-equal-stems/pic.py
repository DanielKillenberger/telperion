# pic.py out.jpg cols w h < lines "name|species or preset|rows|offset|caption..." ; the whole tree in the frame
import json,math,os,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
from run import *
D=float(os.environ.get('DIST','50')); S=(1500,1500)
def cell(l):
    n,p,x,k,*t=l.rstrip('\n').split('|')
    if n=='img': return dict(img=p,lines=[x,k]+t)
    q=f'{W}raw/p_{n}_{k}'; f=fam(p,x) if p in SEED else json.loads(x or '{}'); json.dump(f,open(q+'.json','w'))
    env={'RAYON_NUM_THREADS':'4','PATH':'/usr/bin:/bin','HOME':'/tmp',**{e:v for e,v in os.environ.items() if e.startswith('FORK_')}}
    seed=str((SEED[p] if p in SEED else 1)+int(k)); pre='ordinary' if p in SEED else p
    m=subprocess.run([W+'limbs',pre,seed,q+'.json'],capture_output=True,text=True,env=env); m=json.loads(m.stdout)
    H=m['height']; cam=dict(distance=D,targetHeight=float(os.environ.get('AIM',min(1,15.5/H))),elevation=-8,azimuth=float(os.environ.get('AZ','30')),fov=42)
    r=subprocess.run([W+'headless','--preset',pre,'--seed',seed,'--family',q+'.json','--out',q+'.png','--size','%dx%d'%S,'--camera',json.dumps(cam),'--figure-at','4'],capture_output=True,text=True,env=env)
    if r.returncode: print(n,(r.stdout+r.stderr)[-300:])
    L=m['limbs']; md=lambda a:sorted(b[a] for b in L)[len(L)//2]
    return dict(img=q+'.png',lines=t+[f"{H:.1f} m tall, {m['width']:.0f} m wide, trunk {m['trunk_cm']:.0f} cm",f"limbs: {md('forks')} forks, wander {md('wander'):.2f},",f"bare {md('leafy'):.2f}, outer leaves {m['outer']:.2f}"])
if __name__=='__main__':
    out,c,w,h=sys.argv[1:]
    with ThreadPoolExecutor(2) as e: J=list(e.map(cell,[l for l in sys.stdin if l.strip()]))
    json.dump(dict(cols=int(c),w=int(w),h=int(h),q=.8,cells=J),open(out+'.json','w')); subprocess.run([W+'cells',out,out+'.json'],check=True)
