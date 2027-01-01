"""What stands around the core: it keeps the things, hands a view to a run, checks the requests, applies all of them or none, and says what happened.
It knows amounts, places and who may move breath. It names no material, creature or law: those are songs."""
import re
from core import *
Q=['le','pe','te','pi']; QN={R[q]:q for q in Q+['me','ti','mo']}; UNIT=1024
WORDS=dict(mep='me pe mu',lep='le pe mu',piel='pi le mu',piep='pi pe mu',pial='pi le la mu',leal='le pi la mu pe la mu',mom='mo mo mu',peal='pe le la mu',lial='le pe li la',peil='pe le la mu le pe li la mu',
 leip='le pi mu pe la mu',lom='lo mo mu',lem='le me pe mu mu')
def lex(s):
    s=re.sub('[^a-z]','',s.lower()); r=re.findall('[mlpt][aoeui]{1,2}(?:[mlpt](?![aoeui]))?',s); assert ''.join(r)==s,s; return r
def spell(w): return node('name',lst([nat(ord(c)-96) for c in w]))
class Fizzle(Exception): pass
def assemble(song,words=None):
    """Postfix runes to one tree. A word is only its tree. A word just before 'mep mu mu' stands for its own spelling."""
    words=words if words is not None else {w:None for w in WORDS}; st=[]; t=lex(song); i=0
    while i<len(t):
        w=t[i]; i+=1
        if w in('mu','lu','pu','tu','li'):
            if len(st)<2: raise Fizzle('something is missing')
            b=st.pop(); a=st.pop(); st.append(node(w,a,b))
        elif w=='la':
            if not st: raise Fizzle('not what?')
            st.append(node('la',st.pop()))
        elif w=='pa':
            n=0; i-=1; start=i
            if t[i+1:i+2]==['ma'] and t[i+2:i+3]==['pa']:   # a share: more than so many parts in so many
                if not st or t[i+4:i+5]!=['pa'] or t[i+3] not in DIGIT or t[i+5:i+6]==[] or t[i+5] not in DIGIT: raise Fizzle('not a share')
                st.append(node('share',st.pop(),(nat(DIGIT[t[i+3]]),nat(DIGIT[t[i+5]])))); i+=6; continue
            while t[i:i+1]==['pa'] and t[i+1:i+2] and t[i+1] in DIGIT: n=n*19+DIGIT[t[i+1]]; i+=2
            if not st or i==start: raise Fizzle('not a number')
            st.append(node('pa',st.pop(),nat(n)))
        elif w in R: st.append(R[w])
        elif t[i:i+3] in(['mep','mu','mu'],['me','mu','mu']): st.append(spell(w))
        elif words.get(w) is not None: st.append(words[w])
        elif w in words: st.append(assemble(WORDS[w]))
        else: raise Fizzle('nobody has named '+w)
    if len(st)!=1: raise Fizzle('left over')
    return st[0]
DIGIT={r:i for i,r in enumerate(r for r in 'ma pa ta mo lo po to me le pe te mu lu pu tu mi li pi ti'.split())}
def run(f,x,fuel):
    m=Machine(f,x,fuel); return (m.now[1] if m.run()=='done' else None),m.steps
QS={R[k]:k for k in Q+['me']}
def says(d):
    """What a phrase says of the thing itself: each quality it names, and whether the thing has it. Said twice counts twice."""
    if d in QS: return [(QS[d],True)]
    if d in RUNE_OF or len(d)<2: return []
    g,(a,b)=d; no=lambda l:[(q,False) for q,_ in l]
    if g==TAG['pa']: return says(a)
    if g==TAG['la']: return no(says(a[1][0])+says(a[1][1])) if len(a)==2 and a[0]==TAG['li'] and {a[1][0],a[1][1]}<=set(QS) else no(says(a)) if a in QS else []
    if g!=TAG['mu']: return []
    l=says(a); m=says(b) if quality(b) else []
    return l+m                                          # what was said first isn't forgotten: ice is water that lasts, and water again when its time is taken
def quality(d):
    if d in QS: return True
    if d in RUNE_OF or len(d)<2: return False
    g,(a,b)=d; return quality(a) if g in(TAG['pa'],TAG['la']) else a==R['me'] and quality(b) if g==TAG['mu'] else False
def within(l,m): return all(m.count(x)>=l.count(x) for x in set(l))
def thing_word(d):
    """Is this something that can be made by naming it? A thing of form or breath, a way, or a deed. Not a time, a song, a share or a where."""
    if d in(R['le'],R['pe'],MOM): return True
    if d in RUNE_OF or len(d)<2: return False
    g,(a,b)=d
    if g in(TAG['lu'],TAG['pu']): return True
    if g==TAG['mu'] and b in(R['ma'],R['ta']): return False
    return thing_word(a) if g in(TAG['mu'],TAG['pa']) else False
class Thing:
    def __init__(s,at,song=False,**q): s.at=at; s.q={k:q.get(k,0) for k in Q}; s.song=song; s.rules=[]; s.busy=True; s.joined=[]; s.did=[]; s.borne=[]; s.place=False; s.frm=None; s.was=None; s.sung=None; s.heard=[]
CALLING='calls' in sys.argv
class Maker(int):
    aim=None
    def __new__(c,i,aim): m=int.__new__(c,i); m.aim=aim; return m
