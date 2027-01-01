"""THE CORE, as trees. A song is data: a tree made of its runes and nothing else, so a word and its runes are the same tree.
One program, SING, reads a song and a view and answers with requests. RULE does the same for a song that waits. Both are trees and run on the tree machine.
Python here only builds those two trees; it is never asked what a song means."""
import sys; sys.dont_write_bytecode=True
sys.path.insert(0,__import__('os').path.dirname(__file__) if '__file__' in globals() else '.')
import words as _W
from words import A,fun,lam,ev,fork,tri,iff,un,fix,ME,EQ,nat,unnat,lst,unlst,L,K,Machine
def _memo(f):
    c={}
    def g(v,e):
        if not isinstance(e,_W.App): return f(v,e)
        k=(v,id(e))
        if k not in c: c[k]=(f(v,e),e)
        return c[k][0]
    return g
_W.lam=lam=_memo(_W.lam); _W.lamd=_memo(_W.lamd)
def iff(c,yes,no):
    """Only the branch that is chosen is ever given its names, so what isn't chosen costs nothing."""
    vs=sorted(_W.fv(yes)|_W.fv(no)); Y=ev(fun(' '.join(vs),yes)); N=ev(fun(' '.join(vs),no)); e=A(tri(Y,(L,N),L),c)
    return A(e,*vs) if vs else e
RUNES='ma la pa ta mo lo po to me le pe te mu lu pu tu mi li pi ti'.split()
# the smallest trees there are, used as names. A rune is a stem holding its consonant and vowel; a deed is a fork: which deed, and its two pieces
SMALL=[L,K,(K,),(L,L),(K,L),(L,K)]; TAG=dict(mu=SMALL[0],lu=SMALL[1],pu=SMALL[2],tu=SMALL[3],li=SMALL[4],la=SMALL[5],pa=((K,),),name=(K,K),share=(K,(K,)))
def node(tag,a,b=L): return (TAG[tag],(a,b))
R={r:((SMALL['mlpt'.index(r[0])],SMALL['aoeui'.index(r[1])]),) for r in RUNES}; RUNE_OF={v:r for r,v in R.items()}
OPS='take make least none move tie teach touch name refuse cant done join part mark efface mend as'.split(); OP={o:nat(i) for i,o in enumerate(OPS)}
n_=[0]
def new(k=1): n_[0]+=1; return [f'{c}{n_[0]}' for c in 'xyzuv'[:k]]
def let(e,f): v,=new(); return A(lam(v,f(v)),e)
FST=ev(tri(L,L,fun('q r','q'))); SND=ev(tri(L,L,fun('q r','r')))
def fst(e): return A(FST,e)
def snd(e): return A(SND,e)
def split(e,f): return f(fst(e),snd(e))
def shape(e,leaf,stem,forked): return A(tri(leaf,fun('_s',stem),fun('_p _q',forked)),e)
_rec={}
def known(c):
    """A tree that knows one tree by sight, and says yes or no."""
    if c not in _rec: _rec[c]=ev(tri(L,fun('_1',K),fun('_1 _2',K)) if c==L else tri(K,fun('_1',A(known(c[0]),'_1')),fun('_1 _2',K)) if len(c)==1 else tri(K,fun('_1',K),fun('_1 _2',iff(A(known(c[0]),'_1'),A(known(c[1]),'_2'),K))))
    return _rec[c]
ISLEAF=known(L); FST=ev(tri(L,L,fun('q r','q'))); SND=ev(tri(L,L,fun('q r','r')))
STEM=ev(tri(K,fun('_1',L),fun('_1 _2',K)))
SAME=fix(fun('a b',A(tri(fun('w b',A(ISLEAF,'b')),fun('m w b',A(tri(fun('m w',K),fun('n m w',ME('m','n')),fun('_1 _2 m w',K)),'b','m','w')),fun('p q w b',A(tri(fun('p q w',K),fun('_1 p q w',K),fun('r s p q w',iff(ME('p','r'),ME('q','s'),K))),'b','p','q','w'))),'a','w','b')))
def eq(a,b):
    if isinstance(b,tuple): return A(known(b),a)
    if isinstance(a,tuple): return A(known(a),b)
    return A(SAME,a,b)
def no(c): return iff(c,K,L)
def both(a,b): return iff(a,b,K)
def either(a,b): return iff(a,L,b)
def oneof(e,rs):
    c=eq(e,R[rs[-1]])
    for r in rs[-2::-1]: c=either(eq(e,R[r]),c)
    return c
