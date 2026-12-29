"""The trees the pictures are taken of: a made or start tree with its fruit's rows set."""
import json, os
R = os.path.dirname(os.path.abspath(__file__)) + '/raw/'
S = os.path.expanduser('~/.cache/telperion-species/')
GREEN = (0.30, 0.38, 0.10)
def make(name, base, colour, age=None, **bloom):
    f = json.load(open(base)); f = f.get('family', f)
    f['bloom'].update({'fruitSet': 1.0, 'scatter': 0.1}, **bloom)
    b = f['bloom']
    life = b['lasts'] * (1 - 0.5 * b['stagger'])
    shown = b['fruitRipening'] + b['fruitHang'] / 6
    b['displayPhase'] = (b['opens'] + .75 * life + shown * (1 - .75 * life) + .5 * (b['lasts'] - life)) % 1
    m = f['material']; m['fruitRed'], m['fruitGreen'], m['fruitBlue'] = colour
    if age: f['age'] = age
    json.dump(f, open(R + name + '.family.json', 'w'))
maple = S + 'sycamore-maple/made/2/family.json'
lime = 'apps/studio/maker/starts/small-leaved-lime.tree.json'
# Nutlet 5-10 mm across, wing 20-40 mm, at about a right angle (Wikipedia, sycamore maple).
make('maple', maple, (.42, .23, .06), petalLength=.004, ovaryExpansion=1., axialExpansion=1.1, wing=7.5, wingAt=0, wingSpread=.42,
     wingAsymmetry=.6, ovaryFlattening=.3, carpels=2, carpelSpread=90, fruitRipening=.35, fruitHang=.3)
# 25-45 mm long, 5-8 mm broad (sheet: european-ash).
make('ash', maple, GREEN, petalLength=.003, ovaryExpansion=.9, axialExpansion=2.6, wing=9., wingAt=0, wingSpread=.34,
     ovaryFlattening=.6, fruitRipening=.35, fruitHang=.3, florets=14, rachis=.06, pedicel=.012)
# 20 mm long, 15 mm broad, seed 6 mm in the middle (sheet: wych-elm).
make('elm', lime, (0.34, 0.42, 0.14), petalLength=.003, ovaryExpansion=1., axialExpansion=1.6, wing=1.8, wingAt=0, wingSpread=1.,
     ovaryFlattening=.7, fruitRipening=.12, fruitHang=.2, florets=14, rachis=0., pedicel=.004, pedicelVariation=.3, flowering=1.0, spread=80, spreadVariation=1.)
# The same trees with today's round fruit, to compare how they hold at a distance.
for name in ('maple', 'elm', 'ash'):
    f = json.load(open(R + name + '.family.json'))
    f['bloom'].update(wing=0, carpels=1, ovaryFlattening=0, ovaryExpansion=2.)
    json.dump(f, open(R + name + '-round.family.json', 'w'))
f = json.load(open(R + 'maple.family.json'))
f['bloom'].update(fruitRipening=.12)
f['bloom']['displayPhase'] = .58
f['material'].update(fruitRed=.38, fruitGreen=.4, fruitBlue=.1)
json.dump(f, open(R + 'maple-summer.family.json', 'w'))
# 4-7.5 cm long, 7.5 mm broad, flattened (sheet: golden-chain-tree).
chain = S + 'golden-chain-tree/made/2/family.json'
make('pod', chain, (.34, .40, .16), petalLength=.0038, ovaryExpansion=1., axialExpansion=1.1, ovaryElongation=12.5,
     ovaryFlattening=.45, fruitRipening=.2, fruitHang=.3, florets=12, scatter=.25)
# 30-60 cm long, 1.5-2.5 cm broad, round (sheet: golden-shower-tree).
make('long', chain, (.05, .03, .02), petalLength=.01, ovaryExpansion=1., axialExpansion=1.1, ovaryElongation=43.,
     fruitRipening=.2, fruitHang=.3, florets=1, scatter=.25, flowering=.3)
f = json.load(open(R + 'pod.family.json'))
f['bloom'].update(ovaryElongation=0, ovaryFlattening=0, ovaryExpansion=2., axialExpansion=4.)
json.dump(f, open(R + 'pod-round.family.json', 'w'))
# 5 cm across, 20-30 petals (sheet: kwanzan-cherry).
f = json.load(open(S + 'kwanzan-cherry/made/2/family.json')); f = f.get('family', f)
f['bloom'].update(petals=5, stamens=25, petalody=.9, petalLength=.025, petalWidth=.017, stamenLength=.010, open=92, petalCup=.45,
                  petalCurl=-.12, petalNotch=.12, petalWidest=.7)
json.dump(f, open(R + 'kanzan.family.json', 'w'))
f['bloom'].update(petalody=0)
json.dump(f, open(R + 'kanzan-single.family.json', 'w'))
