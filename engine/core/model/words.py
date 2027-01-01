"""The world's built-in words as trees, the assembler (words to tree) and the inspector (tree to words).
Terms: a string is a variable, a tuple is a tree, App(x,y) is an application. Compiled as in the throne room test."""
import sys; sys.setrecursionlimit(1000000)
from machine import Machine,L,K,write
I=((K,),K)
class App:
    __slots__=('f','x','vs','ww')
    def __init__(s,f,x):
        s.f,s.x=f,x; s.vs=fv(f)|fv(x); s.ww=(f=='w' and x=='w') or any(isinstance(c,App) and c.ww for c in(f,x))
def fv(e): return frozenset([e]) if isinstance(e,str) else e.vs if isinstance(e,App) else frozenset()
def A(f,*xs):
    for x in xs: f=App(f,x)
    return f
def k(e): return A(K,e) if not isinstance(e,tuple) else (L,e)
def lam(v,e):
    if e==v and isinstance(e,str): return I
    if not isinstance(e,App): return k(e)
    f,x=e.f,e.x
    fw=isinstance(f,App) and f.ww; xw=isinstance(x,App) and x.ww
    if x==v and v not in fv(f) and not fw: return f
    if v not in e.vs and not e.ww: return A(K,e)
    return A(L,A(L,lam(v,f)),lam(v,x))
def fun(vs,e):
    for v in reversed(vs.split()): e=lam(v,e)
    return e
def ap(f,x,fuel=10**9):
    m=Machine(f,x,fuel); r=m.run(); assert r=='done',r; return m.now[1]
def ev(e): return ap(ev(e.f),ev(e.x)) if isinstance(e,App) else e
def lamd(v,e):                                       # the body waits until it is wanted
    if not fv(e): return A(K,ev(e))
    if e==v: return I
    if not isinstance(e,App): return k(e)
    return A(L,A(L,lamd(v,e.f)),lamd(v,e.x))
def fork(a,b): return A(L,a,b)
def tri(a,b,c): return A(L,A(L,a,b),c)
def iff(c,yes,no): return A(tri(lamd('_',yes),A(K,lamd('_',no)),L),c,L)
def un(x,y,body,e): return A(tri(L,(L,L),fun(x+' '+y,body)),e)
def fix(e): w=lam('w',e); return ev(A(w,w))
ME=lambda *a: A('w','w',*a)
def _eq():
    t,f=L,K; c1=k(f); c2=k(c1); sf=A('w','w'); lf=tri(t,c1,c2)
    st=lam('u',tri(f,lam('v',A(sf,'u','v')),c2))
    no=k(f); choose=tri(lam('z',A(sf,'v','q')),k(no),k(k(no)))
    fk=fun('u v',tri(f,c1,fun('p q',A(choose,A(sf,'u','p'),L))))
    return fix(tri(lf,st,fk))
EQ=_eq()
def nat(n):                                          # smallest digit first, no trailing "no": one spelling each
    return L if n==0 else (K if n&1 else L,nat(n>>1))
def unnat(t):
    n=0;b=0;last=1
    while t!=L:
        if len(t)!=2 or t[0] not in(L,K): return None
        last=len(t[0]); n|=last<<b; b+=1; t=t[1]
    return n if last else None
def lst(xs):
    t=L
    for x in reversed(xs): t=(x,t)
    return t
def unlst(t):
    o=[]
    while t!=L:
        if len(t)!=2: return None
        o.append(t[0]); t=t[1]
    return o
import os
WIDE=int(os.environ.get('WIDE','0'))
KIND={'pel':1,'lal':2,'lem':3,'lil':4,'re':5,'bone':6,'mark':7,'kem':8,'wel':9}
if WIDE:                                             # kinds named by their own spelling, 5 digits a letter
    A5='abcdefghijklmnopqrstuvwxyz'; KIND={w:sum((A5.index(c)+1)<<5*i for i,c in enumerate(w)) for w in KIND}