def got(e,yes,none=L): return let(e,lambda t:iff(isleaf(t),none,yes(t)))
ISLEAF=ev(tri(L,fun('q',K),fun('q r',K)))
def isleaf(t): return A(ISLEAF,t)
def case(d,opts,other=L):
    e=other; o=dict(opts); rune=o.pop('rune',None)
    for t,h in reversed(list(o.items())): e=iff(eq(fst(d),TAG[t]),h(fst(snd(d)),snd(snd(d))),e)
    return iff(A(STEM,d),rune(d,d) if rune else other,e)
def oneof_tag(d): return eq(fst(d),TAG['mu'])
def req(o,x=L,q=L,n=L,y=L,r=L): return fork(OP[o],fork(x,fork(q,fork(n,fork(y,r)))))
def one(r): return fork(r,L)
APPEND=fix(fun('a b',iff(isleaf('a'),'b',un('h','t',fork('h',ME('t','b')),'a'))))
GE=fix(fun('a b',iff(isleaf('b'),L,iff(isleaf('a'),K,un('p','r',un('q','s',iff(eq('r','s'),iff(eq('p','q'),L,eq('p',K)),ME('r','s')),'b'),'a')))))
# thing = (id,((form,(breath,(rest,time))),(where,song)))     view = (names so far,(who,things))     who = (lo,(po,(to,(faced,(here,event)))))
def th(t,f): return split(t,lambda i,r:split(r,lambda am,s:split(s,lambda at,w:split(w,lambda so,mk:f(i,am,at,so)))))
def marks(t): return snd(snd(snd(snd(t))))
def ident(t): return split(t,lambda i,r:i)
AMT=ev(fun('q t',th('t',lambda i,am,at,so:split(am,lambda f,r:split(r,lambda p,s:split(s,lambda e,m:
    iff(eq('q',R['le']),f,iff(eq('q',R['pe']),p,iff(eq('q',R['te']),e,iff(eq('q',R['pi']),m,iff(eq(so,K),nat(1),L))))))))))) 
def path(p):
    e='v'
    for c in p: e=fst(e) if c=='f' else snd(e)
    return ev(lam('v',e))
GET={k:path(p) for k,p in dict(b='f',w='sf',ts='ss',lo='sff',po='sfsf',to='sfssf',faced='sfsssf',here='sfssssf',e='sfsssss').items()}
class V_(dict):
    def __init__(s,v): s.v=v
    def __missing__(s,k): return A(GET[k],s.v)
