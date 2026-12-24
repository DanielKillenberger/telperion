"""Start and hand-made families from git: a dossier's base with the rows of one commit laid over it."""
import json,os,subprocess
P='.flow/evidence/the-library-opens-with-over-two-hundred-species/changes.json'
R=os.environ['BASES']+'/s_%s.json'  # the ten species' bases, which are not in the repository
def rows(commit,i): return json.loads(subprocess.run(['git','show',f'{commit}:{P}'],capture_output=True,text=True,check=True).stdout)[i]
def lay(o,b):
    for k,v in b.items():
        if isinstance(v,dict) and isinstance(o.get(k),dict): lay(o[k],v)
        elif k not in o: o[k]=v
def prune(o,b,p=''):
    # rows this engine no longer knows; it refuses them by name, as rows no grown tree reads
    gone=[]
    for k in list(o):
        if k not in b: gone.append((p+'/'+k,o.pop(k)))
        elif isinstance(o[k],dict) and isinstance(b[k],dict): gone+=prune(o[k],b[k],p+'/'+k)
    return gone
def whole(o,b):
    for k,v in o.items():
        if isinstance(v,dict): whole(v,b[k])
        elif isinstance(v,float) and type(b[k]) is int and v==int(v): o[k]=int(v)
def make(name,i,commit,age,base):
    f=json.load(open(R%i.zfill(3)))
    for p,v in rows(commit,i).items():
        *g,k=p.strip('/').split('/'); o=f
        for a in g:o=o.setdefault(a,{})
        o[k]=v
    print(name,'not in this engine:',prune(f,base)); whole(f,base); lay(f,base); f['age']=float(age)
    json.dump(f,open(name+'.json','w'))
if __name__=='__main__':
    base=json.load(open('root/.tune/base/iter/0/family.json'))
    for a in (('rubber-start','196','79caab7a0',52),('rubber-hand','196','017a75e8b',52),('gum-start','71','79caab7a0',150),('gum-hand','71','53e0df772',150),('teak-start','185','79caab7a0',60),('teak-hand','185','c02b783fc',60),
              ('teak-hand-1507','185','a31f33900',60),('hawthorn-start','22','79caab7a0',200),('hawthorn-hand','22','3eedd480b',200)):
        make(*a,base)
