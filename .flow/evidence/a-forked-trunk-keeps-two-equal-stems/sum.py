import json,sys,statistics as S
from collections import defaultdict
G=defaultdict(list)
for f in sys.argv[1:]:
    for l in open(f):
        d=json.loads(l); G[(d['species'],' '.join(d['extra']),d['ac'],d['r'])].append(d)
med=lambda x:S.median(x) if x else float('nan')
print('sp  extra | ac r | ok  <.40  2-4stems | median: fork stems angle | limbs limb% limbcm | h w trunk area | sisters secs')
for k,L in sorted(G.items()):
    ok=[d for d in L if 'fork' in d]; F=[d['fork'] for d in ok]; g=[f for f in F if f['at']]
    both=sum(1 for f in g if f['at']<.4 and 2<=f['count']<=4)
    print(f"{k[0]:3} {k[1]:40} {k[2]:4} {k[3]:3} | {len(ok):2} low{sum(f['at']<.4 for f in g):3} both{both:3} | {med([f['at'] for f in g]):.2f} n{med([f['count'] for f in g]):.0f} {med([a for f in g for a in f['lean']]):3.0f} | {med([f['limbs'] for f in g]):4.0f} {med([f['limb_rel'] for f in g if f['limbs']]):4.0f}% {med([f['limb_cm'] for f in g if f['limbs']]):5.1f} | {med([d['h'] for d in ok]):5.1f} {med([d['w'] for d in ok]):5.1f} {med([d['trunk'] for d in ok]):4.0f} {med([d['area'] for d in ok]):5.0f} | {med([len(d['sisters']) for d in L]):6.0f} {max(d['secs'] for d in L)}", '' if len(ok)==len(L) else [d.get('failed') for d in L if 'fork' not in d][:1])