def who(v,f): return f(V_(v))
BYID=fix(fun('i ts',iff(isleaf('ts'),L,un('h','t',iff(eq(ident('h'),'i'),'h',ME('i','t')),'ts'))))
FIRST=fix(fun('f ts',iff(isleaf('ts'),L,un('h','t',iff(A('f','h'),'h',ME('f','t')),'ts'))))
WHOSE=['lo','po','to']; Q3=['le','pe','te','pi']
# is this an amount: two breath, all my breath, enough breath, the singer's breath
AMOUNT=ev(lam('d',case('d',dict(pa=lambda a,b:L,mu=lambda a,b:both(oneof(a,Q3),oneof(b,WHOSE+['ma','ta']))),K)))
# is this a quality of the thing itself, rather than another thing that it holds or touches
# a deed with a refusal: it was tried, and refused
REFUSE=node('la',R['me'])
def tried(a,b): return iff(eq(b,REFUSE),either(eq(fst(a),TAG['pu']),eq(fst(a),TAG['lu'])),K)
def is_when(d,f,other): return case(d,dict(mu=lambda a,b:case(a,dict(mu=lambda p,c:iff(eq(p,R['pi']),f(c,b),other)),other)),other)
# a deed, or words, with a watcher: it was seen, read, or shown. Never the same memory as having done it
def seen(a,b): return iff(eq(b,R['to']),either(eq(a,R['ma']),either(eq(fst(a),TAG['pu']),either(eq(fst(a),TAG['lu']),either(case(a,dict(mu=lambda p,q:eq(q,R['mi']),la=lambda z,_y:case(z,dict(mu=lambda p,q:eq(q,R['mi'])),K)),K),is_when(a,lambda _c,_t:L,K))))),K)
def deedish(a): return either(eq(fst(a),TAG['pu']),eq(fst(a),TAG['lu']))
def told(a,b): return iff(eq(b,R['mi']),is_when(a,lambda _c,_t:K,L),K)      # words said: this happened, this never did, or this is so
def words_of(b,yes,lost,other): return case(b,dict(mu=lambda p,q:iff(told(p,q),yes(p),iff(eq(q,R['to']),case(p,dict(la=lambda z,_y:case(z,dict(mu=lambda m,n:iff(told(m,n),lost(m,K),other)),other)),other),other)),la=lambda z,_y:case(z,dict(mu=lambda p,q:iff(told(p,q),lost(p,L),other)),other)),other)
QUAL=fix(lam('d',case('d',dict(pu=lambda a,b:L,lu=lambda a,b:L,rune=lambda a,b:oneof('d',['le','pe','te','pi','me','ti']),pa=lambda a,b:oneof(a,['le','pe','te','pi','me']),la=lambda a,b:either(either(oneof(a,WHOSE),ME(a)),case(a,dict(mu=told),K)),mu=lambda a,b:iff(either(told(a,b),either(tried(a,b),seen(a,b))),L,either(both(eq(a,R['me']),ME(b)),A(AMOUNT,'d')))),K)))
ALL=node('mu',R['le'],R['ma']); BROKEN=node('la',ALL); PIECE=(K,K); NOTAS=(K,(K,K)); ORIGIN=fix(fun('s',iff(isleaf('s'),L,iff(eq(fst(fst('s')),PIECE),fork(snd(fst('s')),L),ME(snd('s'))))))
MOM=node('mu',R['mo'],R['mo']); BESIDE=fork(K,K); AWAY=fork(K,(K,)); PLACE=(K,); LOM=node('mu',R['lo'],R['mo']); LELOM=node('mu',R['le'],LOM); MEP=node('mu',R['me'],R['pe']); NOTHING=node('la',R['ma'])
def without(b): return both(eq(fst(b),TAG['la']),no(eq(fst(fst(snd(b))),TAG['li'])))      # without a thing. 'Neither form nor breath' is air, a thing
# which quality a piece is about
ABOUT=fix(lam('d',case('d',dict(rune=lambda a,b:'d',pa=lambda a,b:ME(a),la=lambda a,b:ME(a),mu=lambda a,b:ME(a)),L)))
HAS=fix(fun('d s',iff(isleaf('s'),K,iff(eq(fst('s'),'d'),L,ME('d',snd('s'))))))
MEMBER=fix(fun('q s',iff(isleaf('s'),K,iff(eq(fst('s'),'q'),L,ME('q',snd('s'))))))
# is the thing t what d says? What is said last wins: mud with breath has breath, though mud has none. s holds the qualities already spoken for
# what a phrase asks is worked out once, and then asked of each thing: so looking through a full space costs little more for each thing in it
def ask_(f): return lam('t',f('t'))
ALWAYS=ev(ask_(lambda t:L)); NEVER_=ev(ask_(lambda t:K))
def path_amt(k): return ask_(lambda t:split(t,lambda i,r:split(r,lambda am,_s:split(am,lambda f,r:f if k==0 else split(r,lambda p,s:p if k==1 else split(s,lambda e,m:e if k==2 else m))))))
AMT_OF=ev(lam('q',iff(eq('q',R['le']),ev(path_amt(0)),iff(eq('q',R['pe']),ev(path_amt(1)),iff(eq('q',R['te']),ev(path_amt(2)),iff(eq('q',R['pi']),ev(path_amt(3)),ev(ask_(lambda t:iff(eq(fst(snd(snd(snd(t)))),K),nat(1),L)))))))))
def _is(V,ME3):
    """d and s are known here, and t, the thing, is not yet."""
    d,s='d','s'; on=lambda f:ask_(f); marked=lambda e:let(e,lambda e:on(lambda t:A(HAS,e,marks(t))))
    someone=lambda d:iff(eq(d,R['lo']),V['lo'],iff(eq(d,R['po']),V['po'],iff(eq(d,R['to']),V['to'],iff(eq(d,R['mo']),V['here'],K))))
    def rune(a,b): return iff(oneof(d,['le','pe','te','pi','me']),iff(A(MEMBER,d,s),ALWAYS,let(A(AMT_OF,d),lambda g:on(lambda t:A(GE,A(g,t),nat(1))))),iff(eq(d,R['ma']),ALWAYS,let(someone(d),lambda i:on(lambda t:eq(ident(t),i)))))
    def pa(q,n): return iff(A(MEMBER,q,s),ALWAYS,let(A(AMT_OF,q),lambda g:let(n,lambda m:on(lambda t:A(GE,A(g,t),m)))))
    def la(a,b): return iff(both(A(QUAL,d),A(MEMBER,A(ABOUT,a),s)),ALWAYS,let(ME3(a,L),lambda p:on(lambda t:no(A(p,t)))))
    def li(a,b): return let(ME3(a,s),lambda p:let(ME3(b,s),lambda q:on(lambda t:either(A(p,t),A(q,t)))))
    def came(a,b,t):                                    # a piece of b that a broke, as both were then
        return got(A(ORIGIN,marks(t)),lambda p:split(fst(p),lambda x,r:split(r,lambda y,c:let(fork(fst('v'),fork(fst(snd('v')),fork(x,c))),lambda v2:both(A(A('w','w',v2,b,L),x),A(A('w','w',v2,iff(eq(a,R['lo']),R['me'],a),L),y))))),K)
    def lu(a,b): return let(d,lambda e:let(a,lambda a:let(b,lambda b:on(lambda t:either(A(HAS,e,marks(t)),came(a,b,t))))))
    def amount_(a,b):
        whole=iff(eq(a,R['le']),on(lambda t:both(no(A(HAS,BROKEN,marks(t))),isleaf(A(ORIGIN,marks(t))))),ALWAYS)
        other=let(A(AMT_OF,a),lambda g:iff(eq(b,R['ta']),on(lambda t:A(GE,A(g,t),A(AMT,R['te'],t))),let(A(g,A(BYID,someone(b),V['ts'])),lambda n:on(lambda t:A(GE,A(g,t),n)))))
        return iff(eq(b,R['ma']),whole,other)
    def quality_(a,b): return let(ME3(b,s),lambda q:let(ME3(a,fork(A(ABOUT,b),s)),lambda p:on(lambda t:both(A(q,t),A(p,t)))))
    def holds(a,b,p):
        def inside(w_,q,ts): return on(lambda t:both(A(p,t),let(ident(t),lambda i:iff(isleaf(A(FIRST,lam('o',both(th('o',lambda _i,am,at,so:eq(at,i)),A(q,'o'))),ts)),w_,no(w_)))))
        return let(without(b),lambda w_:let(ME3(iff(w_,fst(snd(b)),b),L),lambda q:let(V['ts'],lambda ts:inside(w_,q,ts))))
    def with_(a,b): return let(ME3(a,s),lambda p:iff(is_when(b,lambda _c,_t:L,K),let(b,lambda b:on(lambda t:both(A(p,t),A(HAS,b,marks(t))))),iff(eq(b,LOM),let(V['faced'],lambda f:on(lambda t:both(eq(ident(t),f),A(p,t)))),iff(eq(b,R['mo']),p,holds(a,b,p)))))
    def mu(a,b): return iff(either(told(a,b),either(tried(a,b),seen(a,b))),marked(d),iff(eq(d,MOM),on(lambda t:th(t,lambda _i,am,at,so:eq(at,BESIDE))),iff(A(AMOUNT,d),amount_(a,b),iff(A(QUAL,b),quality_(a,b),with_(a,b)))))
    named=lambda p:iff(oneof_tag(d),let(fork(NOTAS,d),lambda e:on(lambda t:iff(A(HAS,e,marks(t)),K,A(p,t)))),p)
    return let(case(d,dict(rune=rune,pa=pa,la=la,pu=lambda a,b:marked(d),lu=lu,li=li,mu=mu),NEVER_),named)
