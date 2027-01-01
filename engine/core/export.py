"""Writes what the engine is built on and checked against, from the model in model/:
  core.cbor           the trees that read songs and rules, each written children first with repeats once
  ../tests/golden/*   what the model did, step for step, for the engine to match
Run it again after changing the model: python3 export.py"""
import hashlib,json,os,random,sys
HERE=os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0,HERE+'/model'); sys.dont_write_bytecode=True
import host,test_core
TESTS=list(test_core.T)
import test_links; TESTS+=test_links.T; import test_names; TESTS+=test_names.T; import test_lies; TESTS+=test_lies.T          # each of these starts the same list again
from host import *
def head(major,n):
    if n<24: return bytes([major<<5|n])
    for k,size in((24,1),(25,2),(26,4),(27,8)):
        if n<1<<8*size: return bytes([major<<5|k])+n.to_bytes(size,'big')
def cbor(x): return head(0,x) if isinstance(x,int) else head(4,len(x))+b''.join(map(cbor,x))
TREES=dict(sing=SING,rule=RULE,sing_calling=SING_CALLS,rule_calling=RULE_CALLS,keyof=KEYOF,ask=ASK)
def core(): open(HERE+'/core.cbor','wb').write(cbor([list(r) for r in lines(lst(list(TREES.values())))]))          # one list of six trees, so what they share is written once
# ---- recordings
class Book:
    def __init__(s): s.trees=[]; s.at={}; s.ops=[]; s.deep=0
    def tree(s,t):
        k=tuple(lines(t))
        if k not in s.at: s.at[k]=len(s.trees); s.trees.append([list(r) for r in k])
        return s.at[k]
    def state(s,w):
        return dict(calls=w.core[0] is SING_CALLS,free=w.free,guard=w.guard,next=w.next,words=[[n,s.tree(t)] for n,t in w.words.items()],
            things=[[i,t.at or 0,[t.q[k] for k in Q],t.song,[[s.tree(r),by,k,getattr(by,'aim',None) or 0] for r,by,k in t.rules],t.busy,list(t.joined),getattr(t,'owe',0),[s.tree(d) for d in t.did],[[s.tree(d),i] for d,i in t.borne],t.place,t.frm or 0,None if t.was is None else s.tree(t.was),None if t.sung is None else [[(Q+['me']).index(k),v] for k,v in t.sung] if isinstance(t.sung,list) else s.tree(t.sung),[[s.tree(d),i,k,o] for d,i,k,o in t.heard]] for i,t in sorted(w.t.items())])
B=Book()
def watch(name):
    real=getattr(World,name)
    def wrapped(w,*a):
        if B.deep: return real(w,*a)
        B.deep+=1; before=B.state(w); st=w.steps
        if name=='sing': w.felt=None          # a song that fizzles leaves what was felt before it
        try: r=real(w,*a)
        finally: B.deep-=1
        if len(B.ops)<LIMIT[0]: B.ops.append(dict(op=name,args=list(a),before=before,after=B.state(w),result=r,felt=getattr(w,'felt',None) if name=='sing' else None,why=w.why if name in('sing','law') else '',steps=w.steps-st))
        return r
    setattr(World,name,wrapped)
