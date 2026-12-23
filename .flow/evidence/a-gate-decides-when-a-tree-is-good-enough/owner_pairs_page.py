"""The owner's page of matched pairs: one lean HTML file a part, for a MergeFoundry visual.

  python3 -I owner_pairs_page.py <pairs.json> <owner_list.json> <credits.json> <out.html> <first> <last> [<img path prefix>]
The pictures lie beside the page (13a.webp ...). One tree at a time; answers live in window.mergefoundry.state.
Nothing of what any judge said is read here.
"""
import html, json, os, sys

WRONG = ["Shape of the crown", "Size", "Leaves", "Colour", "Flowers or fruit", "Bark, trunk, roots", "Floating or broken parts", "Looks like another species", "The specimens", "The card picture"]
CSS = """
*{box-sizing:border-box}body{margin:0;font:16px/1.45 var(--font-sans,system-ui,sans-serif);background:var(--background);color:var(--foreground)}
main{position:relative;padding:4px 2px 16px}h1{font-size:15px;font-weight:600;margin:0 0 6px;color:var(--muted-foreground)}h2{font-size:22px;line-height:1.25;margin:0}p{margin:6px 0}
.sci{font-style:italic;color:var(--muted-foreground)}.facts{font-size:16px}.item{display:none}.item.on{display:block}
.pair{display:grid;grid-template-columns:1fr 1fr;gap:8px;margin:12px 0 0}.pair h3{grid-column:1/-1;font-size:15px;margin:0}.pair.up{padding:0 10%}figure{margin:0;min-width:0}
img{width:100%;height:auto;display:block;border-radius:6px;cursor:zoom-in}figcaption{font-size:14px;color:var(--muted-foreground);margin:4px 1px 0}
blockquote{margin:0;padding:14px;background:var(--card);border:1px solid var(--border);border-radius:6px;font-size:17px}
.last{display:grid;grid-template-columns:3fr 1fr;gap:8px;margin:12px 0;align-items:start}.row{display:flex;flex-wrap:wrap;gap:8px;margin:10px 0}
button{font:inherit;padding:10px 14px;min-height:44px;border-radius:8px;border:1px solid var(--border);background:var(--card);color:inherit;cursor:pointer}button:disabled{opacity:.45;cursor:default}
button.sel{background:var(--foreground);color:var(--background);border-color:var(--foreground)}.say button{flex:1 1 150px;font-weight:600}.why{display:none}.why.on{display:flex}.why button{font-size:15px;padding:6px 10px;min-height:38px}
textarea{width:100%;font:inherit;padding:10px;border-radius:8px;border:1px solid var(--border);background:var(--card);color:inherit;min-height:44px;height:44px;display:block}
[hidden]{display:none!important}.move{justify-content:space-between;align-items:center}.cred{font-size:12px;color:var(--muted-foreground)}.cred a{color:inherit}
#big{position:absolute;left:0;right:0;z-index:2;background:var(--background);border:1px solid var(--border);border-radius:8px;padding:8px}#big[hidden]{display:none}#big img{cursor:zoom-out}#big .row{margin:0 0 8px}
"""
ASK = f"""<p><b>Is this tree good enough to publish under this name?</b></p>
<div class="row say"><button data-v="good">Good enough</button><button data-v="bad">Not good enough</button><button data-v="unsure">I cannot tell</button></div>
<div class="row why">{''.join(f'<button>{w}</button>' for w in WRONG)}</div>
<textarea placeholder="Anything to add (not needed)" aria-label="Anything to add"></textarea>"""
JS = """
document.querySelectorAll('.ask').forEach(e=>e.append(document.getElementById('ask').content.cloneNode(true)));
document.querySelectorAll('figure').forEach(f=>{const c=document.createElement('figcaption');c.textContent=f.firstChild.alt;f.append(c)});
const mf=window.mergefoundry||{},S=Object.assign({at:0,a:{}},mf.state||{}),items=[...document.querySelectorAll('.item')],$=i=>document.getElementById(i);
const keep=()=>{try{mf.saveState&&mf.saveState(S)}catch{}},ans=i=>S.a[i]=S.a[i]||{};let pics=[],now=0;
const draw=()=>{items.forEach((e,n)=>{e.classList.toggle('on',n===S.at);const v=S.a[e.id]||{};
 e.querySelectorAll('.say button').forEach(b=>b.classList.toggle('sel',b.dataset.v===v.say));e.querySelector('.why').classList.toggle('on',!!v.say&&v.say!=='good');
 e.querySelectorAll('.why button').forEach(b=>b.classList.toggle('sel',(v.why||[]).includes(b.textContent)));e.querySelector('textarea').value=v.text||''});
 $('count').textContent=(S.at+1)+' of '+items.length;$('back').disabled=S.at===0;$('next').disabled=S.at===items.length-1;
 const done=items.filter(e=>(S.a[e.id]||{}).say).length;$('send').textContent='Send my answers ('+done+' of '+items.length+')';$('send').disabled=!done};
const go=n=>{S.at=Math.max(0,Math.min(items.length-1,n));$('big').hidden=true;keep();draw();$('top').scrollIntoView({block:'start'})};
const show=n=>{now=(n+pics.length)%pics.length;const m=pics[now];$('bigpic').src=m.src;$('bigpic').alt=m.alt;$('bigcap').textContent=m.alt};
const lines=()=>items.map(e=>{const v=S.a[e.id]||{};return [e.id,v.say||'no answer',(v.why||[]).join(', '),(v.text||'').replace(/\\s+/g,' ')].join(' | ')}).join('\\n');
document.addEventListener('click',e=>{const t=e.target,b=t.closest('button'),i=t.closest('.item');
 if(t.id==='bigpic'||b&&b.id==='close'){$('big').hidden=true;return}
 if(t.tagName==='IMG'&&i){pics=[...i.querySelectorAll('img')];show(pics.indexOf(t));$('big').style.top=(t.getBoundingClientRect().top-$('main').getBoundingClientRect().top)+'px';$('big').hidden=false;return}
 if(!b)return;
 if(b.id==='other')show(now+1);else if(b.id==='back')go(S.at-1);else if(b.id==='next')go(S.at+1);
 else if(b.id==='send'){$('out').value=lines();$('out').hidden=false;try{mf.sendToAgent&&mf.sendToAgent(lines())}catch{}}
 else if(i){const v=ans(i.id);if(b.dataset.v)v.say=b.dataset.v;else{v.why=v.why||[];const w=b.textContent;v.why=v.why.includes(w)?v.why.filter(x=>x!==w):[...v.why,w]}keep();draw()}});
document.addEventListener('input',e=>{const i=e.target.closest('.item');if(i){ans(i.id).text=e.target.value.slice(0,400);keep()}});draw();
"""
ROWS = (("whole", "ab", "Whole plant"), ("leaves", "cd", "Leaves"), ("bark", "ef", "Trunk"))


