"""What someone is told is kept apart from what they saw or did. It may be false. Written from the game thread's lies_test.py."""
from test_core import *
T.clear()
D='peal ma lu'                                                     # fire broke something
TELL=lambda d:f'le lom mu {d} mi mu pu'; NEVER=f'{D} la'; SAW=f'{D} to mu'
CAUGHT='ma ma mi mu la pu'                                         # someone loses what they were told
LIAR=f'pi {CAUGHT} mu po po {CAUGHT} mu pu mu mi mu'               # and whoever told them is known for it
def told(w,i,d): return assemble(d+' mi mu') in [x[0] for x in w.t[i].heard]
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
        for i in(a,b,c): assert all(x[1]!=i for x in w.t[i].heard)
LOOK='lo to mu'                                                    # the Singer is the watcher, as in beat 14
KNEW='ma ma mi mu la to mu pu'                                     # someone loses what they were told, and the teller had known better when they said it
@test
def a_lie_about_how_things_are_is_found_by_looking():
    w,r,a,b,c=three(LIAR); assert say(w,a,b,'leal') and told(w,b,'leal')                                          # there is water here
    assert w.sing(b,b,LOOK) and not told(w,b,'leal') and assemble(CAUGHT) in w.t[a].did and w.ask(a,b,'lem leal la mi mu to mu mu'),(w.why,w.t[a].did)      # there isn't
    w,r,a,b,c=three(LIAR); w.add(r,le=1); say(w,a,b,'leal'); say(w,a,b,'leip la'); assert w.sing(b,b,LOOK) and not w.t[b].heard and not w.t[a].did and w.ask(a,b,'lem leal mi mu to mu mu'),w.why      # an honest word, seen for oneself
@test
def it_has_to_be_looked_for_where_it_was_said_to_be():
    w,r,a,b,c=three(LIAR); say(w,a,b,'leal'); w.sing(b,b,'lo mom pu'); assert w.t[b].at!=r and w.sing(b,b,LOOK) and told(w,b,'leal') and not w.t[a].did; w.t[b].q['pe']=200; w.sing(b,b,'lo mom pu'); assert w.t[b].at==r and w.sing(b,b,LOOK) and not told(w,b,'leal') and w.t[a].did
@test
def one_thing_can_be_looked_for():
    w,r,a,b,c=three(LIAR); say(w,a,b,'leal'); say(w,a,b,'leip'); assert w.sing(b,b,'lo leal la mi mu to mu pu') and not told(w,b,'leal') and told(w,b,'leip'),w.why
    assert not w.sing(b,b,'lo leip mi mu to mu pu') and w.why=='that never happened'                                     # nobody sees what isn't there
@test
def what_was_seen_is_kept_up_to_date():
    w,r,a,b,c=three(); x=w.add(r,le=1); w.sing(a,a,'lo leal mi mu to mu pu'); assert w.ask(b,a,'lem leal mi mu to mu mu'); w.t[x].at=w.t[r].joined[0]; assert w.sing(a,a,'lo leal la mi mu to mu pu') and w.ask(b,a,'lem leal la mi mu to mu mu') and not w.ask(b,a,'lem leal mi mu to mu mu'),w.why
@test
def passing_on_a_lie_is_not_lying():
    KNOWN=f'pi {KNEW} mu po po {KNEW} mu pu mu mi mu'
    w,r,a,b,c=three(LIAR,KNOWN); w.sing(a,a,'lo leal la mi mu to mu pu'); say(w,a,b,'leal'); say(w,b,c,'leal'); w.t[c].q['pe']=200; assert w.sing(c,c,LOOK)
    assert assemble(CAUGHT) in w.t[b].did and assemble(KNEW) not in w.t[b].did and not w.t[a].did==[],(w.t[b].did)      # he was wrong, and he didn't know it
    w.t[b].q['pe']=200; w.sing(b,b,LOOK); assert assemble(KNEW) in w.t[a].did,w.t[a].did
@test
def seeing_it_together_still_tells_the_liar_from_the_honest():
    KNOWN=f'pi {KNEW} mu po po {KNEW} mu pu mu mi mu'
    w,r,a,b,c=three(KNOWN,f'pi {D} mu ma {SAW} pu mu mi mu'); w.t[a].did.append(assemble(SAW)); say(w,a,b,NEVER); say(w,b,c,NEVER); w.t[c].q['pe']=200; w.sing(c,c,'lo peal mu'); assert assemble(KNEW) in w.t[a].did and assemble(KNEW) not in w.t[b].did
@test
def nobody_can_say_a_law_as_if_it_were_news():                     # words laid on someone stay words, and a law stays a law
    w,r,a,b,c=three(); n=len(w.t[r].rules); assert w.sing(a,b,'pi leal leip mu mu me la mu mi mu') and len(w.t[r].rules)==n+1 and not w.t[b].heard
@test
def a_lie_about_what_is_in_front_of_you_is_a_knowing_lie():        # nobody has to look first to know what the room they stand in holds
    KNOWN=f'pi {KNEW} mu po po {KNEW} mu pu mu mi mu'
    def go(claim,water,before=None):
        w,r,a,b,c=three(KNOWN); x=w.add(r,le=1) if water else None
        if before: say(w,c,a,before)
        assert say(w,a,b,claim),w.why
        if x and claim=='leal': w.t[x].at=w.t[r].joined[0]                                              # it ran off after it was told
        w.t[b].q['pe']=200; assert w.sing(b,b,LOOK); return assemble(KNEW) in w.t[a].did
    assert go('leal la',True) and go('leal',False) and not go('leal',True) and not go('leal',False,before='leal')        # one who was told so, and passes it on, isn't lying
if __name__=='__main__':
    for k in range(len(T)): n,r,s=one(k); print(r[:4],n,s,r[4:])