IS_=fix(fun('v d s',who('v',lambda V:_is(V,lambda a,s:ME('v',a,s)))))
IS=ev(fun('v t d s',A(A(IS_,'v','d','s'),'t')))
NAMED=fix(fun('d b',iff(isleaf('b'),L,un('h','t',split('h',lambda n,i:iff(eq(n,'d'),fork(i,L),ME('d','t'))),'b'))))
HEAD=fix(lam('d',case('d',dict(rune=lambda a,b:'d',pa=lambda a,b:ME(a),la=lambda a,b:ME(a),mu=lambda a,b:ME(a),li=lambda a,b:ME(a)),L)))
# a place is where things are, and never one of them: it holds breath and has no form, but it isn't a fire
FITTING=ev(fun('v d',let(A(IS_,'v','d',L),lambda p:iff(oneof(A(HEAD,'d'),['mo','ma','lo','po','to']),p,ask_(lambda t:iff(eq(fst(snd(snd(snd(t)))),PLACE),K,A(p,t)))))))
FITS=ev(fun('v t d',A(A(FITTING,'v','d'),'t')))
# which thing does this piece speak of? Someone in the song, a thing already spoken of, what I face, or the first other thing here that fits
WHICH=ev(fun('v d',who('v',lambda V:
    iff(eq('d',R['lo']),A(BYID,V['lo'],V['ts']),iff(eq('d',R['po']),A(BYID,V['po'],V['ts']),iff(eq('d',R['to']),A(BYID,V['to'],V['ts']),iff(eq('d',R['mo']),A(BYID,V['here'],V['ts']),iff(eq('d',LELOM),A(BYID,V['faced'],V['ts']),
    let(A(NAMED,'d',V['b']),lambda n:iff(isleaf(n),let(A(FITTING,'v','d'),lambda p:let(oneof(A(HEAD,'d'),WHOSE),lambda any_:let(V['lo'],lambda l:let(V['to'],lambda o_:let(V['here'],lambda h:A(FIRST,lam('o',both(both(no(eq(fst(snd(snd('o'))),AWAY)),either(any_,let(ident('o'),lambda i:no(either(eq(i,l),either(eq(i,o_),eq(i,h))))))),A(p,'o'))),V['ts'])))))),split(n,lambda i,_n:A(BYID,i,V['ts'])))))))))))) 
