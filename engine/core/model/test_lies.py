"""What someone is told is kept apart from what they saw or did. It may be false. Written from the game thread's lies_test.py."""
from test_core import *
T.clear()
D='peal ma lu'                                                     # fire broke something
TELL=lambda d:f'le lom mu {d} mi mu pu'; NEVER=f'{D} la'; SAW=f'{D} to mu'
CAUGHT='ma ma mi mu la pu'                                         # someone loses what they were told
LIAR=f'pi {CAUGHT} mu po po {CAUGHT} mu pu mu mi mu'               # and whoever told them is known for it
def told(w,i,d): return assemble(d+' mi mu') in [q for q,_ in w.t[i].heard]
def say(w,a,b,d): w.t[a].q['pe']=200; return bool(w.sing(a,b,TELL(d)))
def three(*laws): w,r,a,b,c,d=crowd(*laws); return w,r,a,b,c
@test
def anyone_can_tell_anything():
    w,r,a,b,c=three(); assert say(w,a,b,D) and told(w,b,D) and not told(w,c,D) and not w.t[a].did and not w.t[b].did,w.why       # nothing of the kind happened
    assert w.ask(a,b,f'lem {D} mi mu mu') and not w.ask(a,b,f'lem {SAW} mu') and not w.ask(a,b,f'lem {D} mu') and say(w,a,c,NEVER) and told(w,c,NEVER)
@test
def a_told_thing_is_never_a_mark():
    w,r,a,b,c=three(MARK2,f'pi lem {UNMAKE} mu leip mu mu ma la lial pu mu mi mu'); say(w,a,b,UNMAKE); say(w,a,c,UNMAKE); assert told(w,b,UNMAKE) and not any(w.t[i].did for i in(a,b,c)) and not w.ask(a,b,f'lem {UNMAKE} mu')
@test
def what_was_told_cant_be_shown_as_seen():
    w,r,a,b,c=three(); say(w,a,b,D); w.t[b].q['pe']=200; assert not w.sing(b,c,f'le lom mu {SAW} pu') and say(w,b,c,D) and told(w,c,D)            # but it can be passed on
@test
def seeing_beats_telling_and_the_teller_is_known():
    w,r,a,b,c=three(LIAR,f'pi {D} mu ma {SAW} pu mu mi mu'); say(w,a,b,NEVER); w.t[c].q['pe']=200; assert not w.t[a].did
    assert w.sing(c,c,'lo peal mu') and assemble(SAW) in w.t[b].did and not told(w,b,NEVER) and w.t[a].did.count(assemble(CAUGHT))==1 and assemble(CAUGHT) not in w.t[c].did,(w.why,w.t[a].did)       # it is the teller, not whoever lit the fire
@test
def lying_to_someone_who_saw_it_fails_at_once():
    w,r,a,b,c=three(LIAR); w.t[b].did.append(assemble(SAW)); say(w,a,b,NEVER); assert not told(w,b,NEVER) and assemble(CAUGHT) in w.t[a].did,w.why
@test
def an_honest_word_costs_nothing():
    w,r,a,b,c=three(LIAR,f'pi {D} mu ma {SAW} pu mu mi mu'); say(w,a,b,D); w.t[c].q['pe']=200; w.sing(c,c,'lo peal mu'); assert assemble(CAUGHT) not in w.t[a].did and not told(w,b,D)      # seen now, so no longer only told
@test
def someone_can_answer_what_they_are_told_and_stop_believing_liars():
    w,r,a,b,c=three(LIAR); assert w.sing(b,b,f'lo pi to ma mi mu pu mu pi po {CAUGHT} mu mu me la mu mu mu'),w.why
    assert say(w,a,b,'leal ma lu') and told(w,b,'leal ma lu'); w.t[b].did.append(assemble(SAW)); say(w,a,b,NEVER); assert assemble(CAUGHT) in w.t[a].did and not say(w,a,b,'leip ma lu') and not told(w,b,'leip ma lu') and say(w,c,b,'leip ma lu')
@test
def a_believer_moved_by_a_lie_comes_back():                       # the reason he lost returns when he learns better
    B='pi to leal mu mu me la mu'; w,r,a,b,c=three(LIAR,f'pi {D} mu ma {SAW} pu mu mi mu')
    for q in(B,f'pi to {NEVER} mi mu pu mu to to {B} mu lu mu',f'pi to {NEVER} mi mu la pu mu to {B} mu mu'): w.t[b].q['pe']=200; assert w.sing(b,b,f'lo {q} mu'),w.why
    has=lambda:assemble(B) in [x[0] for x in w.t[b].rules]; assert has() and say(w,a,b,NEVER) and not has(),w.why
    w.t[c].q['pe']=200; w.sing(c,c,'lo peal mu'); assert has() and assemble(CAUGHT) in w.t[a].did
@test
def whatever_people_say_what_happened_stays():
    rnd=random.Random(5); w,r,a,b,c=three(LIAR,f'pi {D} mu ma {SAW} pu mu mi mu'); ds=[D,NEVER,'leal ma lu','leal ma lu la']
    for _ in range(300):
        x,y=rnd.sample([a,b,c],2); deeds=[[z for z in w.t[i].did if z!=assemble(CAUGHT)] for i in(a,b,c)]; say(w,x,y,rnd.choice(ds)); assert [[z for z in w.t[i].did if z!=assemble(CAUGHT)] for i in(a,b,c)]==deeds
        for i in(a,b,c): assert all(teller!=i for _,teller in w.t[i].heard)
if __name__=='__main__':
    for k in range(len(T)): n,r,s=one(k); print(r[:4],n,s,r[4:])
