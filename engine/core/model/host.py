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
class Thing:
    used=0                                              # of a space: the steps of songs its room has held this turn
    def __init__(s,at,song=False,**q): s.at=at; s.q={k:q.get(k,0) for k in Q}; s.song=song; s.rules=[]; s.busy=True; s.joined=[]; s.did=[]; s.borne=[]; s.place=False
CALLING='calls' in sys.argv
class World:
    opening=0                                           # what opening a space costs, in breath. All of it goes into the new space, and is its room. At 0 spaces are free, and so are their laws
    grows=0                                             # every so many turns each space gains one more room. At 0 none does
    grown=0                                             # turns since they last did
    founding=False
    hold=None; gave=0                                   # the steps a space has room for when a song begins, and the steps' worth of whole breaths the song gave away, which are no work
    def __init__(s,calls=CALLING): s.core=(SING_CALLS,RULE_CALLS) if calls else (SING,RULE); s.t={}; s.next=1; s.words={w:assemble(d) for w,d in WORDS.items()}; s.steps=0; s.why=''; s.free=False; s.guard=False; s.late=0; s.tries=[]; s.answering=False; s.singer=None; s.spent=0; s.purse=float('inf'); s.check=False; s.root=None; s.log=[]; s.heard=0
    def add(s,at,song=False,did=(),**q):
        """did is what it is born remembering. Only whoever keeps the space can give that: no request a song makes reaches it."""
        i=s.next; s.next+=1; s.t[i]=Thing(at,song,**q); s.t[i].did=list(did); return i
    def place(s,air=0,at=None): i=s.add(at,pe=air); s.t[i].place=True; return i
    def join(s,a,b):
        for x,y in((a,b),(b,a)):
            if x!=y and y not in s.t[x].joined: s.t[x].joined.append(y)
    def buy(s,by,i,n,here):
        """Room for breath costs as much breath as it holds. For a space the breath goes into it, and for anything else to the space the song is in."""
        if not n or s.founding: return True
        if s.t[by].q['pe']<n: return False
        if by==s.singer: s.spent+=n*UNIT; s.gave+=n*UNIT
        s.t[by].q['pe']-=n; s.t[i if s.t[i].place else here].q['pe']+=n; return True
    def open(s,by,i,here):
        """A new way, or a space inside this one: one price."""
        t=s.t[i]
        if t.place: return True
        t.place=True
        if s.founding: return True
        if not s.buy(by,i,s.opening,here): return False
        t.q['te']+=s.opening; return True
    def fit(s,by,i,q,here):
        """A law makes its own room in the space that keeps it: one breath for each of its runes. A founder pays nothing."""
        n=runes(q)
        if not s.opening or not s.t[i].place: return True
        if not s.buy(by,i,n,here): return False
        s.t[i].q['te']+=n; return True
    def stretch(s):
        """How many breaths this song goes beyond the room its space has for songs. Nothing is beyond it where spaces are free."""
        return 0 if s.hold is None else max(0,-((s.hold-s.spent+s.gave)//UNIT))
    def over(s): return s.spent+s.stretch()*UNIT>s.purse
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
        o=[i for i,t in s.t.items() if t.at==here]; o+=[i for i,t in s.t.items() if t.at in o]; return o+[j for j in s.t[here].joined if j not in o]+[here]
    def view(s,lo,po,to,faced,here,event=None,mo=None):
        """Things get short numbers that mean nothing outside this run, the ones in the song first, so nobody's price depends on when they arrived."""
        near=s.near(here); e0=event[2] if event and event[0]==7 else event; s.nums=list(dict.fromkeys([i for i in (po,faced,e0 and e0[1],e0[2] if e0 and e0[0] in(1,3,6) else e0[2][0] if e0 and e0[0]==8 else None,lo,to) if i in near or i in s.t and i in(po,event and event[1])]+near+([mo] if mo else []))); away=[i for i in s.nums if i not in near]; no={x:nat(k+1) for k,x in enumerate(s.nums)}; no_=lambda i:no.get(i,L)
        th=lambda i:(no[i],(tuple2([nat(s.t[i].q[k]) for k in Q]),((K,(K,)) if i in away else (K,K) if i in s.t[here].joined else no_(s.t[i].at),(K if s.t[i].song else (K,) if s.t[i].place else L,lst([d for d in s.t[i].did])))))
        was=lambda e:L if e[2] is None else (no_(e[1]),(tuple2([nat(x) for x in e[2][1]]),((K,K) if here in e[2][4] else no_(e[2][0]),(K if e[2][2] else L,lst(e[2][3])))))
        evt=lambda e:(nat(e[0]),(no_(e[1]),no_(e[2]) if e[0] in(1,3,6) else was(e) if e[0]==2 else evt(e[2]) if e[0]==7 else (no_(e[2][0]),e[2][1]) if e[0]==8 else e[2] if e[0] in(9,10) else nat(e[2])))
        ev=L if event is None else evt(event)
        return (L,((no_(lo),(no_(po),(no_(to),(no_(faced),(no[mo or here],ev))))),lst([th(i) for i in s.nums])))
    def go(s,prog,song,view,fuel):
        r,n=ap2(prog,song,view,fuel); s.steps+=n
        if s.check: s.verify(prog,song,view,fuel,r,n)
        return r,n
    def verify(s,prog,song,view,fuel,r,n):              # stop half way, write the whole run as a tree, read it back, carry on
        f,k=run(prog,song,10**9); m=Machine(f,view,fuel); m.steps=k; m.run(pause_at=(k+n)//2); z=Machine.back(m.look(),m.steps,fuel); d=z.run(); assert z.steps==n and (d!='done' or lines(z.now[1])==lines(r)),(z.steps,n)
    # ---- requests
    def requests(s,tree):
        o=[]
        for r in unlst(tree):
            op,(x,(q,(n,(y,r2))))=r; back=lambda z:z if z==L or op==OP['name'] else ('called',z[1]) if z[0]==(K,K) else s.nums[unnat(z)-1]; x=back(x); y=y if op==OP['make'] else back(y); o.append((OPS[unnat(op)],x,q,n,y,r2))
        return o
    def apply(s,reqs,by,law,doer=None,cause=None,rule=None):
        """All of it or none. Breath leaves only the one whose run it is, or anyone when a place's law moves it. rule is the place's law that asks for this."""
        snap=s.snapshot(); ev=[]; made=None; stack=[]; called=[]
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
            if op=='done': made=stack.pop(); continue
            if op=='cant': return undo('the engine has no way to do that')
            if op=='name':
                w=''.join(chr(96+unnat(c)) for c in unlst(x[1][0]))
                if w in s.words: return undo('that word is taken')
                s.words[w]=q; continue
            if op=='refuse': return undo('refused')
            i=who(x); t=s.t.get(i); 
            if t is None: return undo('nothing there')
            if op=='mark':                              # a memory is only of what was really done, by the one who did it
                if saw(q):                              # seen, read or shown: true if the one who tells it did it or knows it, if it is what just happened, or if the words are here
                    d=q[1][0]; near=s.near(here); know=s.t[doer].did if doer in s.t else []
                    if not (d in know or q in know or any(m[0]==d for j in near+[here] for m in s.t[j].rules) or cause and s.truly(d,*cause[:2],by)): return undo('that never happened')
                    for j in [j for j in near if s.t[j].song and (law or j!=doer)] if n!=L else [i]:
                        if j not in near: return undo('too far')
                        if (rule or not law and j!=by) and s.barred(j,None,by,10,doer,d,rule=rule): s.why='held'; continue
                        if q not in s.t[j].did: s.t[j].did.append(q)
                        ev.append((10,j,d))
                    continue
                if cause is None or i!=cause[1] or not (q in cause[2] if len(cause)>2 else s.truly(q,*cause,by)): return undo('that never happened')
                if q not in t.did: t.did.append(q)
                v=s.t.get(cause[0][1])
                if v and (q,i) not in v.borne: v.borne.append((q,i))
                continue
            if i in snap[0] and i not in s.near(here) and not(law and here in s.scope(i)): return undo('too far')
            k=qual(q); n=num(n)
            if k not in dict(least=Q+['me','ti','mo'],none=Q+['me'],take=Q,move=Q).get(op,[k]): return undo('the engine has no way to do that')
            if op=='teach':
                k=s.key(q,by)
                if k==5 and refuses(q): return undo('nobody can refuse time')
                if k==8 and refuses(q) and not t.place: return undo('only a place can guard words')      # or two lines that guard each other could never be broken
                if (rule or not law) and s.barred(i,None,by,9,doer,q,rule=rule): s.why='held'; continue      # what a place's founder adds is not judged
                if not s.fit(by,i,q,here): return undo('not enough breath')
                t.rules.append((q,doer if doer in s.t else by,k)); ev+=[(9,i,q),(2,i,0)]
            elif op=='least':
                if k=='ti': t.busy=False; continue
                if k=='mo':
                    if not s.open(by,i,here): return undo('not enough breath')
                    continue
                if k=='me':
                    if not t.song: t.song=True; ev.append((2,i,0))
                    continue
                if t.q[k]<n:
                    d=n-t.q[k]
                    if k=='te' and not s.buy(by,i,d,here): return undo('not enough breath')
                    if k=='pe':
                        if s.t[by].q['pe']<d: return undo('not enough breath')
                        s.t[by].q['pe']-=d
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
                t.q[k]-=n
                if k=='pe': s.t[here].q['pe']+=n
                ev+=[(3,a,i),(2,i,0)]
            elif op=='move':
                j=who(y); k2=qual(r2)
                if i!=by and not law: return undo('not yours')
                if k!=k2 and (k,k2)!=('te','pe') or k not in('pe','te') or k=='te' and i!=j: return undo('that never becomes this')
                if t.q[k]<n or not n: return undo('not enough')
                if k=='te': 
                    if s.t[here].q['pe']<n: return undo('the place has none to give')
                    s.t[here].q['pe']-=n                # what capacity held was the place's breath once, and comes back as breath
                t.q[k]-=n; s.t[j].q[k2]+=n; ev+=[(2,i,0),(2,j,0)]
            elif op=='join':
                if i==here: return undo('a place is already itself')
                if i in snap[0] and not t.place: return undo('only places can be joined')
                if i not in snap[0]: t.at=s.t[here].at      # a new place lies beside this one, not in it
                if i not in snap[0] and not s.open(by,i,here): return undo('not enough breath')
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
                if by==s.singer: s.spent+=n*UNIT; s.gave+=n*UNIT
                s.t[by].q['pe']-=n; s.t[here].q['pe']+=n; del t.rules[k]; ev+=[(8,a,(i,q)),(2,i,0)]
            elif op=='touch':
                j=who(y)
                if s.barred(i,j,by,1,doer,rule=rule): s.why='held'; continue
                ev.append((1,i,j))
        out=[]; seen=set()                              # one 'is not as it was' for each thing, with how it was before this line
        for e in ev:
            if e[0]!=2: out.append(e)
            elif (e[1],e[3:]) not in seen:
                seen.add((e[1],e[3:])); o=snap[0].get(e[1]); out.append((2,e[1],o and (o[1],[o[2][k] for k in Q],o[3],list(o[7]),list(o[6])),*e[3:]))
        if rule or not law:                             # what a singer or a creature does is judged before it stands. What a place's law does is judged only by what goes before that law
            no,n=s.judged([e for e in out if e[0]==2],by,doer,rule)
            if rule: s.heard+=n
            else: s.late+=n
            if no: return undo('refused')
            if not rule: s.pay(by,n)
        return out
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
        e=(3,j,i) if kind==3 else (8,j,(i,words)) if kind==8 else (kind,i,words) if kind in(9,10) else (kind,i,j)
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
        return list(dict.fromkeys(own+s.round(e)))
    def wake(s,g,rule,maker,by,e):
        """In a place's law the world is that place, wherever inside it the thing happened."""
        near=s.round(e); r,n=s.go(s.core[1],rule,s.view(maker if maker in s.t else g,by,g,e[1],near[0],e,g if g in near or s.t[g].place else None),1<<20); return r,n
    def pay(s,by,steps):
        """Steps are breath: it goes from the one whose run it is to the place."""
        if s.free or by is None: return True
        if by==s.singer: s.spent+=steps
        t=s.t[by]; t.owe=getattr(t,'owe',0)+steps; n=t.owe//UNIT; t.owe-=n*UNIT; got=min(n,t.q['pe']); t.q['pe']-=got; s.t[s.scope(by)[0]].q['pe']+=got; return got==n
    def settle(s,ev,by,doer=None,limit=400):
        """by pays. doer is who did it: a place's law passes the blame on, anything else that wakes is the doing of its maker, or of its carrier if that has a song."""
        ev=[(e,doer) for e in ev]
        while ev and limit:
            e,doer=ev.pop(0); limit-=1; made={}           # what laws have made of things because of this, so that a later law can't unmake it in the same moment
            if e[1] not in s.t: continue
            for g,rule,maker in s.listeners(e[1],e):
                if refuses(rule): continue
                law=g in s.round(e); payer=by if by is not None else (None if law else g)
                if payer is not None and payer!=s.singer and s.t[payer].q['pe']<=0: continue
                r,n=s.wake(g,rule,maker,doer if doer is not None or law else g,e); s.pay(payer,n)
                if s.over(): return False
                if r:
                    did=doer if law else g if s.t[g].song else maker; asked=s.requests(r); sets=settles(asked)
                    if any(made.get(k,v)!=v for k,v in sets): continue
                    s.heard=0; more=s.apply(asked,payer if payer is not None and not law else g,law,did,(e,doer),(g,rule,maker) if law else None); s.pay(payer,s.heard)
                    if s.over(): return False
                    if more is not None: made.update(sets)
                    if more: ev+=[(x,did) for x in more]
        return True
    def truly(s,deed,e,doer,by):
        """Was this that deed? Asked of the same tree that reads laws: when deed, refuse."""
        r,n=s.wake(e[1],node('mu',node('mu',R['pi'],deed),REFUSE),e[1],doer,e); s.late+=n; s.pay(by,n); return bool(r)
    def strike(s,me,x,n=1):
        """A blade, not a song: nobody sings, so nobody is its doer in a law."""
        t=s.t[x]; o=(t.at,[t.q[k] for k in Q],t.song,list(t.did),list(t.joined)); n=min(n,t.q['le'])
        if n: t.q['le']-=n; s.settle([(3,me,x),(2,x,o)],None); s.answer()
    def key(s,q,by):
        r,n=run(KEYOF,q,1<<20); s.steps+=n; s.pay(by if s.t[by].song else None,n); return unnat(r)
    def price(s,me,faced,song):
        snap=s.snapshot(); keep={i:(getattr(t,'owe',0),t.used) for i,t in s.t.items()}; st,why,b=s.steps,s.why,s.t[me].q['pe']; s.sing(me,faced,song); p=b-s.t[me].q['pe'] if s.t[me].song else None; s.restore(snap); s.steps,s.why=st,why
        for i,o in keep.items(): s.t[i].owe,s.t[i].used=o
        return p
    # ---- what the outside may do
    def sing(s,me,faced,song):
        s.why=''; t=s.t[me]
        if not s.alive(me) or t.q['pe']<=0: s.why='no song left'; return False
        try: trees=[assemble(l,s.words) for l in song.split('.') if l.strip()]
        except Fizzle as e: s.why=str(e); return False
        snap=s.snapshot(); ev=[]; owed=0; owe=getattr(t,'owe',0)
        s.late=0; s.tries=[]; s.singer=me; s.spent=s.gave=0; home=s.scope(me)[0]; s.hold=None if s.free or not s.opening else max(0,(s.t[home].q['te']-sum(runes(r[0]) for r in s.t[home].rules))*UNIT-s.t[home].used); s.purse=float('inf') if s.free else (t.q['pe']+1)*UNIT-owe-1      # a song is paid whole, with every law it wakes, or it doesn't happen
        def undo(why):
            over=s.over(); charged=s.purse if over else owed+s.late; s.singer=None; s.purse=float('inf'); s.restore(snap); s.t[me].owe=owe; s.pay(me,charged); s.t[me].busy=True; s.t[home].used+=charged*(s.hold is not None); s.answer(); s.why='out of breath' if over else why; return False
        for tree in trees:                              # each line sees what the lines before it did. The work is paid before it takes effect
            r,n=s.go(s.core[0],tree,s.view(me,me,me,faced,s.scope(me)[0]),(1<<20) if s.free else t.q['pe']*UNIT); owed+=n
            if not s.pay(me,n) or r is None: return undo('out of breath')
            if r==L: return undo('nothing here answers')
            more=s.apply(s.requests(r),me,False)
            if more is None or s.over(): return undo(s.why)
            ev+=more
        t.busy=True
        for e in ev: s.t[e[1]].busy=True
        held=s.why=='held'
        if not s.settle(ev,me,me): return undo('out of breath')
        if home in s.t:                                 # a song too great for its space stretches it, and the one who sings it pays for the room
            n=s.stretch()
            if n and me in s.t:
                if t.q['pe']<n: return undo('out of breath')
                t.q['pe']-=n; s.t[home].q['pe']+=n; s.t[home].q['te']+=n
            if s.hold is not None: s.t[home].used+=s.spent-s.gave
        s.singer=None; s.purse=float('inf'); s.answer(); return not held
    def snapshot(s): return {i:(t,t.at,dict(t.q),t.song,list(t.rules),t.busy,list(t.joined),list(t.did),list(t.borne),t.place) for i,t in s.t.items()},s.next,dict(s.words)
    def restore(s,snap):
        old,s.next,s.words=snap[0],snap[1],dict(snap[2]); s.t={}
        for i,(t,at,q,so,ru,bu,jo,di,bo,pl) in old.items(): t.at,t.q,t.song,t.rules,t.busy=at,dict(q),so,list(ru),bu; t.joined=list(jo); t.place=pl; t.did=list(di); t.borne=list(bo); s.t[i]=t
    def law(s,place,song):
        """A founder's line: sung by the place itself, before anyone is there to pay."""
        s.why=''; r,n=s.go(s.core[0],assemble(song,s.words),s.view(place,place,place,place,place),1<<24)
        if not r: return False
        s.founding=True; ev=s.apply(s.requests(r),place,True); s.founding=False; return ev is not None
    def ask(s,me,faced,line):
        r,n=s.go(ASK,assemble(line,s.words),s.view(me,me,me,faced,s.scope(me)[0]),1<<24); return r==L
    def turn(s):
        for t in s.t.values(): t.used=0
        if s.grows:
            s.grown+=1
            if s.grown>=s.grows:                       # no law hears it, or every space would wake everything in it at once
                s.grown=0
                for i in sorted(s.t):
                    if s.t[i].place: s.t[i].q['te']+=1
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
def saw(q): return len(q)==2 and q[0]==TAG['mu'] and q[1][1]==R['to']
def refuses(rule):                                      # when A, refuse. Or when A, when B, refuse
    is_w=lambda t:len(t)==2 and t[0]==TAG['mu'] and len(t[1][0])==2 and t[1][0][0]==TAG['mu'] and t[1][0][1][0]==R['pi']
    while is_w(rule): rule=rule[1][1]
    return rule==REFUSE
def ap2(prog,a,b,fuel):
    m=Machine(prog,a,1<<30); m.run(); k=m.steps; z=Machine(m.now[1],b,fuel); z.steps=k; st=z.run()
    return (z.now[1] if st=='done' else None),z.steps