SET,BREAK,MAKE,LINK,RULE,MEND,LOOK,MOVE=range(8)
# view = (me,(faced,(about,things)))   thing = (handle,(kind,(pieces,(broken pieces,(ties,what it holds)))))
FIND=fix(lam('p',tri(L,L,fun('h t',iff(A('p','h'),'h',ME('p','t'))))))
MAP=fix(lam('f',tri(L,L,fun('h t',fork(A('f','h'),ME('f','t'))))))
APPEND=fix(fun('a b',A(tri(lam('_',"b"),L,fun('h t _',fork('h',ME('t','b')))),'a',L)))
KINDOF=ev(tri(L,L,fun('h r',un('k','ps','k','r'))))
ISK=ev(fun('want th',un('h','r',un('k','ps',A(EQ,'k','want'),'r'),'th')))
ISH=ev(fun('want th',un('h','r',A(EQ,'h','want'),'th')))
def of_view(b): return ev(lam('vw',un('s','r',un('f','r2',un('ab','ls',b,'r2'),'r'),'vw')))
def req(o,h,p,x): return fork(nat(o),fork(h,fork(p,x)))
def some(t,yes): return A(tri(L,L,fun('_1 _2',yes)),t)
def thing(t,b): return un('h','r',un('k','r3',un('ps','r4',un('bs','more',b,'r4'),'r3'),'r'),t)
def kind_noun(kt): return of_view(fork(A(FIND,A(ISK,kt),'ls'),kt))
NOUN={w:kind_noun(nat(KIND[w])) for w in('pel','lal','lem','lil','re','wel','kem')}
for w,v in(('ro','s'),('ra','f')): NOUN[w]=of_view(A(lam('t',fork('t',A(KINDOF,'t'))),A(FIND,A(ISH,v),'ls')))
def both(inner): return fun('a b vw',un('ta','ka',un('tb','kb',inner,A('b','vw')),A('a','vw')))
life=nat(KIND['re'])
KA=ev(both(some('ta',thing('tb',iff(A(EQ,'k',life),some('ps',fork(req(BREAK,'h','_1',L),L)),A(MAP,lam('p',req(BREAK,'h','p',L)),'ps'))))))
SA=ev(both(thing('ta',A(MAP,lam('p',req(SET,'h','p','kb')),'ps'))))
MA=ev(both(some('ta',fork(req(MAKE,L,L,'kb'),L))))
LINKS=both(thing('ta',un('h2','r2',fork(req(LINK,'h','h2',L),L),'tb')))
# ri leaves a rule on what the singer faces: x = (flags,(when,then)); flags = (hidden?,turns it lasts)
TE=ev(fun('a b vw',un('s','r',un('f','r2',fork(req(RULE,L,'f',fork((L,L),fork('a','b'))),L),'r'),'vw')))
PO=(K,(L,K)); TO=(K,(K,L))
flag=lambda i: A(MAP,lam('q',un('o','r',un('h','r2',un('p','x',un('fl','ab',fork('o',fork('h',fork('p',fork(un('hd','la',fork((K if i==0 else 'hd'),(nat(4) if i else 'la')),'fl'),'ab')))),'x'),'r2'),'r'),'q')),A('a','vw'))
PA=ev(fun('a b vw',iff(A(EQ,'b',(PO,)),flag(0),iff(A(EQ,'b',TO),flag(1),A(ev(LINKS),'a','b','vw')))))
TA=ev(both(thing('tb',some('bs',fork(req(MEND,'h','_1',L),L)))))
# mi: both songs, or neither if one of them has nothing to do
SE=ev(fun('a b vw',A(lam('x',A(lam('y',some('x',some('y',A(APPEND,'x','y')))),A('b','vw'))),A('a','vw'))))
# spelling of 2026-12-29 17:20; the python names keep the first spelling: KA break lu, SA change pu, MA make ru, PA link mu, TE when ri, TA mend ku, SE and mi
VERB=dict(lu=KA,pu=SA,ru=MA,mu=PA,ri=TE,ku=TA,mi=SE)
ATOM={'me':L,'le':PO,'pi':TO}                       # and la is a leaf: it wraps what it is given in a stem
# ---- assembler and inspector
def join(v,a,b):                                     # holds the three trees whole; works the join out when it is sung
    p=((k(v),),k(a)); q=((p,),k(b)); return ((q,),I)