CALLS=[False]     # does a song that speaks of a thing that isn't here call it?
KEYED=fork(K,K)
def find(v,d,f):
    if not CALLS[0]: return got(A(WHICH,v,d),f)
    F=lam('_t',f('_t'))
    return let(A(WHICH,v,d),lambda t:iff(isleaf(t),iff(both(no(A(STEM,d)),oneof(A(HEAD,d),['le','pe','me'])),
        got(fork(req('as',fork(KEYED,d),d),A(BECOME,fork(KEYED,d),d)),lambda b:got(f(fork(fork(KEYED,d),fork(fork(L,fork(L,fork(L,L))),fork(L,fork(L,L))))),lambda r:fork(req('make',L,d),A(APPEND,b,r)))),L),f(t)))
# what a thing must become for a description to be true of it
BECOME=fix(fun('i d',case('d',dict(
    rune=lambda a,b:iff(oneof('d',['le','pe','te','pi','me','ti']),one(req('least','i','d',nat(1))),iff(eq('d',R['mo']),iff(isleaf('i'),one(req('least','i','d',nat(1))),L),iff(either(eq('d',R['ma']),both(oneof('d',WHOSE),no(either(isleaf('i'),eq(fst('i'),fork(K,K)))))),L,one(req('cant'))))),
    pa=lambda q,n:one(req('least','i',q,n)),
    lu=lambda a,b:one(req('mark','i','d')),pu=lambda a,b:one(req('mark','i','d')),
    la=lambda a,b:case(a,dict(rune=lambda x,y:one(req('none','i',a)),li=lambda x,y:A(APPEND,ME('i',fork(TAG['la'],fork(x,L))),ME('i',fork(TAG['la'],fork(y,L))))),one(req('cant'))),
    mu=lambda a,b:iff(either(told(a,b),either(tried(a,b),seen(a,b))),one(req('mark','i','d')),iff(eq('d',MOM),one(req('join','i')),iff(A(AMOUNT,'d'),iff(eq('d',ALL),one(req('mend','i')),one(req('cant'))),A(APPEND,ME('i',a),is_when(b,lambda x,y:one(req('teach','i',b)),iff(A(QUAL,b),ME('i',b),iff(without(b),L,fork(req('make','i'),fork(req('as',L,b),A(APPEND,ME(L,b),one(req('done'))))))))))))),one(req('cant')))))
def amount(v,q,t):                                   # (quality,number) of an amount
    return case(q,dict(pa=lambda a,n:fork(a,n),mu=lambda a,b:fork(a,iff(eq(b,R['ma']),A(AMT,a,t),iff(eq(b,R['ta']),A(AMT,R['te'],t),got(A(WHICH,v,b),lambda o:A(AMT,a,o)))))),fork(q,nat(1)))
