"""Paired 1024² stills. Run under telperion-heavy with the base headless binary as argv[1]."""
import json
from pathlib import Path
import subprocess
import sys

raw = Path(__file__).parent / 'raw'
raw.mkdir(exist_ok=True)
base, head = sys.argv[1], 'target/ci/examples/headless'
# age, terminal share, florets, axis, pedicel, spread, droop, stalk width,
# old wood competence, set, expansion, aspect, pigment, roughness
trees = {
    'apple': (14,.32,2,.018,.038,45,.25,.002,0,.58,2.8,.91,(.6,.017,.014),.36),
    'citrus': (14,.44,1,0,.023,32,.25,.002,0,.86,3,1.1,(.87,.22,.006),.23),
    'rowan': (14,.45,15,.065,.035,82,.35,.0012,0,.92,.45,1.05,(.8,.04,.006),.3),
    'cannonball': (18,0,3,.72,.13,50,.64,.009,.22,.5,6.5,.98,(.26,.108,.044),.83),
    'jabuticaba': (17,0,1,0,0,0,0,.001,1,1,1.52,1.03,(.016,.005,.023),.2),
    'yoshino': (17,1,5,.008,.022,50,.5,.0005,0,0,1,1,(.55,.06,.02),.45),
}
for name in sys.argv[2:] or trees:
    age,tips,count,rachis,pedicel,spread,droop,width,old,setting,expansion,aspect,rgb,rough = trees[name]
    for state, advance in [('before',0),('green',.28),('after',.55)]:
        if name == 'yoshino' and state=='green':
            continue
        bloom = dict(florets=count,rachis=rachis,pedicel=pedicel,spread=spread,droop=droop,stamenWidth=width)
        rows = dict(age=age,bloom=bloom,supernatural=dict(flowering=dict(age14=tips)))
        if state!='before' and name!='yoshino':
            bloom.update(fruitSet=setting,seasonAdvance=advance,oldWoodFlowering=old,
                         ovaryExpansion=expansion,axialExpansion=aspect)
            rows['material']=dict(zip(['fruitRed','fruitGreen','fruitBlue','fruitRoughness'],[*rgb,rough]))
        family=raw/f'{name}-{state}.json'
        family.write_text(json.dumps(rows))
        for view, camera in [('whole',{}),('close',dict(fill=6,targetHeight=.105 if old else .68,elevation=3,fov=20,distance=3.4 if old else 0))]:
            if view == 'close' and name == 'cannonball':
                camera.update(distance=6.2, targetHeight=.15)
            if view == 'close' and name in ('apple', 'citrus'):
                camera.update(fill=8)
            for seed in ([1, 7] if view == 'whole' and state != 'green' else [1]):
                prefix = '' if seed == 1 else f'seed{seed}-'
                out=raw/f'{prefix}{name}-{state}-{view}.png'
                subprocess.run([base if state=='before' else head,'--preset','yoshino-cherry',
                                '--seed',str(seed),'--size','1024x1024','--no-figure','--out',str(out),
                                '--camera',json.dumps(camera),'--family',str(family)],check=True)
