"""Grow whole trees under telperion-heavy. Follow study.rs for camera setup."""
import json
from pathlib import Path
import subprocess
import sys

root = Path(__file__).parent / "raw" / "realism"
# host, age, flowering, old wood, set, florets, rachis, stalk, spread, diameter, aspect,
# expansion, width, roughness, pigment, leaf length + width, camera span
studies = {
    "apple": ("european-beech", 16, .16, 0, .67, 1, 0, .032, 48, .071, .87, 2.85, .0024, .245, [.56,.027,.015], .089, .047, .16),
    "citrus": ("european-beech", 16, .18, 0, .72, 1, 0, .024, 34, .075, 1.045, 2.8, .0035, .48, [.87,.205,.008], .104, .042, .16),
    "rowan": ("european-beech", 15, .24, 0, .91, 18, .018, .019, 69, .0094, .98, 1.3, .0007, .33, [.69,.038,.008], .055, .018, .145),
    "jabuticaba": ("european-beech", 21, 0, .97, .87, 2.7, .002, .005, 58, .028, 1.02, 1.4, .001, .19, [.022,.005,.033], .064, .027, .26),
    "cacao": ("european-beech", 21, 0, .22, .44, 1, 0, .023, 9, .092, 2.35, 3.65, .008, .68, [.53,.19,.028], .20, .072, .355),
    "fig": ("european-beech", 15, .45, 0, .81, 1, 0, .012, 70, .05, 1.46, 1.05, .0031, .84, [.065,.044,.063], .125, .099, .155),
}

# Camera records are azimuth, rise/run, field width (m), target height,
# and optionally the index of a floret on the named tree.
shots = {
    ("apple",1): ["clay-side,90,.06,.16,0,83","clay-calyx,95,-.73,.134,0,83",
                  "skin,60,.05,.139,0,83","branch,90,.06,.54,0,83"],
    ("apple",7): ["clay-basin,135,.93,.137,0,49","clay-stalk,100,.33,.159,0,49",
                  "clay-calyx,45,-.64,.142,0,88","skin,105,.38,.159,0,49","branch,45,-.64,.52,0,88"],
    ("citrus",1): ["rind,150,-.2,.127,0,102","basin,-15,1.45,.155,0,41","branch,150,-.2,.48,0,102"],
    ("citrus",7): ["rind,90,.06,.15,0,57","basin,135,.93,.14,0,57","branch,0,.54,.46,0,104"],
    ("rowan",1): ["cluster,180,.54,.121,0,520","branch,90,.06,.39,0,2420","crown,180,.54,1.35,0,520"],
    ("rowan",7): ["cluster,90,.06,.125,0,1694","branch,180,.54,.37,0,1694","crown,90,.06,1.25,0,1694"],
    ("jabuticaba",1): ["cluster,100,.45,.22,0,149","trunk,135,.93,.47,0,149"],
    ("jabuticaba",7): ["cluster,180,.54,.196,0,36","trunk,155,.2,.47,0,36"],
    ("cacao",1): ["pod,105,-.1,.23,0,14","trunk,115,-.1,.53,0,14"],
    ("cacao",7): ["pod,90,.06,.29,0,0","trunk,112,.15,.52,0,0","side,145,.03,.34,0,0"],
    ("fig",1): ["neck,180,.54,.145,0,35","branch,90,.06,.34,0,210"],
    ("fig",7): ["neck,135,.93,.15,0,131","branch,0,.54,.28,0,97"],
}

def capture(name, seed, trial):
    preset,age,tips,wood,setting,count,axis,stalk,spread,diam,aspect,expansion,width,rough,rgb,length,breadth,span = studies[name]
    bloom = dict(florets=count,rachis=axis,pedicel=stalk,spread=spread,stamenWidth=width,
                 scatter=.09,stagger=.25,petalLength=diam/(2*expansion),fruitSet=setting,
                 seasonAdvance=.55,oldWoodFlowering=wood,ovaryExpansion=expansion,axialExpansion=aspect)
    rows = dict(age=age,bloom=bloom,supernatural=dict(enabled=True,flowering=dict(age14=tips)),
                element=dict(length=length,width=breadth),
                material=dict(zip(['fruitRed','fruitGreen','fruitBlue','fruitRoughness'],[*rgb,rough])))
    rows["traits"]=dict(form=dict(heightScale=10,apicalControl=.26,branchReadiness=1.8,
                         lateralAngleTarget=.96,shootMaxM=.36,twigReachM=.46,fineShootLeafM2=.065))
    if name=="citrus":
        rows["element"].update(serrationCount=0,serrationDepth=0,tipSharpness=1.3)
    if name=="rowan":
        rows["canopy"]=dict(leafletCount=9,rachisLength=.116,rachisWidth=.0014,terminalLeaflet=1)
        bloom["droop"]=.8
    if name=="fig":
        rows["element"].update(palmate=.78,lobeCount=3,lobeDepth=.54,axialSegments=12)
    recipe=root/f"{name}.json"
    recipe.write_text(json.dumps(rows,indent=2))
    folder=root/("trial" if trial else "final")
    folder.mkdir(exist_ok=True,parents=True)
    views=["whole"]
    if trial:
        for k in range(8):
            label="clay" if name=="apple" else "fruit"
            views.append(f"{label}{k},{45*k},{[.54,-.64,.06,.93][k%4]},{span},{.47+.25*(k%4)}")
    else:
        views.extend(shots[name,seed])
    subprocess.run(["target/ci/examples/fruit_study",preset,str(recipe),str(seed),str(folder/f"{name}{seed}"),
                    ";".join(views),"480" if trial else "1024"],check=True)

def sheet(title, files, columns, size):
    images = [root / "final" / f"{name}.png" for name in files]
    subprocess.run(["magick", "montage", "-background", "#232629", *images,
                    "-tile", f"{columns}x", "-geometry", f"{size}x{size}+2+2",
                    "-quality", "92", root / (title + ".jpg")], check=True)


def sheets():
    sheet("apple-clay", ["apple7-clay-stalk", "apple7-clay-basin", "apple7-clay-calyx"], 3, 388)
    sheet("fruit-studies", ["apple7-skin", "citrus7-basin", "rowan1-cluster",
                            "jabuticaba1-cluster", "cacao7-pod", "fig7-neck"], 3, 363)
    sheet("crowns", [f"{name}{seed}-whole" for seed in [1, 7] for name in studies], 3, 320)
    for name in studies:
        files = sorted(f.stem for f in (root / "final").glob(name + "*.png"))
        sheet(name + "-proofs", files, 3 if len(files) == 6 else 4, 300)


if __name__=="__main__":
    trial=sys.argv[1]=="trial"
    for name in sys.argv[2:] or studies:
        for seed in ([1] if trial else [1,7]):
            capture(name, seed, trial)
    if not trial and len(sys.argv)==2:
        sheets()