LIMIT=[10**9]
def songs(R):
    X=['lo','le','le lom mu','leal','peal','leip','lial','lep','lem','mo','mom','ma','po','to','pe','te','pi','me','ma la','peal la','le pa ta','pe pa mo','lo pe pa ta mu','le lom mu pe pa pa mu','mo pe pa ta mu','pe ma mu','leal li peal','me ti mu','mep']
    def piece(d): 
        k=R.random()
        if d==0 or k<.72: return R.choice(X)
        if k<.8: return piece(d-1)+' la'
        return f"{piece(d-1)} {piece(d-1)} {R.choice(['mu','mu','pu','lu','tu','li'])}"
    k=R.random(); act=lambda:f"{piece(1)} {piece(1)} {R.choice(['mu','pu','lu','tu'])}"
    if k<.6: return act()
    if k<.8: return f"pi {act()} mu {act()} mu"+R.choice([' mi mu','',''])
    if k<.9: return f"{R.choice(['leal','le lom mu','lo'])} pi {act()} mu {act()} mu mu"
    if k<.93: return R.choice(['le le mu lel mep mu mu','leal leip mu leum mep mu mu','peal ma lu puem mep mu mu','lo le lom mu lu','le lom mu le ma mu pu','lel','leum','leal','leip','ma la lel pu','ma la leum pu','ma la leal pi mu pu','le lom mu pi mu','le lom mu pi la mu','le lom mu lel pu',f'le lom mu {test_lies.D} mi mu pu',f'le lom mu {test_lies.D} la mi mu pu','lo to mu','lo to mu','le lom mu lel mi mu pu','le lom mu lel la mi mu pu','le lom mu leum mi mu pu','lo lel mi mu to mu pu','lo lel la mi mu to mu pu','le lom mu lel mi mu to mu pu',f'le lom mu {test_core.HIT} mu',test_core.HIT+' mi to mu mu',test_core.HIT+' mi te mu mu','lo pe pa te mu le lom mu pe pa te mu pu'])
    return R.choice(['mo mom mu','mo mom la mu','ma la mom pu','lo mom pu','peal leal pu. leal peal pu','ma la mom pu','ma la mom pu','le lom mu me la pu',test_core.RUB(test_core.CURSE),test_core.ETCH(test_core.CURSE),'le lom mu peal tu','lo le lom mu peal tu lu',test_core.SHOW(test_core.FIRED),f'ma {test_core.SEEN(test_core.FIRED)} pu',f'lo {test_core.SEEN(test_core.CURSE)} pu',test_core.SHOW(test_core.CURSE),'lo pi to ma to mu pu mu me la mu mu',f'lo pi to {test_core.SEEN(test_core.FIRED)} pu mu to po le pa pa mu lu mu mu','le leal mu pi la mu leit mep mu mu','leit lo mu','lo pu','me la','x',''])
def wild(n,seed):
    """Random songs in random rooms: most of them nonsense, because that is what an engine has to survive."""
    R=random.Random(seed); odd={}
    while n>0:
        w=World(R.random()<.3); r=w.place(R.choice([0,50,4000])); w.guard=R.random()<.3
        if R.random()<.5: w.join(r,w.place(100))
        for l in R.sample([test_core.BURN,test_core.FADE,test_core.DIE1,test_core.DIE2,test_core.DIE3,test_core.REST,'pi lep mom pu mu me la mu mi mu','pi lep me lu mu me la mu mi mu',test_core.NOWAY,test_core.NOTE,test_core.MARK2,test_core.UNRUB,'pi ma ma mi mu lu mu po po ma ma mi mu lu mu pu mu mi mu',test_core.FROZEN,test_core.WITNESS,'pi lep ma to mu pu mu me la mu mi mu','pi ma mi pu mu me la mu mi mu','pi mo mi pu me la mu mu po po mo mi pu me la mu mu pu mu mi mu','pi ma la mu ma la ma pu mu mi mu',f'pi {test_lies.KNEW} mu po po {test_lies.KNEW} mu pu mu mi mu','pi peal la mu ma la peal pu mu mi mu',test_lies.LIAR,f'pi {test_lies.D} mu ma {test_lies.SAW} pu mu mi mu'],R.randrange(6)): w.law(r,l)
        who=[test_core.person(w,r,le=R.choice([1,3]),pe=R.choice([5,60,200])) for _ in range(2)]
        for _ in range(R.randrange(5)): w.add(r,le=R.choice([0,1,5]),pe=R.choice([0,0,9]),pi=R.choice([0,1]))
        for _ in range(8):
            me=R.choice(who); f=R.choice(w.near(w.scope(me)[0]) if R.random()<.95 else list(w.t))
            try: w.sing(me,f,songs(R))
            except Exception as e: odd[type(e).__name__]=odd.get(type(e).__name__,0)+1; break       # the model itself stumbles: nothing to match
            n-=1
            if R.random()<.4: w.turn(); n-=1
    return odd
