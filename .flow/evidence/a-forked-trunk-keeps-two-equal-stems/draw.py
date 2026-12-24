# draw.py out.jpg cols w h < lines "species off r ap extra|line|line" or "img path|line|line"
import json,math,os,subprocess,sys
from concurrent.futures import ThreadPoolExecutor
from run import *
CAM={'71':(dict(distance=34.6,at=14.1,elevation=-19.9,azimuth=30,fov=50),3,(1260,1400)),'185':(dict(distance=14.8,at=6.4,elevation=-19,azimuth=30,fov=67),4,(1200,1600))}
def cell(l):
    h,*t=l.rstrip('\n').split('|')
    if h.startswith('img '): return dict(img=h[4:],lines=t)
    i,off,r,ac,*x=h.split(); o=measure(h); cam,person,(w,hh)=CAM[i]; cam=dict(cam); H=o['h']; cam['targetHeight']=min(1,cam.pop('at')/H)
    q=f"{W}raw/{i}_{off}_{r}_{ac}_{abs(hash(' '.join(x)))%9999}"; f=fam(i,f'F/apicalControl={ac},'+(x[0] if x else '')); json.dump(f,open(q+'.json','w'))
    a=[W+'headless','--preset','ordinary','--seed',str(SEED[i]+int(off)),'--family',q+'.json','--out',q+'.png','--size',f'{w}x{hh}','--camera',json.dumps(cam),'--figure-at',str(person)]
    p=subprocess.run(a,capture_output=True,text=True,env={'RAYON_NUM_THREADS':'4','PATH':'/usr/bin:/bin','HOME':'/tmp','FORK_R':r,**{k:'1' for k in ('FORK_LIMB_STEER','FORK_NO_UPRIGHT') if os.environ.get(k)}})
    if p.returncode: print(h,(p.stdout+p.stderr)[-300:])
    k=o['fork']; fo=f"fork {k['at']:.2f}, {k['count']} stems, lean {', '.join('%d'%v for v in k['lean'])}" if k['at'] else 'no fork'
    li=f"; {k['limbs']} other limbs, {k['limb_rel']:.0f}% as thick" if k.get('limbs') else ''
    e=math.radians(cam['elevation']); d=cam['distance']; fl=hh/2/math.tan(math.radians(cam['fov'])/2); y=1.85-cam['targetHeight']*H; z=d-y*math.sin(e)
    print(h,round(H,1),fo,li,flush=True)
    return dict(img=q+'.png',lines=t+[f"{H:.1f} m tall, trunk {o['trunk']:.0f} cm",fo+li],mark=[min(.86,.5+(person+.35)*fl/d/w),.5-(y*math.cos(e))*fl/z/hh,'1.75 m'])
out,cols,w,h=sys.argv[1:]
with ThreadPoolExecutor(2) as p: J=list(p.map(cell,[l for l in sys.stdin if l.strip()]))
json.dump(dict(cols=int(cols),w=int(w),h=int(h),q=.85,cells=J),open(W+'raw/cells.json','w'))
os.environ.get('CELLS') and json.dump(J,open(os.environ['CELLS'],'w'))
subprocess.run([W+'cells',out,W+'raw/cells.json'],check=True)