def said(q): return either(eq(q,R['mi']),is_when(q,lambda _c,_t:L,K))      # are these words, or any words at all?
def warded(b): return fork(TAG['mu'],fork(fork(TAG['mu'],fork(R['pi'],fork(TAG['mu'],fork(R['to'],b)))),REFUSE))      # when this is touched by b, refuse
def DO_(self):
    def link(a,b):
        return case(b,dict(mu=lambda s,m:both_(s,m,a,b)),plain(a,b))
    def both_(s,m,a,b): return iff(both(either(eq(m,MEP),eq(m,R['me'])),split(s,lambda t,_b:eq(t,TAG['name']))),one(req('name',s,a)),plain(a,b))
    def plain(a,b):
        return is_when('d',lambda c,then:iff(eq(c,R['pe']),self('v',then),who('v',lambda V:one(req('teach',V['faced'],'d')))),
            iff(either(eq(fst(b),TAG['pu']),either(eq(fst(b),TAG['lu']),eq(fst(b),TAG['tu']))),self('v',b),
            iff(eq(b,R['mi']),who('v',lambda V:one(req('teach',V['here'],a))),
            iff(both(eq(a,R['mo']),no(A(QUAL,b))),iff(without(b),find('v',fst(snd(b)),lambda o:one(req('part',ident(o)))),find('v',b,lambda o:one(req('join',ident(o))))),
            iff(eq(b,MOM),find('v',b,lambda o:find('v',a,lambda t:one(req('tie',ident(t),L,L,ident(o))))),
            iff(either(eq(b,R['mo']),eq(b,LOM)),find('v',a,lambda t:who('v',lambda V:one(req('tie',ident(t),L,L,V['here'])))),
            find('v',a,lambda t:is_when(b,lambda c,then:one(req('teach',ident(t),b)),
                iff(A(QUAL,b),A(BECOME,ident(t),b),find('v',b,lambda o:one(req('touch',ident(t),L,L,ident(o)))))))))))))
    def cut(a,b):
        whole=lambda _a=None,_b=None:find('v',a,lambda s:find('v',b,lambda t:one(req('take',ident(t),R['le'],nat(1),ident(s)))))
        off=lambda x,q:find('v',a,lambda s:find('v',x,lambda t:one(req('efface',ident(t),q,L,ident(s)))))      # the same words that were etched, and only those, come off
        return case(b,dict(mu=lambda x,q:iff(A(AMOUNT,q),find('v',a,lambda s:find('v',x,lambda t:split(amount('v',q,t),lambda k,n:one(req('take',ident(t),k,n,ident(s)))))),is_when(q,lambda _c,_t:off(x,q),whole())),tu=lambda x,q:off(x,warded(q))),whole())
    def change(a,b):
        turn=lambda:find('v',a,lambda t:iff(A(QUAL,b),A(BECOME,ident(t),b),fork(req('as',ident(t),b),A(BECOME,ident(t),b))))
        def pair(x,p,y,q):
            return iff(both(A(AMOUNT,p),A(AMOUNT,q)),find('v',x,lambda s:find('v',y,lambda t:split(amount('v',p,s),lambda k,n:split(amount('v',q,s),lambda k2,_n:one(req('move',ident(s),k,n,ident(t),k2)))))),
                iff(both(eq(x,y),both(oneof(x,WHOSE),no(A(QUAL,q)))),find('v',x,lambda s:find('v',q,lambda t:one(req('tie',ident(s),L,L,ident(t))))),turn()))
        return iff(both(eq(a,R['ma']),case(b,dict(mu=seen),K)),who('v',lambda V:one(req('mark',V['here'],b,nat(1)))),iff(eq(a,NOTHING),fork(req('make',L,L,L,K),fork(req('as',L,b),A(BECOME,L,b))),iff(eq(b,MOM),find('v',b,lambda o:find('v',a,lambda t:one(req('tie',ident(t),L,L,ident(o))))),case(a,dict(mu=lambda x,p:case(b,dict(mu=lambda y,q:pair(x,p,y,q)),turn())),turn()))))
    def hold(a,b): return find('v',a,lambda t:one(req('teach',ident(t),warded(b))))
    return case('d',dict(mu=link,lu=cut,pu=change,tu=hold,li=lambda a,b:got(self('v',a),lambda r:r,self('v',b)),la=lambda a,b:iff(eq('d',REFUSE),one(req('refuse')),L),pa=lambda a,n:A(TIMES,n,self('v',a))))
