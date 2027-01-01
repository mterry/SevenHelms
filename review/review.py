#!/usr/bin/env python3
"""Puts each change in front of the person who decides. See review/README.md.

review.py check BASE HEAD [PULL]      every pull request between BASE and HEAD is explained, and every test it names exists
review.py make  BASE HEAD OUT MORE    play the changes before and after, run the tests, and write the page into OUT. MORE is a folder with
                            first-song.json and language.json, and words.json, which stays out of the repository
review.py approve BASE HEAD           write down that the person approved exactly this
review.py gate  BASE HEAD             refuse unless exactly this was approved
"""
import sys,os,re,json,glob,subprocess,hashlib,tempfile,datetime,html
from concurrent.futures import ThreadPoolExecutor
HERE=os.path.dirname(os.path.abspath(__file__)); ROOT=os.path.dirname(HERE); APPROVED='review/approved.json'; BUILDS=tempfile.gettempdir()+'/review-builds'
OWN={k:v for k,v in os.environ.items() if k!='CARGO_TARGET_DIR'}      # each version builds in its own folder. Sharing one makes cargo run a test against another version's engine
def run(*a,cwd=ROOT,**k): return subprocess.run(a,cwd=cwd,check=True,text=True,stdout=subprocess.PIPE,**k).stdout.strip()
def load(p): return json.load(open(os.path.join(HERE,p)))
def changes(): return [dict(json.load(open(f)),id=os.path.basename(f)[:-5]) for f in sorted(glob.glob(HERE+'/changes/*.json'))]
def tree(head):
    """What was approved is the files themselves, so any later edit asks again. Only the approval is left out."""
    return hashlib.sha256('\n'.join(l for l in run('git','ls-tree','-r',head).splitlines() if not l.endswith('\t'+APPROVED)).encode()).hexdigest()
def merged(base,head):
    """The pull requests merged between the two, oldest first: number -> (commit before, commit after)."""
    o={}
    for l in reversed(run('git','log','--first-parent','--format=%H %P|%s',f'{base}..{head}').splitlines()):
        ids,s=l.split('|',1); m=re.match(r'Merge pull request #(\d+)|.*\(#(\d+)\)$',s); ids=ids.split()
        if m: o[int(m[1] or m[2])]=(ids[1],ids[0])
        elif len(ids)==2: o[s]=(ids[1],ids[0])      # a commit that came without a pull request
    return o
def tests():
    src=''.join(open(f).read() for f in glob.glob(ROOT+'/engine/tests/*.rs')+glob.glob(ROOT+'/engine/src/*.rs'))
    return set(re.findall(r'#\[test\]\s*fn (\w+)',src))|set(re.findall(r'@test\s*def (\w+)',open(ROOT+'/engine/core/model/test_core.py').read()))|set(re.findall(r'^def (\w+)\(\):',open(ROOT+'/engine/core/model/test_core.py').read(),re.M))
def check(base,head,pull=None,approval=False):
    wrong=[]; P={p['id'] for p in load('principles.json')}; C=changes(); known=tests(); told={n for c in C for n in c['pulls']}
    want=[int(pull)] if pull else [n for n in merged(base,head) if not (isinstance(n,str) and n.startswith('Approve '))]
    wrong+=[f'{"pull request "+str(n) if isinstance(n,int) else "commit "+repr(n)} has no file in review/changes' for n in want if n not in told]
    for c in C:
        if not c['principles']: wrong.append(f'{c["id"]} names no principle')
        wrong+=[f'{c["id"]} names an unknown principle: {p}' for p in c['principles'] if p not in P]
        wrong+=[f'{c["id"]} names a test that does not exist: {t}' for t in c['tests'] if t not in known]
        if not c['scenes'] and not c['unsure']: wrong.append(f'{c["id"]} shows nothing to look at and does not say why')
    wrong+=[f'{p["id"]} names a test that does not exist: {t}' for p in load('principles.json')+load('architecture.json') for t in p['tests'] if t not in known]
    return wrong
def build(sha):
    """The playable page as it was at a commit, or None if there wasn't one."""
    d=f'{BUILDS}/{sha}'
    if os.path.exists(d+'/engine/web/dist/index.html'): return d+'/engine/web/dist'
    if not run('git','ls-tree',sha,'engine/web/build.sh'): return None
    run('sh','engine/web/build.sh',cwd=d,stderr=subprocess.DEVNULL,env=OWN); return d+'/engine/web/dist'