def corners():
    """Small rooms for what random songs reach only now and then."""
    for song in('mom lo lu','me mom lu','lo mom lu'):              # broken through a doorway: the breaker's room hears it, and the place that was broken
        w=World(); r=w.place(4000); q=w.place(100); w.join(r,q); a=test_core.person(w,r)
        for p in(r,q): w.law(p,'pi lep me lu mu me la mu mi mu'); w.law(p,test_core.BURN)
        w.sing(a,q,song)
    WORDS='pi to mi pu mu me la mu'                                # the thing takes no more words
    for laws in((),(test_core.UNRUB,),('pi ma ma mi mu lu mu po po ma ma mi mu lu mu pu mu mi mu',),('pi ma mi pu mu me la mu mi mu',)):   # words go on and come off, for singers with little breath and much still to pay
        for pe in(3,12,20,30,200):
            for owe in(0,512,1000):
                w=World(); r=w.place(4000); a=test_core.person(w,r,pe=pe); b=test_core.person(w,r); x=w.add(r,le=3)
                for l in laws: w.law(r,l)
                w.sing(b,x,test_core.ETCH(WORDS)); w.t[a].owe=owe
                w.sing(a,x,'le lom mu peal tu'); w.sing(a,x,test_core.RUB(WORDS)); w.sing(a,x,'le lom mu peal tu'); w.sing(a,a,'mo peal tu')
    for laws in((),(test_core.WITNESS,),('pi lep ma to mu pu mu me la mu mi mu',)):          # facts shown by singers with little breath and much still to pay
        for pe in(3,12,20,30,60,200):
            for owe in(0,512,1000):
                w=World(); r=w.place(4000); a=test_core.person(w,r,pe=pe); b=test_core.person(w,r); c=test_core.person(w,r); w.law(r,test_core.BURN); w.add(r,pe=9)
                for l in laws: w.law(r,l)
                w.t[a].did.append(assemble(test_core.FIRED)); w.sing(b,b,f'lo pi to {test_core.SEEN(test_core.FIRED)} pu mu to po le pa pa mu lu mu mu'); w.t[a].owe=owe
                w.sing(a,b,test_core.SHOW(test_core.FIRED)); w.sing(a,a,f'ma {test_core.SEEN(test_core.FIRED)} pu'); w.sing(a,c,test_core.HIT)
def proof():
    """The First Song in runes, every line from an empty place, as the language's own proof sang it."""
    w=World(True); w.words={}
    for c in json.load(open(HERE+'/model/first_song.json'))['recording']:
        if c[0]=='place': assert w.place(c[1])==c[2]
        elif c[0]=='singer': i=w.add(c[1]['at'],le=c[1]['le'],pe=c[1]['pe'],te=c[1]['te'],song=True); assert i==c[2]; w.t[i].busy=False; w.t[i].sung=[('le',True),('me',True),('pe',True)]
        else: assert bool(w.sing(*c[1:4]))==c[4],c
def machine(n):
    R=random.Random(3); o=[]
    def t(d): k=R.random(); return L if d==0 or k<.25 else (t(d-1),) if k<.5 else (t(d-1),t(d-1))
    for _ in range(n):
        f,x,fuel=t(6),t(4),R.choice([0,3,50,400]); m=Machine(f,x,fuel); st=m.run(); o.append([B.tree(f),B.tree(x),fuel,m.steps,B.tree(m.now[1]) if st=='done' else None])
    return o
MADE={f:hashlib.sha256(open(f'{HERE}/model/{f}.py','rb').read()).hexdigest() for f in('machine','words','core','host')}          # so a recording of an older model is easy to spot
def save(name,**k): open(f'{HERE}/../tests/golden/{name}.json','w').write(json.dumps(dict(made_by=MADE,trees=B.trees,**k),separators=(',',':')))
if __name__=='__main__':
    os.makedirs(HERE+'/../tests/golden',exist_ok=True); core(); M=machine(1500); save('machine',runs=M); B.__init__()
    for n in('sing','law','turn','ask','price'): watch(n)
    for f in TESTS: LIMIT[0]=len(B.ops)+300; f()          # a test that sings thousands of random songs is heard for the first 300, and the wild ones below do the rest
    LIMIT[0]=10**9
    k=len(B.ops); save('scenarios',ops=B.ops); B.__init__(); odd=wild(int(sys.argv[1]) if len(sys.argv)>1 else 600,1); corners(); save('wild',ops=B.ops); w=len(B.ops); B.__init__(); proof(); save('first_song',ops=B.ops); print(k,'operations from the tests,',w,'wild ones,',len(B.ops),'lines of the First Song; the model stumbled on',odd)