def unjoin(t):
    try:
        ((q,),i)=t; ((p,),(e,b))=q; ((v0,),(e2,a))=p; (e3,v)=v0
        return (v,a,b) if i==I and e==e2==e3==L else None
    except (ValueError,TypeError): return None
HEAD=(K,((K,),(K,K)))                                # marks: a small list of names below the root
def mark(t,role,names): return ((k(t),),((K,),k(((HEAD,nat(role)),lst(names)))))
def signed(t):
    try: return t[1][0]==(K,) and t[1][1][1][0][0]==HEAD
    except (IndexError,TypeError): return False
def marks(t,seen=None):
    seen=set() if seen is None else seen
    if t in seen: return []
    seen.add(t)
    if len(t)==2 and len(t[0])==2 and t[0][0]==HEAD: return [(unnat(t[0][1]),t[1])]
    return [m for c in t for m in marks(c,seen)]
class Dictionary:
    def __init__(s): s.name={**NOUN,**ATOM,**VERB}; s.two=set(VERB); s.marks=0; s.tree={t:w for w,t in s.name.items()}
    def add(s,w,t): s.name[w]=t; s.tree[t]=w
    def assemble(s,line,eager=False):
        st=[]
        for w in line.split():
            if w=='la': st.append((st.pop(),))
            elif w in s.two:
                if len(st)<2: return None
                b=st.pop(); a=st.pop(); st.append(ap(ap(s.name[w],a),b) if eager else join(s.name[w],a,b))
            elif w in s.name: st.append(s.name[w])
            else: return None
        return st[0] if len(st)==1 else None
    def inspect(s,t):
        if t in s.tree: return s.tree[t]
        if signed(t): return s.inspect(t[0][0][1])
        j=unjoin(t)
        if j and j[0] in s.tree and s.tree[j[0]] in s.two:
            return ' '.join((s.inspect(j[1]),s.inspect(j[2]),s.tree[j[0]]))
        if len(t)==1: return s.inspect(t[0])+' la'
        return '?'
def swap(t,old,new,memo=None):                       # what an answer does to a song: one word for another
    memo={} if memo is None else memo
    if t==old: return new
    if t not in memo: memo[t]=tuple(swap(c,old,new,memo) for c in t)
    return memo[t]
if __name__=='__main__':
    D=Dictionary(); ns=[w for w in NOUN]; one=[f'{a} {b} {v}' for a in ns for b in ns for v in('lu','pu','ru','mu','ku')]
    lines=one+[f'{a} {b} ri' for a in one[::9] for b in one[::7]]+[f'{a} le la mu' for a in('ro pel lu lal ro lu ri','pel lal pu lem lil pu ri')]+['ro pel lu me la ri pi mu','pel lal pu lem lil pu mi','pel lal pu lem lil pu ri le la mu pi mu']
    ok=sum(D.inspect(D.assemble(x))==x for x in lines); print('words -> tree -> words, pieces kept whole:',ok,'of',len(lines))
    ok=sum(D.inspect(D.assemble(x,True))==x for x in lines[:400]); print('same, pieces worked together while building:',ok,'of',len(lines[:400]))
    def sub(t,seen=None):
        seen=set() if seen is None else seen
        if t not in seen:
            seen.add(t); [sub(c,seen) for c in t]
        return seen
    e=[x for x in one if x.split()[0]=='pel']; print('worked together, the word fire can still be found in the tree:',sum(NOUN['pel'] in sub(D.assemble(x,True)) for x in e),'of',len(e))
