"""Builds the owner's blind labelling page: owner-page/index.html and its pictures.

  python3 -I owner_page.py <list.json> <out dir>
list.json: [{"item", "drawn", "species", "age"}], in the order shown; an imagined tree has
"name", "brief" and perhaps "kind" instead of "species". The page says nothing about
any judge's opinion. Answers stay in the browser until "Copy my answers".
"""
import html, json, os, subprocess as sp, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import bundle

WRONG = ["Shape of the crown", "Size", "Leaves", "Colour", "Flowers or fruit", "Bark, trunk, roots", "Floating or broken parts", "Looks like another species", "The specimens", "The card picture"]
CSS = """
*{box-sizing:border-box}body{margin:0;font:17px/1.45 system-ui,sans-serif;background:#f6f5f1;color:#1d211c}
main{max-width:1180px;margin:0 auto;padding:16px 14px 110px}h1{font-size:24px;margin:8px 0}h2{font-size:22px;margin:0}
p{margin:8px 0;max-width:70ch}.sci{font-style:italic;color:#4c5549}.item{display:none}.item.on{display:block}
.pair{display:grid;gap:12px;margin:12px 0}.pair figure{margin:0}.pair img{width:100%;display:block;border-radius:8px;background:#ddd}
blockquote{margin:6px 0;padding:14px 16px;background:#fff;border-radius:8px;font-size:19px}figcaption{font-size:15px;color:#4c5549;margin:4px 2px}@media(min-width:900px){.pair{grid-template-columns:1fr 1fr}}
.row{display:flex;flex-wrap:wrap;gap:8px;margin:12px 0}button{font:inherit;padding:12px 16px;min-height:48px;border-radius:10px;border:1px solid #9aa394;background:#fff;color:inherit;cursor:pointer}
button.sel{background:#254d2c;color:#fff;border-color:#254d2c}.say button{flex:1 1 140px;font-weight:600}.why{display:none}.why.on{display:flex}
.why button{padding:9px 12px;min-height:44px;font-size:16px}textarea{width:100%;font:inherit;padding:10px;border-radius:10px;border:1px solid #9aa394;min-height:56px}
nav{position:fixed;left:0;right:0;bottom:0;background:#fffffff2;border-top:1px solid #cfd4ca;padding:10px 14px;display:flex;gap:10px;align-items:center;justify-content:center}
nav span{min-width:84px;text-align:center}.cred{font-size:13px;color:#5d665a}.cred a{color:inherit}
"""
JS = """
const key='tree-labels-1',N=document.querySelectorAll('.item').length;let at=0,a={};try{a=JSON.parse(localStorage[key]||'{}')}catch{}
const keep=()=>{try{localStorage[key]=JSON.stringify(a)}catch{}};
const draw=()=>{document.querySelectorAll('.item').forEach((e,n)=>{e.classList.toggle('on',n===at);const v=a[e.id]||{};
 e.querySelectorAll('.say button').forEach(b=>b.classList.toggle('sel',b.dataset.v===v.say));
 e.querySelector('.why').classList.toggle('on',!!v.say&&v.say!=='good');
 e.querySelectorAll('.why button').forEach(b=>b.classList.toggle('sel',(v.why||[]).includes(b.textContent)));
 e.querySelector('textarea').value=v.text||''});
 count.textContent=(at+1)+' of '+N;back.disabled=at===0;next.textContent=at===N-1?'Finish':'Next'};
document.addEventListener('click',e=>{const b=e.target.closest('button');if(!b)return;const i=b.closest('.item');
 if(b===back){at=Math.max(0,at-1);draw();scrollTo(0,0)}else if(b===next){if(at<N-1){at++;draw();scrollTo(0,0)}else finish()}
 else if(i){const v=a[i.id]=a[i.id]||{};if(b.dataset.v)v.say=b.dataset.v;else{v.why=v.why||[];const t=b.textContent;v.why=v.why.includes(t)?v.why.filter(x=>x!==t):[...v.why,t]}keep();draw()}
 else if(b===copy){navigator.clipboard?.writeText(out.value).then(()=>copy.textContent='Copied',()=>{out.select()});out.select()}});
document.addEventListener('input',e=>{const i=e.target.closest('.item');if(i){(a[i.id]=a[i.id]||{}).text=e.target.value;keep()}});
const finish=()=>{const lines=[...document.querySelectorAll('.item')].map(e=>{const v=a[e.id]||{};return [e.id,v.say||'no answer',(v.why||[]).join(', '),(v.text||'').replace(/\\s+/g,' ')].join(' | ')});
 out.value=lines.join('\\n');end.hidden=false;end.scrollIntoView()};
document.addEventListener('keydown',e=>{if(e.target.tagName==='TEXTAREA')return;if(e.key==='ArrowRight')next.click();if(e.key==='ArrowLeft')back.click()});draw();
"""


