"""Links between two particular things, tried in a copy. 1: a piece knows what it came from. 2: a law knows who it was sung at."""
import sys; from test_core import *
T.clear()
WHOLE='le ma mu'; WOOD='lo {} lu'; TREE=('pe','pi')
def q(w,i): return w.t[i].q
def new(w,had): return [i for i in w.t if i not in had]
@test
def what_breaks_leaves_a_piece():
    w,r=room(); a=person(w,r); s=w.add(r,le=3,pi=1); had=set(w.t); form=sum(t.q['le'] for t in w.t.values())
    assert w.sing(a,s,'lo le lom mu lu') and len(new(w,had))==1 and sum(t.q['le'] for t in w.t.values())==form       # no form is lost
    p,=new(w,had); assert w.ask(a,p,'le pi mu') and w.sing(a,s,'lo le lom mu lu') and len(new(w,had))==1 and q(w,p)['le']==2       # pieces of one thing in one place lie together
@test
def a_thing_is_whole_until_it_breaks_and_again_when_mended():
    w,r=room(); a=person(w,r); s=w.add(r,le=3,pi=1); o=w.add(r,le=3,pi=1); assert w.ask(a,s,WHOLE)
    w.sing(a,s,'lo le lom mu lu'); p=max(w.t); assert not w.ask(a,s,WHOLE) and not w.ask(a,p,WHOLE) and w.ask(a,o,WHOLE) and w.ask(a,s,'le ma mu la')
    assert w.sing(a,s,f'le lom mu {WHOLE} pu'),w.why
    assert w.ask(a,s,WHOLE) and q(w,s)['le']==3 and p not in w.t
    w.sing(a,s,'lo le lom mu lu'); p=max(w.t); assert w.sing(a,p,f'le lom mu {WHOLE} pu') and q(w,s)['le']==3 and w.ask(a,s,WHOLE),w.why       # or from the piece
@test
def nothing_is_whole_while_a_piece_is_elsewhere():
    w,r=room(); far=w.place(50); w.join(r,far); a=person(w,r); s=w.add(r,le=3,pi=1); w.sing(a,s,'lo le lom mu lu'); p=max(w.t); w.t[p].at=far
    assert not w.ask(a,s,WHOLE) and not w.sing(a,s,f'le lom mu {WHOLE} pu') and q(w,s)['le']==2 and w.why=='a piece is missing',w.why
@test
def a_touch_can_heal():                                          # beat 17: when a living thing touches this thing, the living thing becomes whole
    w,r=room(); a=person(w,r); b=person(w,r); h=w.add(r,le=1,pi=1); w.sing(a,h,'pi le me pe mu mu to mu mu le me pe mu mu le ma mu pu mu'); w.sing(b,a,'lo le lom mu lu'); n=q(w,a)['le']
    assert w.sing(a,h,'lo le lom mu mu') and q(w,a)['le']==n+1,(w.why,n,q(w,a))
@test
def wood_is_a_piece_of_a_tree():                                # and ash is what fire makes of one
    w,r=room(); a=person(w,r); tree=w.add(r,le=3,pe=2,pi=1); stone=w.add(r,le=3,pi=1); fire=w.add(r,pe=4); T_='le pe mu pi mu'; wood=f'lo {T_} lu'; ash=f'pe le la mu {T_} lu'
    w.sing(a,tree,'lo le lom mu lu'); p=max(w.t); w.sing(a,stone,'lo le lom mu lu'); s=max(w.t); assert w.ask(a,p,wood) and not w.ask(a,s,wood) and not w.ask(a,tree,wood) and not w.ask(a,p,ash)
    w.t[p].at=a; assert w.ask(a,p,wood)                                                                # it stays wood when it is carried off
    w,r=room(); a=person(w,r); tree=w.add(r,le=3,pe=2,pi=1); fire=w.add(r,pe=4); w.sing(a,tree,'pe le la mu le lom mu lu'); p=max(w.t); assert w.ask(a,p,ash) and not w.ask(a,p,wood),w.why
@test
def a_law_can_hold_one_individual():                            # beat 27. The same words, sung at one and not the other
    BIND='pi to mom pu mu me la mu mi mu'
    w,r=room(); far=w.place(50); w.join(r,far); a=person(w,r); b=person(w,r); c=person(w,r); assert w.sing(a,b,BIND),w.why
    assert not w.sing(b,b,'lo mom pu') and w.t[b].at==r and w.sing(c,c,'lo mom pu') and w.t[c].at==far
    w2,r2=room(); far=w2.place(50); w2.join(r2,far); a,b,c=[person(w2,r2) for _ in '123']; w2.sing(a,b,BIND); w2.sing(a,c,BIND); assert not w2.sing(b,b,'lo mom pu') and not w2.sing(c,c,'lo mom pu') and w2.sing(a,a,'lo mom pu')       # two laws, two souls
@test
def a_changed_one_is_still_held():                               # the individual, not what they look like
    w,r=room(); far=w.place(50); w.join(r,far); a=person(w,r); b=person(w,r); w.sing(a,b,'pi to mom pu mu me la mu mi mu'); w.t[b].q.update(le=9,pi=1,te=3); assert not w.sing(b,b,'lo mom pu')
if __name__=='__main__':
    o=[one(k) for k in range(len(T))]
    for n,r,s in o: print(r[:4],n,s,r[4:])
    print(sum(r=='pass' for _,r,_ in o),'of',len(o))