class World:
    def __init__(s,calls=CALLING): s.core=(SING_CALLS,RULE_CALLS) if calls else (SING,RULE); s.t={}; s.next=1; s.words={w:assemble(d) for w,d in WORDS.items()}; s.steps=0; s.why=''; s.free=False; s.guard=False; s.late=0; s.tries=[]; s.answering=False; s.singer=None; s.spent=0; s.purse=float('inf'); s.check=False; s.root=None; s.aim=None; s.blame={}; s.log=[]; s.heard=0
    def add(s,at,song=False,did=(),**q):
        """did is what it is born remembering. Only whoever keeps the space can give that: no request a song makes reaches it."""
        i=s.next; s.next+=1; s.t[i]=Thing(at,song,**q); s.t[i].did=list(did); return i
    def place(s,air=0,at=None): i=s.add(at,pe=air); s.t[i].place=True; return i
    def join(s,a,b):
        for x,y in((a,b),(b,a)):
            if x!=y and y not in s.t[x].joined: s.t[x].joined.append(y)
    def shift(s,i,k,n):
        """Some of an amount comes or goes. When the last of it leaves, or the first arrives, that is said of the thing too: the world did it, and nobody had to sing it."""
        t=s.t[i]; had=t.q[k]>0; t.q[k]+=n; has=t.q[k]>0
        if had!=has and t.sung is not None:
            own=t.sung if isinstance(t.sung,list) else says(t.sung)
            if (k,has) not in own: t.sung=own+[(k,has)]
    def piece(s,i,by,n):
        """What breaks off lies where it fell, and knows what it came from and what broke it, as both were then."""
        t=s.t[i]; at=s.home(i)
        for u in s.t.values():
            if u.frm==i and u.at==at: u.q['le']+=n; return
        am=lambda x,k,at:(nat(k),(tuple2([nat(s.t[x].q[z]) for z in Q]),(at,(K if s.t[x].song else L,L))))
        was=(am(i,1,L),(am(by,2,L),lst([am(c,k+3,nat(1)) for k,c in enumerate(j for j,u in s.t.items() if u.at==i)])))
        j=s.add(at,le=n,pi=t.q['pi']); s.t[j].frm=i; s.t[j].was=was; su=t.sung; s.t[j].sung=None if su is None else [y for y in (su if isinstance(su,list) else says(su)) if y not in(('pe',True),('me',True),('te',True))]
    def breath(s): return sum(t.q['pe'] for t in s.t.values())
    def alive(s,i): return bool(s.t[i].song)            # it can sing. Why it can't is a law's business
    def state(s): return repr([(i,t.at,sorted(t.q.items()),t.song,len(t.rules)) for i,t in s.t.items()])
    def home(s,i): return i if s.t[i].at is None or s.t[i].q['le']==0 and not s.t[i].song and i in s.places() else s.t[i].at
    def places(s): return {t.at for t in s.t.values() if t.at}|{i for i,t in s.t.items() if t.at is None}
    def scope(s,i):                                     # the place a thing is in, and the places that is in
        o=[]; p=s.t[i].at if s.t[i].at else i
        while p and p not in o: o.append(p); p=s.t[p].at
        return o
    def near(s,here): 
        o=[i for i,t in s.t.items() if t.at==here]; o+=[i for i,t in s.t.items() if t.at in o]
        more=True                                       # what is held is there however deep it is held: the queen in the gem in the helm
        while more: more=[i for i,t in s.t.items() if t.at in o and i not in o and not s.t[t.at].place and i!=here]; o+=more
        return o+[j for j in s.t[here].joined if j not in o]+[here]
    def view(s,lo,po,to,faced,here,event=None,mo=None):
        """Things get short numbers that mean nothing outside this run, the ones in the song first, so nobody's price depends on when they arrived."""
        near=s.near(here); e0=event[2] if event and event[0]==7 else event; s.nums=list(dict.fromkeys([i for i in (po,faced,e0 and e0[1],e0[2] if e0 and e0[0] in(1,3,6) else e0[2][0] if e0 and e0[0]==8 else None,lo,to) if i in near or i in s.t and i in(po,event and event[1])]+near+([mo] if mo else []))); away=[i for i in s.nums if i not in near]; no={x:nat(k+1) for k,x in enumerate(s.nums)}; no_=lambda i:no.get(i,L)
        parts={t.frm for t in s.t.values() if t.frm}
        known=[(d,says(d)) for d in dict.fromkeys(s.words.values()) if d]
        def nots(sung,q,song):
            if sung is None: return []
            own=sung if isinstance(sung,list) else says(sung)
            return [(NOTAS,d) for d,l in known if l and all(bool(song if k=='me' else q[k])==v for k,v in dict(l).items()) and not within(l,own)]
        th=lambda i:(no[i],(tuple2([nat(s.t[i].q[k]) for k in Q]),((K,(K,)) if i in away else (K,K) if i in s.t[here].joined else no_(s.t[i].at),(K if s.t[i].song else (K,) if s.t[i].place else L,lst(nots(s.t[i].sung,s.t[i].q,s.t[i].song)+([(PIECE,s.t[i].was)] if s.t[i].was else [])+([BROKEN] if i in parts else [])+([] if s.t[i].place else [x[0] for x in s.t[i].rules])+[x[0] for x in s.t[i].heard]+s.t[i].did)))))
        was=lambda e:L if e[2] is None else (no_(e[1]),(tuple2([nat(x) for x in e[2][1]]),((K,K) if here in e[2][4] else no_(e[2][0]),(K if e[2][2] else L,lst(nots(e[2][5] if len(e[2])>5 else None,dict(zip(Q,e[2][1])),e[2][2])+e[2][3])))))
        evt=lambda e:(nat(e[0]),(no_(e[1]),no_(e[2]) if e[0] in(1,3,6) else was(e) if e[0]==2 else evt(e[2]) if e[0]==7 else (no_(e[2][0]),e[2][1]) if e[0]==8 else (no_(e[2][0]),nat(e[2][1])) if e[0]==12 else e[2] if e[0] in(9,10) else (e[2],L) if e[0]==13 else (e[2],K if s.blame.get((e[1],e[2]),(0,0))[1] else L) if e[0]==14 else nat(e[2])))
        ev=L if event is None else evt(event)
        return (L,((no_(lo),(no_(po),(no_(to),(no_(faced),(no[mo or here],ev))))),lst([th(i) for i in s.nums])))
    def go(s,prog,song,view,fuel):
        f,k=s.read(prog,song); return s.meet(f,view,fuel,k)
    def read(s,prog,song):
        """Words are read once, and what comes of it is a tree that takes a view. A law is read when it is taught, and whoever teaches it pays."""
        at=id(prog),song                                # the programs are kept for good, so which one it is can be told by where it is
        if at not in s.memo: s.memo[at]=run(prog,song,1<<20)
        return s.memo[at]
    memo={}                                             # only spares this computer the work. The steps are charged every time
    def meet(s,f,view,fuel,k=0):
        if f is None: return None,0                      # nobody could pay for a law that takes this long to read
        m=Machine(f,view,fuel); m.steps=k; r=m.now[1] if m.run()=='done' else None; n=m.steps; s.steps+=n
        if s.check: s.verify(f,k,view,fuel,r,n)
        return r,n
    def verify(s,f,k,view,fuel,r,n):                    # stop half way, write the whole run as a tree, read it back, carry on
        m=Machine(f,view,fuel); m.steps=k; m.run(pause_at=(k+n)//2); z=Machine.back(m.look(),m.steps,fuel); d=z.run(); assert z.steps==n and (d!='done' or lines(z.now[1])==lines(r)),(z.steps,n)
    # ---- requests
    def requests(s,tree):
        o=[]
        for r in unlst(tree):
            op,(x,(q,(n,(y,r2))))=r; back=lambda z:z if z==L or op==OP['name'] else ('called',z[1]) if z[0]==(K,K) else s.nums[unnat(z)-1]; x=back(x); y=y if op==OP['make'] else back(y); o.append((OPS[unnat(op)],x,q,n,y,r2))
        return o
    def apply(s,reqs,by,law,doer=None,cause=None,rule=None):
        """All of it or none. Breath leaves only the one whose run it is, or anyone when a place's law moves it. rule is the place's law that asks for this."""
        snap=s.snapshot(); ev=[]; made=None; stack=[]; called=[]; told=set()
        doer=by if doer is None else doer; late=s.late; owe=getattr(s.t[by],'owe',0)        # asking a law costs its steps, also when what was asked for fails
        def undo(why): s.restore(snap); s.t[by].owe=owe; s.pay(by,s.late-late); s.why=why; return None
        num=lambda n:unnat(n) or 0; who=lambda x:made if x==L else next(i for d,i in reversed(called) if d==x[1]) if isinstance(x,tuple) else x; here=by if law else s.scope(by)[0]           # in a law, the world is the place whose law it is
        qual=lambda q:QN.get(q)
        for op,x,q,n,y,r2 in reqs:
            if op=='make':
                into=here if made is None and x==L else who(x)
                if y==K or q!=L: into=here
                if y==K: stack=[]
                new=s.add(into); ev.append((2,new,0))
                if q!=L: called.append((q,new))
                else: stack.append(made); made=new
                continue
            if op=='as':
                i=who(x); t=s.t[i]; told.add(i)
                if t.place or not says(q): continue         # becoming one who did something is not becoming another thing
                t.sung=q; continue
            if op=='done': made=stack.pop(); continue
            if op=='cant': return undo('the engine has no way to do that')
            if op=='name':
                w=''.join(chr(96+unnat(c)) for c in unlst(x[1][0]))
                if w in s.words: return undo('that word is taken')
                s.words[w]=q; continue
            if op=='refuse': return undo('refused')
            i=who(x); t=s.t.get(i); 
            if t is None: return undo('nothing there')
            if op=='mark' and tells(q):                 # told: it need not be so. It is kept apart from what was seen or done
                j=i=who(x)
                if j not in s.near(here): return undo('too far')
                if not s.t[j].song or j==doer: return undo('nobody to tell')
                if (rule or not law and j!=by) and s.barred(j,None,by,13,doer,q[1][0],rule=rule): s.why='held'; continue
                c=q[1][0]; know=s.t[j].did; ev.append((13,j,c))
                knew=doer in s.t and (s.knows(doer,against(c)) or not deed(c) and q not in [z[0] for z in s.t[doer].heard] and not s.so(doer,c,by))      # whether the teller knew otherwise is settled when they say it
                if s.knows(j,against(c)): s.blame[j,c]=(doer,knew); ev.append((14,j,c))         # they know better
                elif not s.knows(j,c) and q not in [z[0] for z in s.t[j].heard]: s.t[j].heard.append((q,doer,knew,s.scope(j)[0]))
                continue
            if op=='mark':                              # a memory is only of what was really done, by the one who did it
                if saw(q):                              # seen, read or shown: true if the one who tells it did it or knows it, if it is what just happened, or if the words are here
                    d=q[1][0]; near=s.near(here)
                    if tells(d):                        # how things are: it is so, and they can see it
                        if i_near(who(x),near) and s.so(doer if doer in s.t else by,d[1][0],by): s.watch(who(x),d[1][0],ev); continue
                        return undo('that never happened')
                    know=s.t[doer].did if doer in s.t else []
                    if not (d in know or q in know or any(m[0]==d for j in near+[here] for m in s.t[j].rules) or cause and s.truly(d,*cause[:2],by)): return undo('that never happened')
                    for j in [j for j in near if s.t[j].song and (law or j!=doer)] if n!=L else [i]:
                        if j not in near: return undo('too far')
                        if (rule or not law and j!=by) and s.barred(j,None,by,10,doer,d,rule=rule): s.why='held'; continue
                        if q not in s.t[j].did: s.t[j].did.append(q)
                        ev.append((10,j,d)); ev+=s.learnt(j,d)
                    continue
                if cause is None or i!=cause[1] or not (q in cause[2] if len(cause)>2 else s.truly(q,*cause,by)): return undo('that never happened')
                if q not in t.did: t.did.append(q)
                ev+=s.learnt(i,q)
                v=s.t.get(cause[0][1])
                if v and (q,i) not in v.borne: v.borne.append((q,i))
                continue
            if i in snap[0] and i not in s.near(here) and not(law and here in s.scope(i)): return undo('too far')
            k=qual(q); n=num(n)
            if k not in dict(least=Q+['me','ti','mo'],none=Q+['me'],take=Q,move=Q).get(op,[k]): return undo('the engine has no way to do that')
            if op in('least','none') and i not in told and t.sung is not None and k in Q+['me']:
                v=op=='least'; own=t.sung if isinstance(t.sung,list) else says(t.sung); t.sung=own+([] if (k,v) in own else [(k,v)])
            if op=='teach':
                k=s.key(q,by)
                if s.read(s.core[1],q)[0] is None: return undo('too long to learn')
                if k==5 and refuses(q): return undo('nobody can refuse time')
                if k==8 and refuses(q) and not t.place: return undo('only a place can guard words')      # or two lines that guard each other could never be broken
                if (rule or not law) and s.barred(i,None,by,9,doer,q,rule=rule): s.why='held'; continue      # what a place's founder adds is not judged
                t.rules.append((q,Maker(doer if doer in s.t else by,s.aim if t.place and not law and by==s.singer else None),k)); ev+=[(9,i,q),(2,i,0)]
            elif op=='least':
                if k=='ti': t.busy=False; continue
                if k=='mo': t.place=True; continue
                if k=='me':
                    if not t.song: t.song=True; ev.append((2,i,0))
                    continue
                if t.q[k]<n:
                    d=n-t.q[k]
                    if k=='pe':
                        if s.t[by].q['pe']<d: return undo('not enough breath')
                        s.shift(by,'pe',-d)
                    t.q[k]=n; ev.append((2,i,0))
            elif op=='none':
                if not (t.song if k=='me' else t.q[k]): continue
                if s.guard and t.song and i!=by and not law and i in snap[0] and snap[0][i][2]['pe'] and k in('le','pe','me'): return undo('it still has breath')   # a switch, off: nobody unmakes another singer who still has breath
                if k=='pe' and i==here: return undo('a place has nobody to give it to')
                if k=='me': t.song=False
                else:
                    if k=='pe': s.t[here].q['pe']+=t.q['pe']
                    t.q[k]=0
                ev.append((2,i,0))
            elif op=='take':
                a=who(y)
                if k!='le' and i!=by and not law: return undo('not yours')
                n=min(n,t.q[k])
                if k=='le' and a!=i and s.barred(i,a,by,3,doer,rule=rule): s.why='held'; continue
                if not n: continue
                if k=='le': s.piece(i,a,n)
                s.shift(i,k,-n)
                if k=='pe': s.t[here].q['pe']+=n
                ev+=[(3,a,i),(2,i,0)]
            elif op=='mend':
                top=i
                while s.t[top].frm in s.t and s.t[top].frm is not None: top=s.t[top].frm
                if s.t[top].frm is not None: return undo('a piece is missing')
                def gather(x):
                    for j in [j for j,u in s.t.items() if u.frm==x]:
                        if j not in s.near(here) or x not in s.near(here) or not gather(j): return False
                        u=s.t.pop(j); s.t[x].q['le']+=u.q['le']; s.t[x].q['pe']+=u.q['pe']; s.t[x].rules+=u.rules
                        for c in s.t.values():
                            if c.at==j: c.at=x
                    return True
                n=s.t[top].q['le']
                if not gather(top): return undo('a piece is missing')
                if s.t[top].q['le']!=n: ev.append((2,top,0))
            elif op=='move':
                j=who(y); k2=qual(r2)
                if i!=by and not law: return undo('not yours')
                if k!=k2 and (k,k2)!=('te','pe') or k not in('pe','te') or k=='te' and i!=j: return undo('that never becomes this')
                if t.q[k]<n or not n: return undo('not enough')
                if k=='te': 
                    if s.t[here].q['pe']<n: return undo('the place has none to give')
                    s.t[here].q['pe']-=n                # what capacity held was the place's breath once, and comes back as breath
                s.shift(i,k,-n); s.shift(j,k2,n); ev+=[(2,i,0),(2,j,0)]+([(12,i,(j,n))] if i!=j else [])
            elif op=='join':
                if i==here: return undo('a place is already itself')
                if i in snap[0] and not t.place: return undo('only places can be joined')
                if i not in snap[0]: t.at=s.t[here].at      # a new place lies beside this one, not in it
                if i not in snap[0]: t.place=True
                s.join(here,i); ev+=[(2,i,0,here),(2,here,0,i)]
            elif op=='part':
                if i in s.t[here].joined: s.t[here].joined.remove(i); s.t[i].joined.remove(here); ev+=[(2,i,0,here),(2,here,0,i)]
            elif op=='tie':
                j=who(y)
                if j not in s.t or j==i: return undo('nowhere')
                if t.at!=j and not (j==here or s.t[j].at==here or s.t[here].at==j or j in s.t[here].joined): return undo('no way there')
                if t.at!=j and s.barred(i,j,by,6,doer,rule=rule): s.why='held'; continue
                if t.at!=j: ev.append((6,i,j))
                if t.at!=j: t.at=j; ev.append((2,i,0))                       # nothing changed, nothing happened
            elif op=='efface':                          # words on a thing are broken, and the thing isn't. A breath for every rune in them
                a=who(y); k=next((k for k,x in enumerate(t.rules) if x[0]==q),None)
                if t.place: return undo("a place's laws hold")
                if k is None: return undo('no such words there')
                if s.barred(i,a,by,8,doer,q,rule=rule): s.why='held'; continue
                n=runes(q)
                if s.t[by].q['pe']<n: return undo('not enough breath')
                if by==s.singer: s.spent+=n*UNIT
                s.shift(by,'pe',-n); s.t[here].q['pe']+=n; del t.rules[k]; ev+=[(8,a,(i,q)),(2,i,0)]
            elif op=='touch':
                j=who(y)
                if s.barred(i,j,by,1,doer,rule=rule): s.why='held'; continue
                ev.append((1,i,j))
        for q,i in called:
            if s.t.get(i) and not s.brought(i,by,doer): return undo('nothing here brings it')
        out=[]; seen=set()                              # one 'is not as it was' for each thing, with how it was before this line
        for e in ev:
            if e[0]!=2: out.append(e)
            elif (e[1],e[3:]) not in seen:
                seen.add((e[1],e[3:])); o=snap[0].get(e[1]); out.append((2,e[1],o and (o[1],[o[2][k] for k in Q],o[3],list(o[7]),list(o[6]),o[10]),*e[3:]))
        if rule or not law:                             # what a singer or a creature does is judged before it stands. What a place's law does is judged only by what goes before that law
            no,n=s.judged([e for e in out if e[0]==2],by,doer,rule)
            if rule: s.heard+=n
            else: s.late+=n
            if no: return undo('refused')
            if not rule: s.pay(by,n)
        return out
    impulse=True
    def brought(s,i,by,doer):
        """A thing that is called and isn't here comes only if some law, hearing that it is missing, makes one."""
        t=(11,i,0)
        for g,rule,maker in s.listeners(i,t) if s.impulse else []:
            if refuses(rule): continue
            r,n=s.wake(g,rule,maker,doer,t); s.pay(by,n); s.late+=n
            if r and any(x[0]=='make' for x in s.requests(r)): return True
        return not s.impulse
    def judged(s,es,by,doer,rule=None):
        """Does a law, or anything that carries a rule, refuse one of these? And the steps it took to find out."""
        steps=0
        for e in es:
            for g,q,maker in s.listeners(e[1],e):
                if not refuses(q) or rule and not s.before((g,q,maker),rule,e): continue
                r,n=s.wake(g,q,maker,doer,e); steps+=n
                if r and any(x[0]=='refuse' for x in s.requests(r)): s.tried(e,by,doer); return True,steps
        return False,steps
    def barred(s,i,j,by,kind,doer,words=None,rule=None):
        e=(3,j,i) if kind==3 else (8,j,(i,words)) if kind==8 else (kind,i,words) if kind in(9,10,13,14) else (kind,i,j)
        for g,q,maker in s.listeners(i,e):
            if not refuses(q) or kind==8 and not s.t[g].place or rule and not s.before((g,q,maker),rule,e): continue
            r,n=s.wake(g,q,maker,doer,e)
            if rule: s.heard+=n
            else: s.pay(by,n); s.late+=n
            if r and any(x[0]=='refuse' for x in s.requests(r)): s.tried(e,by,doer); return True
        return False
    def before(s,a,b,e):
        """Does law a go before law b, for this? The one that says more does, then the nearest, then the oldest. So a later, broader law can't get past a refusal that says more, nor can a broad refusal hold back a law that says more."""
        who=s.who(e[1],e); k=lambda g,q,m:(-exact(q),who.index(g) if g in who else len(who),next((n for n,x in enumerate(s.t[g].rules) if x[:2]==(q,m)),0) if g in s.t else 0)
        return k(*a)<k(*b)
    def tried(s,e,by,doer):
        """Something was refused. Whoever listens for that is asked now, while what was tried can still be seen, and answers once it is undone."""
        if s.answering: return                          # an answer is never itself a try, so answers can't chase each other
        t=(7,e[1],e,*e[3:])
        for g,rule,maker in s.listeners(e[1],t):
            if refuses(rule): continue
            law=g in s.round(t); r,n=s.wake(g,rule,maker,doer,t); q=s.requests(r) if r else []
            true=[x[2] for x in q if x[0]=='mark' and s.truly(x[2],t,doer,None)]
            s.tries.append((g,q,n,by,law,doer if law else g if s.t[g].song else maker,(t,doer,true),(g,rule,maker) if law else None))
    def answer(s):
        s.answering=True; tries,s.tries=s.tries,[]
        for g,q,n,by,law,did,cause,rule in tries:
            if g not in s.t: continue                   # it was made by the song that was undone
            s.pay(by,n); s.heard=0; more=s.apply(q,by if not law else g,law,did,cause,rule) if q else None; s.pay(by,s.heard)
            if more: s.settle(more,by,did)
        s.answering=False
    # ---- who listens: what carries a rule hears what happens to itself; a place hears everything in it
    def round(s,e):
        """The places whose laws hear it. A way between two places is heard at both ends: the event says from which end (e[3]) it is seen."""
        return list(dict.fromkeys([e[3]]+s.scope(e[3]))) if len(e)>3 else s.scope(e[1])
    def listeners(s,i,e):
        o=[]
        for g in s.who(i,e):
            o+=[(g,r,m) for r,m,k in s.t[g].rules if k==4 or k==(e[0] or 5) or k==6 and e[0]==2]
        return sorted(o,key=lambda x:-exact(x[1])) if len(o)>1 else o      # the one that says most about what happened goes first, then the nearest, then the oldest
    def who(s,i,e):
        e0=e[2] if e[0]==7 else e; own=([i] if i not in s.scope(i) else [])+([on] if e0[0] in(1,3,6,8) and (on:=e0[2][0] if e0[0]==8 else e0[2]) in s.t else []) if len(e)==3 else []
        if e0[0]==3 and len(e)==3 and e0[1] in s.t: own=own+[e0[1]]          # whoever does the breaking hears it too, and words on them can hold their hand
        return list(dict.fromkeys(own+s.round(e)))
    def wake(s,g,rule,maker,by,e,etched=True):
        """In a place's law the world is that place, wherever inside it the thing happened."""
        near=s.round(e); f,k=s.read(s.core[1],rule); return s.meet(f,s.view(maker if maker in s.t else g,by,maker.aim if getattr(maker,'aim',None) in s.t else g,e[1],near[0],e,g if g in near or s.t[g].place else None),1<<20,0 if etched else k)
    def pay(s,by,steps):
        """Steps are breath: it goes from the one whose run it is to the place."""
        if s.free or by is None: return True
        if by==s.singer: s.spent+=steps
        t=s.t[by]; t.owe=getattr(t,'owe',0)+steps; n=t.owe//UNIT; t.owe-=n*UNIT; got=min(n,t.q['pe']); s.shift(by,'pe',-got); s.t[s.scope(by)[0]].q['pe']+=got; return got==n
    def settle(s,ev,by,doer=None,limit=400):
        """by pays. doer is who did it: a place's law passes the blame on, anything else that wakes is the doing of its maker, or of its carrier if that has a song."""
        ev=[(e,doer) for e in ev]
        while ev and limit:
            e,doer=ev.pop(0); limit-=1; made={}           # what laws have made of things because of this, so that a later law can't unmake it in the same moment
            if e[0]==14: doer=s.blame.get((e[1],e[2]),(doer,))[0]
            if e[1] not in s.t: continue
            for g,rule,maker in s.listeners(e[1],e):
                if refuses(rule): continue
                law=g in s.round(e); payer=by if by is not None else (None if law else g)
                if payer is not None and payer!=s.singer and s.t[payer].q['pe']<=0: continue
                r,n=s.wake(g,rule,maker,doer if doer is not None or law else g,e); s.pay(payer,n)
                if s.spent>s.purse: return False
                if r:
                    did=doer if law else g if s.t[g].song else maker; asked=s.requests(r); sets=settles(asked)
                    if any(made.get(k,v)!=v for k,v in sets): continue
                    s.heard=0; more=s.apply(asked,payer if payer is not None and not law else g,law,did,(e,doer),(g,rule,maker) if law else None); s.pay(payer,s.heard)
                    if s.spent>s.purse: return False
                    if more is not None: made.update(sets)
                    if more: ev+=[(x,did) for x in more]
        return True
    def so(s,i,c,by):
        """Is it so, here and now, for someone who looks?"""
        if len(c)==2 and c[0]==TAG['la']: return not s.so(i,c[1][0],by)
        if thing_word(c):                               # a thing: is there one here
            r,n=s.go(SING,node('mu',c,R['lo']),s.view(i,i,i,i,s.scope(i)[0]),1<<24); s.late+=n; s.pay(by,n); return r!=L      # would it hear its name?
        r,n=s.wake(i,node('mu',node('mu',R['pi'],R['ma']),node('mu',node('mu',R['pi'],c),REFUSE)),i,i,(0,i,1),False); s.late+=n; s.pay(by,n); return bool(r)
    def watch(s,i,c,ev):
        d=s.t[i].did; m=lambda c:watched(node('mu',c,R['mi']))
        if m(against(c)) in d: d.remove(m(against(c)))  # how things are can change, and the last look is the one that is kept
        if m(c) not in d: d.append(m(c))
        ev+=[(10,i,node('mu',c,R['mi']))]+s.learnt(i,c)
    def look(s,i,ev):
        """Look for everything they were told is so in this space."""
        for x in list(s.t[i].heard):
            c=x[0][1][0]
            if x[3]==s.scope(i)[0] and not deed(c): s.watch(i,c if s.so(i,c,i) else against(c),ev)
    def knows(s,i,d): k=s.t[i].did; return d in k or watched(d) in k or watched(node('mu',d,R['mi'])) in k
    def learnt(s,i,d):
        """They know it now, so whatever they were told about it goes. If it was told otherwise, that is an event, and the teller is its doer."""
        t=s.t[i]; o=[]
        for x in list(t.heard):
            c=x[0][1][0]
            if c in(d,against(d)): t.heard.remove(x)
            if c==against(d): s.blame[i,c]=x[1:3]; o.append((14,i,c))
        return o
    def truly(s,deed,e,doer,by):
        """Was this that deed? Asked of the same tree that reads laws: when deed, refuse."""
        r,n=s.wake(e[1],node('mu',node('mu',R['pi'],deed),REFUSE),e[1],doer,e,False); s.late+=n; s.pay(by,n); return bool(r)
    def strike(s,me,x,n=1):
        """A blade, not a song: nobody sings, so nobody is its doer in a law."""
        t=s.t[x]; o=(t.at,[t.q[k] for k in Q],t.song,list(t.did),list(t.joined)); n=min(n,t.q['le'])
        if n: s.piece(x,me,n); s.shift(x,'le',-n); s.settle([(3,me,x),(2,x,o)],None); s.answer()
    def key(s,q,by):
        r,n=run(KEYOF,q,1<<20); n+=s.read(s.core[1],q)[1]; s.steps+=n; s.pay(by if s.t[by].song else None,n); return unnat(r)
    def price(s,me,faced,song):
        snap=s.snapshot(); keep={i:getattr(t,'owe',0) for i,t in s.t.items()}; st,why,b=s.steps,s.why,s.t[me].q['pe']; s.sing(me,faced,song); p=b-s.t[me].q['pe'] if s.t[me].song else None; s.restore(snap); s.steps,s.why=st,why
        for i,o in keep.items(): s.t[i].owe=o
        return p
    def feel(s,me,faced,song,offer):
        """What a song would take, tried on the side and put back. Nothing, if it is more than they can hold."""
        keep={i:getattr(t,'owe',0) for i,t in s.t.items()}; steps=s.steps; have=s.t[me].q['pe']
        for much in(have,10**6):                        # first with the breath they have, so that what they feel is what they will pay
            snap=s.snapshot(); s.t[me].q['pe']=much; s.sing(me,faced,song); out=s.why=='out of breath' or s.why=='not enough breath'; p=much-s.t[me].q['pe']; s.restore(snap)
            for i,o in keep.items(): s.t[i].owe=o
            if not out: break
        s.steps=steps
        q=s.t[me].q; s.felt=None
        if not offer: return None if p>q['te'] else dict(costs=p,enough=p<=have)
        short=max(0,p-have); return None if short and short>=q['te'] else dict(costs=p,capacity=short)
    # ---- what the outside may do
    def sing(s,me,faced,song):
        s.why=''; t=s.t[me]
        if not s.alive(me) or t.q['pe']<=0: s.why='no song left'; return False
        try: trees=[song] if isinstance(song,tuple) else [assemble(l,s.words) for l in song.split('.') if l.strip()]
        except Fizzle as e: s.why=str(e); return False
        snap=s.snapshot(); ev=[]; owed=0; owe=getattr(t,'owe',0)
        s.late=0; s.tries=[]; s.singer=me; s.aim=faced; s.spent=0; s.purse=float('inf') if s.free else (t.q['pe']+1)*UNIT-owe-1      # a song is paid whole, with every law it wakes, or it doesn't happen
        def undo(why):
            over=s.spent>s.purse; s.singer=None; s.purse,purse=float('inf'),s.purse; s.restore(snap); s.t[me].owe=owe; s.pay(me,purse if over else owed+s.late); s.t[me].busy=True; s.answer(); s.why='out of breath' if over else why; return False
        s.felt=None
        for k,tree in enumerate(trees):
            way=next((z for z in('to','te') if len(tree)==2 and tree[0]==TAG['mu'] and tree[1][1]==node('mu',R['mi'],R[z])),None)
            if way:                                     # the song is felt, not sung: a breath for every rune of it
                s.singer=None; s.purse=float('inf'); song=tree[1][0]; n=runes(song)
                if len(trees)>1 or t.q['pe']<=n: s.why='out of breath' if len(trees)==1 else 'one song at a time'; return False
                t.q['pe']-=n; s.t[s.scope(me)[0]].q['pe']+=n; s.felt=s.feel(me,faced,song,way=='te'); s.why=''; return True
            if tree in s.words.values() and thing_word(tree) and len(tree)==2 and tree[0]==TAG['mu'] and tree!=MOM: trees[k]=node('mu',tree,R['lo'])      # a name sung alone calls the thing
        for tree in trees:                              # each line sees what the lines before it did. The work is paid before it takes effect
            r,n=s.go(s.core[0],tree,s.view(me,me,me,faced,s.scope(me)[0]),(1<<20) if s.free else t.q['pe']*UNIT); owed+=n
            if not s.pay(me,n) or r is None: return undo('out of breath')
            if r==L: return undo('nothing here answers')
            asked=s.requests(r); more=s.apply(asked,me,False)
            if more is None or s.spent>s.purse: return undo(s.why)
            ev+=more
            if tree==node('mu',R['lo'],R['to']): s.look(me,ev)      # the Singer is the watcher
            for d in [x[2] for x in asked if x[0]=='name' and thing_word(x[2])]:
                deed=d[0] in(TAG['lu'],TAG['pu']) if len(d)==2 else False; was=s.why
                r,n=s.go(s.core[0],d if deed else node('pu',node('la',R['ma']),d),s.view(me,me,me,faced,s.scope(me)[0]),(1<<20) if s.free else t.q['pe']*UNIT); owed+=n
                if not s.pay(me,n) or r is None: return undo('out of breath')
                more=s.apply(s.requests(r),me,False) if r!=L else None
                if s.spent>s.purse: return undo(s.why)
                if more: ev+=more
                s.why=was
        t.busy=True
        for e in ev: s.t[e[1]].busy=True
        held=s.why=='held'
        if not s.settle(ev,me,me): return undo('out of breath')
        s.singer=None; s.purse=float('inf'); s.answer(); return not held
    def snapshot(s): return {i:(t,t.at,dict(t.q),t.song,list(t.rules),t.busy,list(t.joined),list(t.did),list(t.borne),t.place,t.sung,list(t.heard)) for i,t in s.t.items()},s.next,dict(s.words)
    def restore(s,snap):
        old,s.next,s.words=snap[0],snap[1],dict(snap[2]); s.t={}
        for i,(t,at,q,so,ru,bu,jo,di,bo,pl,su,he) in old.items(): t.at,t.q,t.song,t.rules,t.busy=at,dict(q),so,list(ru),bu; t.joined=list(jo); t.place=pl; t.sung=su; t.heard=list(he); t.did=list(di); t.borne=list(bo); s.t[i]=t
    def law(s,place,song):
        """A founder's line: sung by the place itself, before anyone is there to pay."""
        s.why=''; r,n=s.go(s.core[0],assemble(song,s.words),s.view(place,place,place,place,place),1<<24)
        if not r: return False
        ev=s.apply(s.requests(r),place,True); return ev is not None
    def ask(s,me,faced,line):
        r,n=s.go(ASK,assemble(line,s.words),s.view(me,me,me,faced,s.scope(me)[0]),1<<24); return r==L
    def turn(s):
        ids=list(s.t); still={i:not s.t[i].busy for i in ids}
        for i in ids: s.t[i].busy=False
        for i in ids:
            if i in s.t: s.settle([(0,i,0 if still[i] else 1)],None); s.answer()
def settles(asked):
    """What these requests settle about things that are already there: that one has a quality or hasn't, and where it is."""
    return [((x,'at'),y) if op=='tie' else ((x,q),op=='least') for op,x,q,n,y,_ in asked if isinstance(x,int) and op in('least','none','tie') and (op!='tie' or isinstance(y,int))]
def exact(song):
    """How much a law says about what has to happen. Every rune of its whens counts one, and the same when counts once.
    'ma' and 'not' count nothing. 'Or' says no more than its shorter side, and so does denying two things at once: both let more through."""
    known={}; whens=[]
    def says(t,no):
        k=(id(t),no)
        if k not in known:
            if t in RUNE_OF: n=0 if t==R['ma'] else 1
            elif t[0]==TAG['la']: n=says(t[1][0],not no)
            elif t[0]==TAG['name']: n=1
            elif t[0] in(TAG['pa'],TAG['share']): n=says(t[1][0],no)+(not no)
            else: a,b=says(t[1][0],no),says(t[1][1],no); n=min(a,b) if no!=(t[0]==TAG['li']) else a+b+1
            known[k]=n
        return known[k]
    while len(song)==2 and song[0]==TAG['mu'] and len(w:=song[1][0])==2 and w[0]==TAG['mu'] and w[1][0]==R['pi']:
        if w[1][1] not in whens: whens.append(w[1][1])
        song=song[1][1]
    return sum(says(w,False) for w in whens)
def tuple2(l): return l[0] if len(l)==1 else (l[0],tuple2(l[1:]))
def runes(t):
    """How many runes it takes to sing it."""
    if t in RUNE_OF: return 1
    g,(a,b)=t; return runes(a)+1 if g==TAG['la'] else runes(a)+2*len(figures(unnat(b))) if g==TAG['pa'] else runes(a)+6 if g==TAG['share'] else len(unlst(a)) if g==TAG['name'] else runes(a)+runes(b)+1
def figures(n): return [n] if n<19 else figures(n//19)+[n%19]
def i_near(i,near): return i in near
def watched(d): return node('mu',d,R['to'])
def deed(c): return len(c)==2 and (c[0] in(TAG['pu'],TAG['lu']) or c[0]==TAG['la'] and deed(c[1][0]))
def tells(q): return len(q)==2 and q[0]==TAG['mu'] and q[1][1]==R['mi']
def against(d): return d[1][0] if len(d)==2 and d[0]==TAG['la'] else node('la',d)
def saw(q): return len(q)==2 and q[0]==TAG['mu'] and q[1][1]==R['to']
def refuses(rule):                                      # when A, refuse. Or when A, when B, refuse
    is_w=lambda t:len(t)==2 and t[0]==TAG['mu'] and len(t[1][0])==2 and t[1][0][0]==TAG['mu'] and t[1][0][1][0]==R['pi']
    while is_w(rule): rule=rule[1][1]
    return rule==REFUSE