def shrink(source, target, side):
    sp.run(["magick", source, "-resize", f"{side}x{side}>", "-quality", "58", "-define", "webp:method=6", target], check=True)


def main():
    items, out = json.load(open(sys.argv[1])), sys.argv[2]
    os.makedirs(out + "/img", exist_ok=True)
    parts = []
    for n, e in enumerate(items, 1):
        real = "brief" not in e
        folder = f"{HERE}/raw/packs/{e['species']:03d}" if real else ""
        pack, held = json.load(open(folder + "/checked.json")) if real else {"common": e["name"], "scientific": e.get("kind", "An imagined tree")}, {}
        if real and os.path.exists(folder + "/photos.json"):
            held = json.load(open(folder + "/photos.json"))
        shrink(f"{e['drawn']}/{e['item']}/whole.jpg", f"{out}/img/{n:02d}-tree.webp", 1100)
        shrink(f"{e['drawn']}/{e['item']}/close.jpg", f"{out}/img/{n:02d}-close.webp", 1100)
        shrink(f"{e['drawn']}/{e['item']}/card.jpg", f"{out}/img/{n:02d}-card.webp", 512)
        x = html.escape
        if real:
            bundle.photos(folder, f"{out}/img/p.jpg")
            shrink(f"{out}/img/p.jpg", f"{out}/img/{n:02d}-photos.webp", 1100)
            os.remove(f"{out}/img/p.jpg")
            beside = f'<figure><img src="img/{n:02d}-photos.webp" alt="Photographs of the real plant"><figcaption>Photographs of the real plant</figcaption></figure>'
        else:
            beside = f'<figure class="brief"><figcaption>What it was meant to be, written before it was made</figcaption><blockquote>{x(e["brief"])}</blockquote></figure>'
        credit = "; ".join(f'<a href="{x(h["page"])}">{x(h["author"] or "unknown")}, {x(h["licence"])}</a>' for s, h in held.items() if os.path.exists(f"{folder}/{s}.jpg"))
        parts.append(f"""<section class="item" id="t{n:02d}"><h2>{x(pack['common'])}, {e['age']} years</h2><div class="sci">{x(pack['scientific'])}</div>
<div class="pair"><figure><img src="img/{n:02d}-tree.webp" alt="Our tree: three specimens, the first from two sides"><figcaption>Our tree: one specimen from two sides, then two more. The figure is 1.75 m tall.</figcaption></figure>
{beside}
<figure><img src="img/{n:02d}-close.webp" loading="lazy" alt="Our tree close up"><figcaption>Our tree close up: crown, shoots, one leaf or tuft, foot of the trunk</figcaption></figure>
<figure><img src="img/{n:02d}-card.webp" loading="lazy" alt="Library card"><figcaption>The picture on its library card</figcaption></figure></div>
<p><b>Is this tree good enough to publish under this name?</b></p>
<div class="row say"><button data-v="good">Good enough</button><button data-v="bad">Not good enough</button><button data-v="unsure">I cannot tell</button></div>
<div class="row why">{''.join(f'<button>{w}</button>' for w in WRONG)}</div>
<textarea placeholder="Anything to add (not needed)" aria-label="Anything to add"></textarea><p class="cred">{"Photographs: " + credit if credit else ""}</p></section>""")
    page = f"""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Which trees are good enough?</title><style>{CSS}</style>
<main><h1>Which trees are good enough?</h1><p>{len(items)} trees, about fifteen minutes. Say of each whether you would publish it in the library under its name. What an AI said of them is not shown, so that your answer is your own; some may be fine and some not. Your answers are kept on this device, so you can stop and go on later.</p>
{''.join(parts)}<section id="end" hidden><h2>Done</h2><p>Copy your answers and paste them into the chat.</p><textarea id="out" rows="12" readonly aria-label="Your answers"></textarea><div class="row"><button id="copy">Copy my answers</button></div></section></main>
<nav><button id="back">Back</button><span id="count"></span><button id="next">Next</button></nav><script>const end=document.getElementById('end'),out=document.getElementById('out'),copy=document.getElementById('copy'),back=document.getElementById('back'),next=document.getElementById('next'),count=document.getElementById('count');{JS}</script></html>"""
    open(out + "/index.html", "w").write(page)
    print(len(items), "trees", sum(os.path.getsize(f"{out}/img/{f}") for f in os.listdir(out + "/img")) // 1024, "KB")


if __name__ == "__main__":
    main()
