"""A tree processor small enough to read. One instruction (apply), five rules that cost a step each, an explicit list of
unfinished work, so it can stop between any two steps, show everything it holds as one tree, and carry on from that tree.
A tree is a tuple: () leaf, (a,) stem, (a,b) fork."""
L=(); K=(L,)
ARG,FUN,THEN=0,1,2          # kinds of unfinished work
class Machine:
    def __init__(s,f,x,fuel):
        s.now=('apply',f,x); s.todo=[]; s.steps=0; s.fuel=fuel; s.built=0; s.deep=0; s.used=[0]*5
    def tick(s,rule):
        s.steps+=1; s.used[rule]+=1
    def run(s,pause_at=None):
        """'done', 'out of fuel' or 'paused'. Nothing is lost in the last two."""
        while True:
            s.deep=max(s.deep,len(s.todo))
            if s.now[0]=='value':
                if not s.todo: return 'done'
                v=s.now[1]; kind,a,b=s.todo.pop()
                if kind==ARG: s.todo.append((FUN,v,None)); s.now=('apply',a,b)     # left part known, now the right part
                elif kind==FUN: s.now=('apply',a,v)
                else: s.now=('apply',v,a)
                continue
            _,f,x=s.now
            if len(f)<2: s.built+=1; s.now=('value',f+(x,)); continue             # leaf or stem: just grows, free
            if s.steps>=s.fuel: return 'out of fuel'
            if pause_at is not None and s.steps>=pause_at: return 'paused'
            a,b=f
            if len(a)==0: s.tick(0); s.now=('value',b)                             # keep the first
            elif len(a)==1: s.tick(1); s.todo.append((ARG,b,x)); s.now=('apply',a[0],x)   # share x between two
            elif len(x)==0: s.tick(2); s.now=('value',a[0])                        # look at x: a leaf
            elif len(x)==1: s.tick(3); s.now=('apply',a[1],x[0])                   # a stem
            else: s.tick(4); s.todo.append((THEN,x[1],None)); s.now=('apply',b,x[0])      # a fork
    # ---- the whole state as one tree, and back
    def look(s):
        k=lambda n:[L,K,(K,)][n]
        w=L
        for kind,a,b in s.todo: w=((k(kind),(a,b if b is not None else L)),w)
        n=s.now; n=(L,n[1]) if n[0]=='value' else (K,(n[1],n[2]))
        return (n,w)
    @staticmethod
    def back(t,steps,fuel):
        m=Machine(L,L,fuel); m.steps=steps; n,w=t
        m.now=('value',n[1]) if n[0]==L else ('apply',n[1][0],n[1][1]); o=[]
        while w!=L:
            (k,(a,b)),w=w; k={L:0,K:1,(K,):2}[k]; o.append((k,a,b if k==ARG else None))
        m.todo=o[::-1]; return m
def write(t):
    """Children first, repeats once: a list of (a,b) pairs of earlier lines."""
    seen={}; out=[]
    def go(t):
        if t in seen: return seen[t]
        r=tuple(go(c) for c in t); out.append(r); seen[t]=len(out)-1; return seen[t]
    go(t); return out
def read(o):
    ts=[]
    for r in o: ts.append(tuple(ts[i] for i in r))
    return ts[-1]