def part(key, spec, e, credits, folder):
    x, real = html.escape, "brief" not in e or "real" in spec
    figure = lambda name, alt, note="": f'<figure><img src="{folder}{name}.webp" alt="{x(note or alt)}"></figure>'
    rows = []
    for row, (a, b), title in ROWS:
        ours, beside = figure(key + a, "Ours"), ""
        if real:
            note = spec[row].get("note", "")
            beside = figure(key + b, "The real plant" + (f", {note}" if note else ""))
        elif row == "whole":
            beside = f"<blockquote>{x(e['brief'])}</blockquote>"
        upright = " up" if spec[row].get("aspect", 1) < 0.9 else ""
        rows.append(f'<div class="pair{upright}"><h3>{spec[row].get("title", title)}</h3>{ours}{beside}</div>')
    said = "; ".join(f'<a href="{x(c["page"])}">{t.lower()}: {x(c["author"] or "unknown")}, {x(c["licence"])}</a>' for r, _, t in ROWS if real for c in [credits[f"{key}-{r}"]])
    return f"""<section class="item" id="t{key}"><h2>{x(spec['name'])}, {e['age']} years</h2><div class="sci">{x(spec['latin'])}</div><p class="facts">{x(spec['facts'])}</p>
{''.join(rows)}
<div class="last">{figure(key + 's', 'Three specimens of ours; the figure is 1.75 m tall')}{figure(key + 'k', 'Its library card')}</div>
<div class="ask"></div><p class="cred">{'Photographs: ' + said if said else ''}</p></section>"""


def main():
    pairs, trees, credits = json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), json.load(open(sys.argv[3]))
    out, first, last = sys.argv[4], int(sys.argv[5]), int(sys.argv[6])
    src = sys.argv[7] if len(sys.argv) > 7 else ""
    folder = os.path.dirname(out)
    keys = [f"{n:02d}" for n in range(first, last + 1)]
    body = "".join(part(k, pairs[k], trees[int(k) - 1], credits, src) for k in keys)
    open(out, "w").write(f"""<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Trees {first} to {last} of {len(trees)}</title><style>{CSS}</style>
<main id="main"><h1 id="top">Trees {first} to {last} of {len(trees)}. Click a picture to see it large. What an AI said of them is not shown.</h1>{body}
<div class="row move"><button id="back">Back</button><span id="count"></span><button id="next">Next</button><button id="send">Send my answers</button></div><textarea id="out" rows="10" readonly hidden aria-label="Your answers"></textarea>
<div id="big" hidden><div class="row move"><span id="bigcap"></span><span><button id="other">Next picture</button> <button id="close">Close</button></span></div><img id="bigpic" alt=""></div></main>
<template id="ask">{ASK}</template><script>{JS}</script></html>""")
    size = sum(os.path.getsize(f"{folder}/{f}") for f in os.listdir(folder) if f[:2] in keys and f.endswith(".webp"))
    print(out, f"{size / 1e6:.2f} MB of pictures, {size * 4 / 3 / 1048576:.2f} MiB as base64")


if __name__ == "__main__":
    main()