TIMES=fix(fun('n r',iff(isleaf('n'),L,let(ME(snd('n'),'r'),lambda h:A(APPEND,h,iff(eq(fst('n'),K),A(APPEND,h,'r'),h))))))
HOLDS=fix(fun('v d',case('d',dict(la=lambda a,b:no(ME('v',a)),li=lambda a,b:either(ME('v',a),ME('v',b)),mu=lambda a,b:got(A(WHICH,'v',a),lambda t:A(IS,'v',t,fork(TAG['mu'],fork(R['ma'],b)),L),K)),K)))
def build(calls):
    CALLS[0]=calls; DO=fix(fun('v d',DO_(lambda v,d:ME(v,d))))
    THEN=fix(fun('v d',is_when('d',lambda c,then:iff(A(HOLDS,'v',c),ME('v',then),L),A(DO,'v','d'))))
    return ev(fun('s v',A(DO,'v','s'))),THEN
# what happened = (kind,(x,y)): 0 time passed over x, y says if it was still; 1 x was touched by y; 2 x is not as it was, y is how it was, or nothing if it is new; 3 y was broken by x; 6 x goes to y; 8 x broke words on a thing, y is (the thing, the words); 9 x took words, y is the words; 10 x was shown y, a deed or words
def matches(self):
    def link(a,b):
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda x,y:got(A(BYID,x,V['ts']),lambda X:iff(A(FITS,'v',X,a),
            let(fork(fork(a,x),L),lambda bound:
              iff(eq(b,R['pi']),iff(eq(kind,nat(0)),bound,L),iff(eq(b,R['ti']),iff(both(eq(kind,nat(0)),eq(y,L)),bound,L),
              iff(A(QUAL,b),iff(both(both(eq(kind,nat(2)),A(IS,'v',X,b,L)),no(both(no(isleaf(y)),both(A(IS,'v',y,a,L),A(IS,'v',y,b,L))))),bound,L),
              iff(eq(kind,nat(1)),got(A(BYID,y,V['ts']),lambda Y:iff(A(FITS,'v',Y,b),fork(fork(b,y),bound),L)),L))))),L)))))
    def cut(a,b,k=3):
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda x,y:iff(eq(kind,nat(k)),got(A(BYID,x,V['ts']),lambda X:got(A(BYID,y,V['ts']),lambda Y:iff(both(A(FITS,'v',X,a),A(FITS,'v',Y,b)),fork(fork(a,x),fork(fork(b,y),L)),L))),L))))
    def rubbed(a,p,q):                                  # a broke those words, or any words, on p
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda x,y:iff(eq(kind,nat(8)),split(y,lambda o,w:iff(either(eq(q,R['mi']),eq(q,w)),got(A(BYID,x,V['ts']),lambda X:got(A(BYID,o,V['ts']),lambda Y:iff(both(A(FITS,'v',X,a),A(FITS,'v',Y,p)),fork(fork(a,x),fork(fork(p,o),L)),L))),L)),L))))
    def etched(a,q):                                    # a took those words, or any words
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda x,w:iff(eq(kind,nat(9)),iff(either(eq(q,R['mi']),eq(q,w)),got(A(BYID,x,V['ts']),lambda X:iff(A(FITS,'v',X,a),fork(fork(a,x),L),L)),L),L))))
    def moved(a,b): return got(cut(a,b,6),lambda r:r,become(a,b))
    def shown(a,p):                                     # a was shown that, or anything
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda x,d:iff(eq(kind,nat(10)),iff(either(eq(p,R['ma']),eq(p,d)),got(A(BYID,x,V['ts']),lambda X:iff(A(FITS,'v',X,a),fork(fork(a,x),L),L)),L),L))))
    def become(a,b):                                    # it was a and not b, and now it is b
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda x,y:iff(eq(kind,nat(2)),got(A(BYID,x,V['ts']),lambda X:
            iff(both(either(A(IS,'v',X,b,L),both(eq(b,R['mo']),th(X,lambda _i,am,at,so:both(eq(so,PLACE),no(eq(at,BESIDE)))))),iff(isleaf(y),eq(a,NOTHING),both(A(IS,'v',y,a,L),no(A(IS,'v',y,b,L))))),fork(fork(a,x),fork(fork(b,x),L)),L)),L))))
    def gave(x,p,y,q):                                  # x gave y that much, or more
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda i,g:split(g,lambda j,n:iff(both(eq(kind,nat(12)),case(p,dict(pa=lambda k,m:A(GE,n,m)),L)),got(A(BYID,i,V['ts']),lambda X:got(A(BYID,j,V['ts']),lambda Y:iff(both(A(FITS,'v',X,x),A(FITS,'v',Y,y)),fork(fork(x,i),fork(fork(y,j),L)),L))),L)))))
    def moves(a,b,yes,other): return case(a,dict(mu=lambda x,p:case(b,dict(mu=lambda y,q:iff(both(A(AMOUNT,p),A(AMOUNT,q)),yes(x,p,y,q),other)),other)),other)
    def heard(a,p,k,knew=L):                            # a was told that, or (14) learnt that what it was told isn't so, and the teller had known
        return who('v',lambda V:split(V['e'],lambda kind,r:split(r,lambda x,y:iff(eq(kind,nat(k)),split(y,lambda d,f:iff(both(either(eq(p,R['ma']),eq(p,d)),either(eq(knew,L),eq(f,K))),got(A(BYID,x,V['ts']),lambda X:iff(A(FITS,'v',X,a),fork(fork(a,x),L),L)),L)),L))))
    def refused(a):                                       # the same question, asked of what was refused
        return who('v',lambda V:split(V['e'],lambda kind,r:iff(eq(kind,nat(7)),self(fork(V['b'],fork(fork(V['lo'],fork(V['po'],fork(V['to'],fork(V['faced'],fork(V['here'],snd(r)))))),V['ts'])),a),L)))
    def missing(a):                                       # something was called for, and there is none
        return who('v',lambda V:split(V['e'],lambda kind,r:iff(eq(kind,nat(11)),got(A(BYID,fst(r),V['ts']),lambda X:iff(A(FITS,'v',X,a),fork(fork(a,fst(r)),L),L)),L)))
    return case('d',dict(la=lambda a,b:missing(a),mu=lambda a,b:iff(tried(a,b),refused(a),link(a,b)),lu=lambda a,b:case(b,dict(mu=lambda p,q:iff(said(q),rubbed(a,p,q),cut(a,b))),cut(a,b)),pu=lambda a,b:words_of(b,lambda p:heard(a,p,13),lambda p,f:heard(a,p,14,f),iff(said(b),etched(a,b),moves(a,b,gave,case(b,dict(mu=lambda p,q:iff(seen(p,q),shown(a,p),moved(a,b))),moved(a,b))))),li=lambda a,b:got(self('v',a),lambda r:r,self('v',b))))