def results():
    """Every test, by name, and whether it passed just now."""
    a=lambda: subprocess.run(['cargo','test','--locked'],cwd=ROOT+'/engine',text=True,capture_output=True,env=OWN).stdout
    b=lambda: subprocess.run([sys.executable,'-B','test_core.py'],cwd=ROOT+'/engine/core/model',text=True,capture_output=True).stdout
    with ThreadPoolExecutor() as x: a,b=x.submit(a),x.submit(b); a,b=a.result(),b.result()
    o={n.split('::')[-1]:r=='ok' for n,r in re.findall(r'^test (\S+) \.\.\. (\w+)',a,re.M)}
    o.update({n:r=='pass' for r,n in re.findall(r'^(pass|FAIL) (\w+)',b,re.M)}); return o
def make(base,head,out,more):
    M=merged(base,head); C=[c for c in changes() if any(n in M for n in c['pulls'])]; os.makedirs(out,exist_ok=True)
    ends={c['id']:(M[min(n for n in c['pulls'] if n in M)][0],M[max(n for n in c['pulls'] if n in M)][1]) for c in C}
    shas=sorted({s for e in ends.values() for s in e})
    for s in shas:                              # one at a time: git locks the list of worktrees
        d=f'{BUILDS}/{s}'
        if not os.path.exists(d): run('git','worktree','add','--detach',d,s,stderr=subprocess.DEVNULL)
    with ThreadPoolExecutor(2) as x: dist=dict(zip(shas,x.map(build,shas)))
    def play(a):
        c,which,sha=a
        if not c['scenes'] or not dist[sha]: return None
        f=tempfile.NamedTemporaryFile('w',suffix='.json',delete=False); json.dump(c['scenes'],f); f.close()
        return json.loads(run('node',HERE+'/scenes.cjs',dist[sha],f.name,f'{out}/{c["id"]}-{which}'))
    jobs=[(c,w,ends[c['id']][i]) for c in C for i,w in enumerate(('before','now'))]
    with ThreadPoolExecutor(3) as x: played=list(x.map(play,jobs))
    ran=results(); pr=load('principles.json'); also=lambda n,d:json.load(open(f'{more}/{n}.json')) if os.path.exists(f'{more}/{n}.json') else d; said=also('words',{}); song=also('first-song',None); first=load('architecture.json'); lang=also('language',None)['choices']
    for p in pr: p['words']=said.get(p['id'],[])
    for i,c in enumerate(C): c.update(before=played[2*i],now=played[2*i+1],at=ends[c['id']][1][:12])
    for c in first: c['changes']=[x for x in c['changes'] if x in {y['id'] for y in C}]
    data=dict(tree=tree(head),architecture=first,language=lang,song=song,passed=sum(ran.values()),failed=[n for n,ok in ran.items() if not ok],changes=C,principles=pr,
              tests={t:ran.get(t) for x in C+pr+first+lang for t in x.get('tests',[])})
    page=open(HERE+'/page.html').read().replace('"DATA"',json.dumps(data,ensure_ascii=False).replace('<','\\u003c'))
    open(out+'/index.html','w').write(page); return data
if __name__=='__main__':
    a=sys.argv[1:]; do=a.pop(0) if a else ''
    if do=='check':
        w=check(*a); print('\n'.join(w) or 'every change is explained'); sys.exit(bool(w))
    elif do=='make':
        d=make(*a); print(f"{len(d['changes'])} changes, {d['passed']} tests passed, failed: {d['failed'] or 'none'}, tree {d['tree'][:12]}"); sys.exit(bool(d['failed']))
    elif do=='approve':
        json.dump(dict(tree=tree(a[1]),changes=[c['id'] for c in changes() if any(n in merged(*a) for n in c['pulls'])],on=str(datetime.date.today())),open(ROOT+'/'+APPROVED,'w'),indent=1); print('written to',APPROVED)
    elif do=='gate':
        w=check(*a); raw=subprocess.run(['git','show',a[1]+':'+APPROVED],cwd=ROOT,text=True,capture_output=True).stdout
        if not raw or json.loads(raw)['tree']!=tree(a[1]): w.append('nobody has approved exactly these files: make the review page and ask')
        print('\n'.join(w) or 'approved'); sys.exit(bool(w))
    else: sys.exit(__doc__)
