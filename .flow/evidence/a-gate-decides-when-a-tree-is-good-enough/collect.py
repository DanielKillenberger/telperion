"""Takes the judges' last answers out of the transcripts of the session that started them, its helpers included.

  python3 -I collect.py <transcript.jsonl> <run dir>  -> <run dir>/answers/<label>.txt, <run dir>/times.json
A child's description is "qa <label>", a second run of the same label "qa <label>~2"; the last run counts."""
import glob, json, os, re, sys
B, OUT = sys.argv[1].removesuffix('.jsonl'), sys.argv[2]
MODEL = {'neon': 'gemini-4-neon', 'astra': 'gpt-6.3-astra', 'opus': 'claude-opus-5-6'}
kids, got = {}, {}
def walk(o):
    if isinstance(o, dict):
        d = o.get('delegationId') or o.get('id')
        if str(o.get('description', '')).startswith('qa ') and d and 'resolvedTarget' in o:
            kids[d] = {**kids.get(d, {}), **{k: v for k, v in o.items() if v}}
        if o.get('kind') == 'result' and 'delegationId' in o and 'body' in o:
            got.setdefault(o['delegationId'], {})[o['id']] = o
        for v in o.values(): walk(v)
    elif isinstance(o, list):
        for v in o: walk(v)
    elif isinstance(o, str) and ('"deliveries"' in o or '"resolvedTarget"' in o):
        try: walk(json.loads(o))
        except Exception: pass
for path in [B + '.jsonl'] + glob.glob(B + '/subagents/*.jsonl') + glob.glob(B + '/tool-results/*'):
    for l in open(path, errors='replace'):
        if 'deliver' in l or 'resolvedTarget' in l:
            try: walk(json.loads(l))
            except Exception: pass
os.makedirs(OUT + '/answers', exist_ok=True)
times, best = {}, {}
for d, k in kids.items():
    label, _, again = k['description'][3:].strip().partition('~')
    if d not in got: print('no answer yet', label, k.get('phase')); continue
    r = max(got[d].values(), key=lambda x: x['sequence'])
    seen = k['resolvedTarget'].get('observedModel') or k['resolvedTarget'].get('requestedModel')
    want = MODEL[label.split('.')[1]]
    if want not in str(seen): print('WRONG MODEL', label, seen); continue
    if r.get('bodyTruncated'): print('TRUNCATED', label, r['bodyArtifactId'])
    if label not in best or int(again or 1) > best[label][0]: best[label] = (int(again or 1), r['body'], k, r)
for label, (n, body, k, r) in best.items():
    open(f'{OUT}/answers/{label}.txt', 'w').write(body)
    times[label] = {'run': n, 'from': k.get('createdAt'), 'to': r['createdAt'], 'session': k.get('childSessionId'), 'started': k.get('child', {}).get('startedAt')}
json.dump(times, open(OUT + '/times.json', 'w'), indent=1)
print(len(kids), 'started', len(best), 'answered')