MATCH=fix(fun('v d',matches(lambda v,d:ME(v,d))))
KEY=fix(lam('d',case('d',dict(la=lambda a,b:nat(11),lu=lambda a,b:case(b,dict(mu=lambda p,q:iff(said(q),nat(8),nat(3))),nat(3)),pu=lambda a,b:words_of(b,lambda p:nat(13),lambda p,f:nat(14),iff(said(b),nat(9),case(b,dict(mu=lambda p,q:iff(seen(p,q),nat(10),case(a,dict(mu=lambda x,y:iff(both(A(AMOUNT,y),A(AMOUNT,q)),nat(12),nat(6))),nat(6)))),nat(6)))),li=lambda a,b:nat(4),mu=lambda a,b:iff(tried(a,b),nat(7),iff(oneof(b,['pi','ti']),nat(5),iff(A(QUAL,b),nat(2),nat(1))))),nat(4))))   # what kind of happening a rule waits for, worked out once when it is taught. 5 is time, 4 is anything
KEYOF=ev(lam('d',is_when('d',lambda c,then:A(KEY,c),nat(4))))
def rule(THEN): return ev(fun('s v',is_when('s',lambda c,then:got(A(MATCH,'v',c),lambda b:split('v',lambda _b,r:A(THEN,fork(b,r),then))),L)))
(SING,THEN),(SING_CALLS,THEN_CALLS)=build(False),build(True); RULE,RULE_CALLS=rule(THEN),rule(THEN_CALLS)
ASK=ev(fun('d v',A(IS,'v',A(BYID,A(GET['faced'],'v'),A(GET['ts'],'v')),'d',L)))
def lines(t):
    """The tree written children first, each repeated part once: a list of (a,b) line numbers. One tree has exactly one such list."""
    out=[]; at={}; num={}; st=[(t,0)]
    while st:
        x,done=st.pop()
        if id(x) in num: continue
        if done:
            key=tuple(num[id(c)] for c in x)
            if key not in at: at[key]=len(out); out.append(key)
            num[id(x)]=at[key]
        else: st.append((x,1)); st.extend((c,0) for c in reversed(x))
    return out
def size(t): return len(lines(t))
if __name__=='__main__': print('SING',size(SING),'RULE',size(RULE),'both together',size((SING,RULE)),'different branches')
