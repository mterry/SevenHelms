"""Written before the core. Each test is a song or two and what has to be true afterwards. Nothing in host.py may name a material, a creature or a law."""
import sys,random
from host import *
T=[]
def test(f): T.append(f); return f
BURN='pi le peal mu mu peal le le pa pa mu lu mu mi mu'                       # when fire touches a thing, fire breaks one form from it
FADE='pi peal pi mu mu peal pe pa pa mu mo pe pa pa mu pu mu mi mu'           # when time passes over fire, one breath moves from it to the world
DIE1='pi mep le la mu mu mep pe ma mu mu mo pe ma mu mu pu mu mi mu'          # when a soul is without form, all its breath moves to the world
DIE2='pi me le la mu mu me me la pu mu mi mu'                                 # when a song is without form, it becomes something without a song
DIE3='pi me me te la mu pu mu me me la pu mu mi mu'                            # and the same when a song becomes one with no breath at rest: all of its capacity was given up. Said as a becoming, so that someone new isn't dead at birth
REST='pi me ti mu mu pi me pe ta mu mu la mu mo pe pa pa mu me pe pa pa mu pu mu mu mi mu'      # when a song is still, and hasn't enough breath, one breath moves from the world to it
def room(*laws,air=4000):
    w=World(); r=w.place(air); w.root=r
    for l in laws: assert w.law(r,l),l
    return w,r
def person(w,p,le=3,pe=200,te=200): return w.add(p,le=le,pe=pe,te=te,song=True)
@test
def a_word_is_its_runes():
    for w_,d in WORDS.items():
        for tail in('leal mu','lo pu','la'): assert assemble(w_+' '+tail)==assemble(d+' '+tail),w_
@test
def fire_fades_by_a_law_in_runes():
    w,r=room(FADE); f=w.add(r,pe=3); total=w.breath()
    w.turn(); assert w.t[f].q['pe']==2
    w.turn(); w.turn(); w.turn(); assert w.t[f].q['pe']==0 and w.breath()==total
@test
def one_law_covers_every_material():
    for kw in(dict(le=5,pi=1),dict(le=5),dict(le=5,pe=5,pi=1)):               # stone, water, something alive
        w,r=room(BURN); me=person(w,r); x=w.add(r,**kw); w.add(r,pe=9); assert w.sing(me,x,'le lom mu peal mu'),w.why; assert w.t[x].q['le']==4
@test
def change_and_make():
    w,r=room(); me=person(w,r); x=w.add(r,le=2,pi=1); total=w.breath()
    assert w.sing(me,x,'le lom mu leal pu'); assert w.t[x].q=={'le':2,'pe':0,'te':0,'pi':0}
    assert w.sing(me,x,'le lom mu lep pu'); assert w.t[x].q['pe']==1
    n=len(w.t); assert w.sing(me,x,'ma la peal pu'); assert len(w.t)==n+1 and w.breath()==total
@test
def amounts_compare():
    w,r=room(); a=person(w,r,pe=100); b=person(w,r,pe=120)
    assert w.sing(a,b,'pi pe mu lo pe pa ta mu lo te pa pa mu pu mu') or True
    for pe,want in((1,0),(2,1),(9,1)):
        x=w.add(r,le=1,pe=pe); assert w.ask(a,x,'le pe pa ta mu')==bool(want),pe     # with two breath: two or more
    assert not w.ask(a,b,'le pe lo mu mu la') and w.ask(a,b,'le pe lo mu mu')         # has at least the singer's breath
    x=w.add(r,le=1,pe=5); assert not w.ask(a,x,'le pe lo mu mu')
@test
def breath_moves_only_with_consent():
    w,r=room(); a=person(w,r); b=person(w,r); total=w.breath(); n=w.t[b].q['pe']
    assert w.sing(a,b,'lo pe pa mo mu le lom mu pe pa mo mu pu'),w.why; assert w.t[b].q['pe']==n+3
    assert not w.sing(a,b,'le lom mu pe pa mo mu lo pe pa mo mu pu') and w.t[b].q['pe']==n+3 and w.breath()==total
@test
def sacrifice_turns_capacity_into_breath():
    w,r=room(); a=person(w,r,pe=100); w.free=True
    assert w.sing(a,a,'lo te pa pa mu lo pe pa pa mu pu'); assert (w.t[a].q['te'],w.t[a].q['pe'])==(199,101)
@test
def rest_gives_breath_back():
    w,r=room(REST); a=person(w,r,pe=198); b=person(w,r,pe=5)
    for _ in range(5): w.turn()
    assert w.t[a].q['pe']==200 and w.t[b].q['pe']==9,(w.t[a].q,w.t[b].q)      # the first turn isn't still: they have only just arrived
@test
def a_place_has_its_own_law():
    w,r=room(FADE); cave=w.place(100); me=person(w,r); f=w.add(cave,pe=9); g=w.add(r,pe=9)
    assert w.law(cave,'pi peal pi mu mu peal pe pa ta mu mo pe pa ta mu pu mu mi mu')
    w.turn(); assert (w.t[f].q['pe'],w.t[g].q['pe'])==(7,8)
    w.t[cave].at=r; assert w.sing(me,cave,'lo mo mu lo le lom mu mu pu'),w.why; assert w.t[me].at==cave
@test
def a_creature_acts_and_pays_for_itself():
    w,r=room(); p=person(w,r,le=9); me=person(w,r)
    assert w.sing(me,p,'ma la lep to pu') is False                              # not a song
    wolf=w.add(r,le=2,pe=60,te=60); assert w.sing(me,wolf,'le lom mu pi to pi mu mu to lem le pa pa mu lu mu mu'),w.why
    before=w.t[me].q['pe']; total=w.breath(); w.turn(); assert w.t[p].q['le']+w.t[me].q['le']==11 and w.t[wolf].q['pe']<60 and w.t[me].q['pe']==before
    for _ in range(40): w.turn()
    left=w.t[p].q['le']+w.t[me].q['le']; w.turn(); assert w.t[p].q['le']+w.t[me].q['le']==left and w.breath()==total      # out of breath, it stops
@test
def a_ward_stops_the_touch_and_nothing_else():
    w,r=room(BURN); a=person(w,r); b=person(w,r); w.add(r,pe=9)
    assert w.sing(b,b,'lo peal tu'),w.why
    w.sing(a,b,'le lom mu peal mu'); assert w.t[b].q['le']==3
    w.sing(b,a,'le lom mu peal mu'); assert w.t[a].q['le']==2
    assert w.sing(a,b,'le lom mu leal pu') and w.t[b].q['pe']==0               # a change still lands
@test
def a_ward_is_the_long_song():
    w,r=room(); a=person(w,r); assert w.sing(a,a,'lo peal tu') and w.sing(a,a,'lo pi to peal mu mu me la mu mu'),w.why; s=w.t[a].rules; assert s[0]==s[1]
@test
def the_duel():
    w,r=room(BURN,DIE1,DIE2); a=person(w,r); b=person(w,r,le=2); total=w.breath()
    assert w.sing(a,b,'ma la peal pu'); assert w.sing(a,b,'le lom mu peal mu'); assert w.alive(b) and w.t[b].q['le']==1
    assert w.sing(b,a,'le lom mu peal mu') and w.t[a].q['le']==2
    assert w.sing(a,b,'lo peal tu'); w.sing(b,a,'le lom mu peal mu'); assert w.t[a].q['le']==2
    assert w.sing(a,b,'le lom mu peal mu'); assert not w.alive(b) and w.t[b].q['pe']==0 and w.alive(a)
    assert w.t[a].q['pe']<200 and w.breath()==total and not w.sing(b,a,'le lom mu peal mu')
def duel(**kw):
    w,r=room(BURN,DIE1,DIE2,DIE3,REST); w.free=False; a=person(w,r,**kw); b=person(w,r); w.add(r,pe=9); return w,r,a,b
HIT='le lom mu peal mu'
@test
def game_tests_a_hit():
    w,r,a,b=duel(); total=w.breath(); p=w.price(a,b,HIT); assert w.sing(a,b,HIT) and w.t[b].q['le']==2 and w.t[a].q['le']==3 and w.t[a].q['pe']==200-p and w.breath()==total
    w=World(False); r=w.place(4000); w.law(r,BURN); a=person(w,r); b=person(w,r); assert not w.sing(a,b,HIT) and w.t[b].q['le']==3 and w.t[a].q['pe']<200
@test
def game_tests_wards():                                    # 4 to 7
    w,r,a,b=duel(); w.sing(b,b,'lo peal tu'); p=w.price(a,b,HIT); w.sing(a,b,HIT); assert w.t[b].q['le']==3 and w.t[a].q['pe']==200-p
    assert w.sing(a,b,'lo le lom mu lu') and w.t[b].q['le']==2
    w,r,a,b=duel(); x=w.add(r,le=5); p=w.price(a,b,HIT)
    for s in('le lom mu peal tu','le lom mu leal tu','le lom mu leip tu'): assert w.sing(b,x,s)
    assert w.price(a,b,HIT)==p,(p,w.price(a,b,HIT))
@test
def game_tests_breath():                                   # 9 to 11, 15
    w,r,a,b=duel(pe=1); before=w.t[b].q['le']; assert not w.sing(a,b,HIT) and w.t[b].q['le']==before and w.t[a].q['pe']==0 and w.alive(a)
    assert not w.sing(a,b,HIT); air=w.t[r].q['pe']
    for _ in range(210): w.turn()
    assert w.t[a].q['pe']==200 and w.t[r].q['pe']<=air-200+1
    w,r,a,b=duel(te=3); assert w.sing(a,a,'lo te pa mo mu lo pe pa mo mu pu') and not w.alive(a)
@test
def game_tests_mirrored():                                 # 18, 19
    def go(swap):
        w,r,a,b=duel(); 
        if swap: a,b=b,a
        for x,y,s in((a,b,HIT),(b,b,'lo peal tu'),(a,b,HIT),(b,a,HIT)): w.sing(x,y,s); w.turn()
        return w.t[a].q,w.t[b].q,w.steps
    assert go(0)==go(0) and go(0)[:2]==go(1)[:2],(go(0),go(1))
@test
def a_law_of_the_place_forbids_breaking_a_song():          # beat 13 of the First Song, as it is sung
    w,r=room('pi lep me lu mu me la mu mi mu'); a=person(w,r); b=person(w,r); x=w.add(r,le=2,pi=1)
    assert not w.sing(a,b,'lo le lom mu lu') and w.t[b].q['le']==3 and w.sing(a,x,'lo le lom mu lu') and w.t[x].q['le']==1
@test
def a_song_may_call_what_it_names():
    w=World(True); r=w.place(4000); w.law(r,BURN); a=person(w,r); b=person(w,r); total=w.breath()
    assert w.sing(a,b,HIT) and w.t[b].q['le']==2 and len(w.t)==4 and w.breath()==total          # no fire was here
    assert w.sing(a,b,HIT) and w.t[b].q['le']==1 and len(w.t)==4                                # it is still here, so it isn't called again
    n=len(w.t); assert not w.sing(a,b,'leal mom mu') and len(w.t)==n                             # half a line is no line
@test
def a_path_is_made_walked_and_closed():
    w,r=room(); a=person(w,r); b=person(w,r); total=w.breath(); assert not w.sing(a,b,'lo mom pu')                # no path, no way out
    assert w.sing(a,b,'ma la mom pu'),w.why; new=[i for i in w.t if i not in(r,a,b)]; assert len(new)==1 and w.t[new[0]].at is None
    assert w.sing(a,b,'lo mom pu') and w.t[a].at==new[0] and w.t[b].at==r and not w.sing(a,b,HIT)                  # out of reach
    assert w.sing(a,a,'lo mom pu') and w.t[a].at==r and w.breath()==total                                          # a path goes both ways
    assert w.sing(a,b,'mo mom la mu') and not w.sing(a,b,'lo mom pu') and w.t[a].at==r
@test
def places_need_not_be_a_tree():                           # three rooms in a ring
    w=World(False); p=[w.place(1000) for _ in range(3)]
    for x,y in((0,1),(1,2),(2,0)): w.join(p[x],p[y])
    a=person(w,p[0]); seen=[]
    for y in(1,2,0): assert w.sing(a,p[y],'lo mo mu lo le lom mu mu pu'),w.why; seen.append(w.t[a].at)
    assert seen==[p[1],p[2],p[0]]
@test
def a_law_guards_the_path():                               # beat 39, bound to the place
    w,r=room('pi lep mom pu mu me la mu mi mu'); q=w.place(100); w.join(r,q); a=person(w,r); wat=w.add(r,le=2)
    assert not w.sing(a,a,'lo mom pu') and w.t[a].at==r and w.sing(a,wat,'le lom mu mom pu') and w.t[wat].at==q   # water isn't alive
    c=person(w,q); assert not w.sing(c,c,'lo mom pu') and w.t[c].at==q                                             # and it judges whoever would come in
@test
def breath_can_guard_a_singer():                           # the game thread's suggestion, a switch that is off unless a space turns it on
    def go(song,on=True,pe=200,me=False,**kw):
        w,r=room(DIE1,DIE2); w.guard=on; a=person(w,r); x=a if me else w.add(r,**kw) if kw else person(w,r,pe=pe); before=dict(w.t[x].q); ok=w.sing(a,x,song); return ok,before,w.t[x].q,w.t[x].song
    for s in('le lom mu leip pu','le lom mu leal pu','le lom mu peal pu','le lom mu me la pu','le lom mu le la mu'):
        ok,b,q,song=go(s); assert not ok and b==q and song,s
        assert go(s,pe=0)[0],s
        ok,b,q,song=go(s,on=False); assert ok and (b!=q or not song),s                                          # with the switch off each of these unmakes them
    assert go('le lom mu leip pu',pe=0)[0] and go('lo leip pu',me=True)[0]
    w,r=room(); w.guard=True; a=person(w,r); fire=w.add(r,pe=9); wood=w.add(r,le=3,pi=1,pe=3); stone=w.add(r,le=3,pi=1)
    assert w.sing(a,fire,'le lom mu leal pu') and w.t[fire].q['le']==1 and w.sing(a,wood,'le lom mu leip pu') and w.t[wood].q['pe']==0 and w.sing(a,stone,'le lom mu lem pu') and w.t[stone].song
@test
def a_law_waits_for_one_thing_becoming_another():          # the throne: pi peal leal pu mu
    w,r=room('pi peal leal pu mu ma la lem pu mu mi mu'); a=person(w,r); f=w.add(r,pe=3); g=w.add(r,pe=3); x=w.add(r,le=1,pi=1); n=len(w.t)
    assert w.sing(a,f,'le lom mu leip pu') and len(w.t)==n and w.sing(a,x,'le lom mu leal pu') and len(w.t)==n      # fire to stone, stone to water: not this
    assert w.sing(a,g,'le lom mu leal pu') and len(w.t)==n+1                                                        # once, not once for each amount that moved
    assert w.sing(a,g,'le lom mu leal pu') and len(w.t)==n+1                                                        # it already was water
    w,r=room('pi ma la peal pu mu ma la leip pu mu mi mu'); a=person(w,r); assert w.sing(a,a,'ma la peal pu') and len(w.t)==4
@test
def a_count_needs_a_number():
    w,r=room(); a=person(w,r)
    for s in('le pa','le pa mu','pa pa','pa','le pa la pa','le pa ma pa','le pa ma pa pa','le pa ma pa pa pa','le pa ma pa pa pa mu'): assert not w.sing(a,a,s),s
KILLS=['le lom mu me la pu','le lom mu peal pu','le lom mu leip pu','le lom mu leal pu','le lom mu le la mu']
@test
def a_town_can_be_a_sanctuary():                           # when a person becomes something that isn't a person, refuse
    for s in KILLS:
        w,r=room('pi lem lem la pu mu me la mu mi mu',DIE1,DIE2); a=person(w,r); b=person(w,r); before=dict(w.t[b].q); total=w.breath()
        p=w.price(a,b,s); assert not w.sing(a,b,s) and w.why=='refused' and w.t[b].q==before and w.t[b].song and w.breath()==total,s
        assert 0<p==200-w.t[a].q['pe'],(s,p,w.t[a].q)                                                            # the one who tried pays for the judging
        far=w.place(1000); c=person(w,far); d=person(w,far); before=dict(w.t[d].q); assert w.sing(c,d,s) and (not w.t[d].song or w.t[d].q!=before),s       # next door there is no such law
    w,r=room('pi lem me la pu mu me la mu mi mu'); a=person(w,r); b=person(w,r); assert not w.sing(a,b,KILLS[0]) and w.t[b].song and w.sing(a,b,KILLS[2])      # a narrower law stops only what it names
@test
def a_person_can_refuse_to_be_changed():
    w,r=room(); a=person(w,r); b=person(w,r); x=person(w,r); assert w.sing(b,b,'lo pi to leip pu mu me la mu mu'),w.why
    assert not w.sing(a,b,'le lom mu leip pu') and w.sing(a,x,'le lom mu leip pu')
@test
def a_place_can_forbid_new_fire():                         # for a space where songs call: put the fire out and nobody can call another
    w=World(True); r=w.place(4000); w.law(r,BURN); w.law(r,'pi ma la peal pu mu me la mu mi mu'); a=person(w,r); b=person(w,r)
    assert not w.sing(a,b,HIT) and w.t[b].q['le']==3 and len(w.t)==3; w.add(r,pe=9); assert w.sing(a,b,HIT) and w.t[b].q['le']==2
@test
def no_law_is_taken_and_then_ignored():
    w,r=room(); a=person(w,r); assert not w.law(r,'pi lem pi mu mu me la mu mi mu') and w.why=='nobody can refuse time'
    w,r=room('pi lem lem la pu mu pi mo pe mu mu me la mu mu mi mu'); a=person(w,r); b=person(w,r); assert not w.sing(a,b,KILLS[0]) and w.t[b].song               # when, and when, refuse
@test
def a_place_s_law_still_kills():                           # death by wounds is the place's own law, so the sanctuary doesn't make anyone immortal
    w,r=room('pi lem me la pu mu me la mu mi mu',BURN,DIE1,DIE2); a=person(w,r); b=person(w,r,le=1); w.add(r,pe=9); assert w.sing(a,b,HIT) and not w.t[b].song
@test
def no_song_breaks_the_engine():                           # a thousand random songs, sung and lived with. Most fizzle, none crash, and breath is never made or lost
    random.seed(11); W=list(R)+list(WORDS)+['mu']*12+['pu']*4+['la']*3+['lom','le lom mu','me me la pu','mi mu','pa pa']; n=0
    for k in range(40):
        w,r=room(MARK,DIE1,DIE2); q=w.place(50); w.join(r,q); a=person(w,r,pe=60); b=person(w,r); w.add(r,pe=9); w.add(r,le=2,pi=1); total=w.breath()
        for _ in range(25):
            x,y=random.choice([a,b]),random.choice(list(w.t)); n+=bool(w.sing(x,y,' '.join(random.choice(W) for _ in range(random.randint(2,9))))); assert w.breath()==total
    assert n>10,n
@test
def asking_is_never_free():                                # found by the engine port: a song that fails still pays for the laws it woke, and says why it failed
    w,r=room(); a=person(w,r); b=person(w,r); assert not w.sing(a,b,'ma la') and w.why=='nothing here answers'
    s='le lom mu peal mu. lo pe pa mo pa mo pa mo mu le lom mu pe pa mo pa mo pa mo mu pu'       # a touch, then more breath than anyone has
    def cost(ward): w,r=room(); a=person(w,r); b=person(w,r); w.add(r,pe=9); ward and w.sing(b,b,'lo peal tu'); assert not w.sing(a,b,s) and w.t[b].q['le']==3; return 200-w.t[a].q['pe']
    assert cost(True)>cost(False),(cost(True),cost(False))
DEATH='me me la pu'                                         # a song becomes without a song
MARK='pi me me la pu mu po po me me la pu mu pu mu mi mu'   # when a song becomes without a song, the one who did it becomes one who did that
TOWN='pi lem me me la pu mu mom pu mu me la mu mi mu'       # when a person who did that takes the path, refuse
def killer(*laws,**kw): w,r=room(MARK,BURN,DIE1,DIE2,*laws); a=person(w,r); b=person(w,r,**kw); return w,r,a,b
def marked(w,i): return [assemble(DEATH)]==w.t[i].did
@test
def taking_a_life_marks_the_singer():                       # the game thread's seven tests. 1
    for s in KILLS[:2]:
        w,r,a,b=killer(); assert w.sing(a,b,s) and not w.t[b].song and marked(w,a) and not w.t[b].did and w.t[b].borne==[(assemble(DEATH),a)],s
    w,r,a,b=killer(); assert w.sing(a,b,HIT) is not None and not w.t[a].did                                      # no death, no mark
@test
def a_death_by_wounds_marks_the_singer():                   # 2
    w,r,a,b=killer(le=1); w.add(r,pe=9); assert w.sing(a,b,HIT) and not w.t[b].song and marked(w,a) and w.t[b].borne[0][1]==a
@test
def a_blade_marks_nobody():                                 # 3
    w,r,a,b=killer(le=1); w.strike(a,b); assert not w.t[b].song and not w.t[a].did and not w.t[r].did and not w.t[b].borne
@test
def a_trap_marks_its_maker():                               # 4
    for gone in(0,1):
        w,r,a,b=killer(le=1); x=w.add(r,le=5,pi=1); far=w.place(50)
        assert w.sing(a,x,'le lom mu pi to lem mu mu to lem le pa pa mu lu mu mu') is not None and len(w.t[x].rules)==1,w.why
        if gone: w.t[a].at=far
        w.sing(b,x,'le lom mu lo mu'); assert not w.t[b].song and marked(w,a) and not w.t[b].did and w.t[b].borne[0][1]==a,(gone,w.why,w.t[b].q)
@test
def a_town_can_close_its_doors_to_a_killer():               # 5
    w,r,a,b=killer(); town=w.place(500); w.join(r,town); w.law(town,TOWN); c=person(w,r); assert w.sing(a,b,KILLS[0])
    assert not w.sing(a,c,'lo mom pu') and w.t[a].at==r and w.sing(c,a,'lo mom pu') and w.t[c].at==town
@test
def a_mark_is_never_false_and_never_leaves():               # 6
    w,r,a,b=killer(); c=person(w,r); assert w.sing(a,b,KILLS[0]) and marked(w,a)
    for s in('lo me me la pu la mu','lo lo me me la pu la mu pu','lo lo me me la pu mu la pu','lo ma la pu','lo me me la pu la pu'): w.sing(a,a,s); assert marked(w,a),s
    for s in('le lom mu le lom mu me me la pu mu pu','lo lo me me la pu mu pu'): assert not w.sing(c,c,s) and not w.t[c].did,s
    for law in('pi lep pi mu mu po po me me la pu mu pu mu mi mu','pi lem peal mu mu lem lem me me la pu mu pu mu mi mu','pi lem peal mu mu po po me me la pu mu pu mu mi mu'):        # a law that lies
        w,r,a,c=killer(); w.sing(c,c,law); w.add(r,pe=3); w.sing(c,c,'lo peal mu'); w.turn(); assert w.t[c].song and not w.t[c].did,law
UNMAKE='me po la mu me la le la li leip li pu'                # a song that isn't the doer becomes without a song, or without form, or stone
MARK2=f'pi {UNMAKE} mu po po {UNMAKE} mu pu mu mi mu'
HAVEN=f'pi {UNMAKE} mu me la mu mi mu'
def wild(*laws,**kw): w,r=room(MARK2,BURN,DIE1,DIE2,DIE3,*laws); a=person(w,r); b=person(w,r,**kw); return w,r,a,b
@test
def unmaking_someone_else_marks_and_nothing_less_does():
    for s in('le lom mu me la pu','le lom mu peal pu','le lom mu leip pu','le lom mu le la mu'):
        for pe in(200,0): w,r,a,b=wild(pe=pe); assert w.sing(a,b,s) and len(w.t[a].did)==1 and not w.t[b].did and w.t[b].borne[0][1]==a,(s,pe)
    w,r,a,b=wild(le=1); w.add(r,pe=9); assert w.sing(a,b,HIT) and len(w.t[a].did)==1
    w,r,a,b=wild(le=1); w.strike(a,b); assert not w.t[b].song and not w.t[a].did
    for s in('lo leip pu','lo me la pu','lo te pa mo mu lo pe pa mo mu pu'): w,r,a,b=wild(); w.t[a].q['te']=3; assert w.sing(a,a,s) and not w.t[a].did,s         # yourself
@test
def born_marked_is_marked():                               # a character made by a marked player. Laws read it like any other mark
    w,r,a,b=wild(); town=w.place(500); w.join(r,town); w.law(town,f'pi lem {UNMAKE} mu mom pu mu me la mu mi mu')
    child=w.add(r,song=True,did=[assemble(UNMAKE)],le=3,pe=200,te=200); assert not w.sing(child,child,'lo mom pu') and w.t[child].at==r and w.sing(b,b,'lo mom pu')
    w.sing(a,b,'ma la lem pu'); new=max(w.t); assert w.t[new].song and not w.t[new].did                          # a person made by a song is born with nothing
NOWAY='pi ma la mom pu mu me la mu mi mu'                  # when nothing becomes a path, refuse
@test
def a_place_can_forbid_new_ways():
    def go(*laws,sings='ma la mom pu',joined=False):
        w,r=room(*laws); a=person(w,r); f=w.add(r,pe=3); n=len(w.t); q=None
        if joined: q=w.place(50); w.join(r,q); n+=1
        ok=w.sing(a,f,sings); return ok,len(w.t)-n,w.t[r].joined,w,a,f
    assert go()[:2]==(True,1); ok,new,j,w,a,f=go(NOWAY); assert not ok and new==0 and j==[] and w.why=='refused' and w.t[a].q['pe']<200 and not w.sing(a,f,'lo mom pu')
    ok,new,j,w,a,f=go(NOWAY,'pi peal leal pu mu ma la mom pu mu mi mu',sings='le lom mu leal pu'); assert ok and len(j)==1 and w.sing(a,f,'lo mom pu')       # the place's own law still opens one
    assert go(NOWAY,joined=True,sings='lo mom pu')[0]                                                             # an old way stays open
    ok,_,j,w,_,_=go('pi mom mom la pu mu me la mu mi mu',joined=True,sings='mo mom la mu'); assert not ok and len(j)==1                                       # and a way can be kept from closing
    assert go(joined=True,sings='mo mom la mu')[2]==[]
@test
def the_world_in_a_law_is_the_place_whose_law_it_is():
    w,r=room(FADE); a=person(w,r); assert w.sing(a,a,'ma la leip peal mu pu'); stone,fire=[i for i in w.t if i>a]; total=w.breath(); air=w.t[r].q['pe']
    w.turn(); assert w.t[fire].q['pe']==0 and w.t[stone].q['pe']==0 and w.t[r].q['pe']==air+1 and w.breath()==total                # a hot stone cools. It doesn't come alive
    castle=World(False); c=castle.place(100); castle.law(c,FADE); hall=castle.place(50,at=c); f=castle.add(hall,pe=5); castle.turn(); assert (castle.t[f].q['pe'],castle.t[hall].q['pe'],castle.t[c].q['pe'])==(4,50,101)
    castle.law(hall,'pi lial pi mu mu ma la leip pu mu mi mu'); castle.add(hall); n=len(castle.t); castle.turn(); assert castle.t[max(castle.t)].at==hall and len(castle.t)==n+1       # and what a law makes is in its place
@test
def only_places_can_be_joined():
    w,r=room(); a=person(w,r); b=person(w,r); x=w.add(r,le=5,pi=1); cell=w.place(9,at=r)
    for f in(x,b,a): assert not w.sing(a,f,'mo le lom mu mu') and w.why=='only places can be joined' and not w.t[r].joined
    assert not w.sing(a,a,'mo leip mu') and not w.sing(a,a,'lo mom pu') and w.sing(a,cell,'mo le lom mu mu') and w.t[r].joined==[cell]
@test
def a_door_can_open_one_way():                              # when a living thing comes into the world whose law this is, refuse
    w,r=room(); q=w.place(100); w.join(r,q); assert w.law(q,'pi lep mo pu mu me la mu mi mu'); a=person(w,r); b=person(w,q)
    assert not w.sing(a,a,'lo mom pu') and w.t[a].at==r and w.sing(b,b,'lo mom pu') and w.t[b].at==r and not w.sing(b,b,'lo mom pu')
@test
def a_place_is_not_a_fire():
    w=World(False); r=w.place(4000); w.law(r,BURN); w.law(r,FADE); q=w.place(500); w.join(r,q); cell=w.place(30,at=r); a=person(w,r); b=person(w,r)
    assert not w.sing(a,b,HIT) and w.t[b].q['le']==3; w.turn(); assert w.t[cell].q['pe']==30
    w=World(True); r=w.place(4000); a=person(w,r); w.sing(a,a,'ma la mo pu'); assert w.t[max(w.t)].place
@test
def both_ends_judge_a_new_way():                           # opened from a place inside, heard by the place around it, and by the place it leads to
    w,r=room(NOWAY); hut=w.add(r,le=1); w.add(hut,pe=5); a=person(w,hut); assert not w.sing(a,a,'ma la mom pu') and not w.t[hut].joined
    w,r=room(); q=w.place(at=r); w.law(q,'pi ma mom pu mu me la mu mi mu'); a=person(w,r); assert not w.sing(a,q,'mo le lom mu mu') and not w.t[q].joined
@test
def a_place_can_ask_a_price_for_a_new_way():               # ten breath, or no way
    TOLL='pi ma la mom pu mu po pe pa te mu mo pe pa te mu pu mu mi mu'; POOR='pi ma la mom pu mu pi po pe pa te mu la mu me la mu mu mi mu'
    def go(pe): w,r=room(TOLL,POOR); a=person(w,r,pe=pe); t=w.breath(); ok=w.sing(a,a,'ma la mom pu'); assert w.breath()==t; return ok,pe-w.t[a].q['pe'],len(w.t[r].joined)
    free=(lambda w_r:(person(*w_r),w_r[0])[1])(room()); free=free.price(2,2,'ma la mom pu'); rich=go(200); poor=go(6); assert rich[0] and rich[1]>=10+free and rich[2]==1 and not poor[0] and poor[2]==0,(free,rich,poor)
@test
def a_song_that_is_not_stone_rests():
    w,r=room('pi me la leip li la ti mu mu pi me la leip li la pe ta mu mu la mu mo pe pa pa mu me la leip li la pe pa pa mu pu mu mu mi mu'); a=person(w,r,pe=5); b=person(w,r,pe=5); w.t[b].q.update(pe=0,pi=1)
    for _ in range(4): w.turn()
    assert w.t[a].q['pe']==8 and w.t[b].q['pe']==0,(w.t[a].q,w.t[b].q)
@test
def running_out_of_breath_is_not_a_death():
    for laws in((MARK,),(MARK2,),(MARK2,HAVEN),(MARK,'pi lem lem la pu mu me la mu mi mu')):
        w,r=room(BURN,DIE1,DIE2,DIE3,REST,*laws); a=person(w,r); b=person(w,r); w.add(r,pe=9); w.t[a].q['pe']=w.price(a,b,HIT)
        assert w.sing(a,b,HIT) and w.t[a].q['pe']==0 and w.t[a].song and not w.t[a].did and w.t[b].q['le']==2,laws                                 # the last breath, spent exactly
        assert not w.sing(a,b,HIT) and w.t[a].song and not w.t[a].did
        w.turn(); w.turn(); w.turn(); assert w.t[a].q['pe']>0 and not w.t[a].did and not w.t[b].did and w.t[a].song,laws                            # and it comes back
    def give(*laws):
        w,r=room(DIE1,DIE2,DIE3,*laws); a=person(w,r,pe=100); b=person(w,r,pe=5); p=w.price(a,b,'lo pe pa pa mu le lom mu pe pa pa mu pu'); w.t[a].q['pe']=p; n=w.sing(a,b,'lo pe pa pa mu le lom mu pe pa pa mu pu'); return n,w.t[a].did,w.t[a].song
    for laws in((MARK2,),(MARK2,HAVEN)): assert not give(*laws)[1] and give(*laws)[2],laws
@test
def a_haven_stops_every_unmaking_but_your_own():
    for s in('le lom mu me la pu','le lom mu peal pu','le lom mu leip pu','le lom mu le la mu'):
        for pe in(200,0): w,r,a,b=wild(HAVEN,pe=pe); q=dict(w.t[b].q); assert not w.sing(a,b,s) and w.t[b].q==q and w.t[b].song and not w.t[a].did,(s,pe)
    w,r,a,b=wild(HAVEN); assert w.sing(a,a,'lo leip pu')
@test
def killing_what_cannot_sing_leaves_no_mark():              # 7
    w,r,a,b=killer(); x=w.add(r,le=1,pe=40,te=40); w.add(r,pe=9); assert w.sing(a,x,HIT) and w.t[x].q['le']==0 and not w.t[a].did
@test
def words_are_named_by_song():
    w,r=room(); a=person(w,r); assert w.sing(a,a,'le leal mu pi la mu, leit mep mu mu'),w.why
    assert assemble('leit la',w.words)==assemble('le leal mu pi la mu la',w.words) and not w.sing(a,a,'le pe mu, leit mep mu mu')
@test
def the_same_everywhere():
    def go(check):
        random.seed(5); w,r=room(BURN,FADE,DIE1,DIE2,REST); w.check=check; a=person(w,r); b=person(w,r); w.add(r,pe=30); S=['le lom mu peal mu','lo peal tu','ma la leip pu','le lom mu leal pu','lo pe pa ta mu le lom mu pe pa ta mu pu','peal leal pu','lo te pa pa mu lo pe pa pa mu pu']
        for _ in range(12): x,y=random.sample([a,b],2); w.sing(x,y,random.choice(S)); w.turn()
        return w.state(),w.steps
    assert go(False)==go(True)                                                  # the second time every run is also done by the pausable machine, step for step
WAY='ma la mom pu'; TRY=' me la mu'                            # a deed that met a refusal
def heard(d,answer): return f'pi {d}{TRY} mu {answer} mu mi mu'
NOTE=heard(WAY,f'po po {WAY}{TRY} mu pu')
@test
def a_refused_song_is_still_answered():                        # the door holds, and it knows who tried
    w,r=room(NOWAY,NOTE); a=person(w,r); b=person(w,r); t=w.breath()
    assert not w.sing(a,a,WAY) and not w.t[r].joined,w.why
    assert w.t[a].did==[assemble(WAY+TRY)] and not w.t[b].did and w.breath()==t,(w.t[a].did,w.why)
    w.sing(a,a,WAY); assert len(w.t[a].did)==1
@test
def a_try_is_not_the_deed():
    w,r=room(NOWAY,NOTE); a=person(w,r); w.sing(a,a,WAY); b=person(w,r)
    def ask(x,d):                                              # a door that stays shut for whoever did that
        q=w.place(50); w.join(r,q); k=len(w.t[r].rules); assert w.law(r,f'pi me {d} mu mom pu mu me la mu mi mu'),w.why
        ok=w.sing(x,q,'lo mo mu lo le lom mu mu pu'); shut=w.t[x].at==r; w.t[x].at=r; del w.t[r].rules[k:]; w.t[r].joined.remove(q); w.t[q].joined.remove(r); return shut
    assert ask(a,WAY+TRY) and not ask(a,WAY) and not ask(b,WAY+TRY)
    w,r=room(f'pi {WAY} mu po po {WAY} mu pu mu mi mu'); a=person(w,r); assert w.sing(a,a,WAY) and w.t[a].did==[assemble(WAY)]
    assert ask(a,WAY) and not ask(a,WAY+TRY)
@test
def a_try_to_kill_is_no_killing():                             # the killer's mark doesn't land for a killing that was refused, and the haven may still remember the try
    for s in('le lom mu me la pu','le lom mu peal pu','le lom mu leip pu'):
        w,r,a,b=wild(HAVEN,MARK2); assert not w.sing(a,b,s) and w.t[b].song and not w.t[a].did,s
        w,r,a,b=wild(HAVEN,MARK2,heard(UNMAKE,f'po po {UNMAKE}{TRY} mu pu')); q=dict(w.t[b].q); assert not w.sing(a,b,s) and w.t[b].q==q and w.t[a].did==[assemble(UNMAKE+TRY)] and not w.t[b].did,(s,w.why,w.t[a].did)
@test
def a_try_can_be_charged_or_struck():
    def go(*laws): w,r=room(NOWAY,*laws); a=person(w,r); t=w.breath(); ok=w.sing(a,a,WAY); assert not ok and not w.t[r].joined and w.breath()==t; return w,a
    w,a=go(); p=200-w.t[a].q['pe']; w,a=go(heard(WAY,'po pe pa te mu mo pe pa te mu pu')); assert 200-w.t[a].q['pe']>=p+10
    w,a=go(heard(WAY,'po leip pu')); assert w.t[a].q['pi']>0
    w,a=go(heard(WAY,'mo po le pa pa mu lu')); assert w.t[a].q['le']==2
    w,a=go(heard(WAY,'ma la peal pu')); assert len(w.t)==3 and w.fire if hasattr(w,'fire') else len(w.t)==3
@test
def a_refused_breaking_can_be_answered():                      # refused before it lands, not after
    D='peal lep lu'
    w,r=room(BURN,f'pi {D} mu me la mu mi mu',heard(D,f'po po {D}{TRY} mu pu')); a=person(w,r); b=person(w,r); w.add(r,pe=9); w.sing(a,b,HIT)
    assert w.t[b].q['le']==3 and w.t[a].did==[assemble(D+TRY)],(w.t[b].q,w.t[a].did,w.why)
@test
def no_try_without_a_refusal():
    w,r=room(NOTE); a=person(w,r); assert w.sing(a,a,WAY) and w.t[r].joined and not w.t[a].did
    w,r=room(NOWAY,NOTE); a=person(w,r); assert not w.sing(a,a,'le pe') and not w.t[a].did; w.sing(a,a,'ma la leip pu'); assert not w.t[a].did
    assert not w.sing(a,a,f'lo {WAY}{TRY} mu pu') and not w.t[a].did               # and nobody can say they tried when they didn't
@test
def a_song_is_paid_whole_or_it_doesnt_happen():                # every breath from none to enough: nobody takes a life and misses the mark by being too tired to wake the law
    w,r,a,b=wild(MARK2); p=w.price(a,b,'le lom mu me la pu'); seen=set()
    for pe in range(0,p+3):
        w,r,a,b=wild(MARK2); w.t[a].q['pe']=pe; t=w.breath(); ok=w.sing(a,b,'le lom mu me la pu'); seen.add(bool(ok))
        assert bool(ok)==(not w.t[b].song)==bool(w.t[a].did)==(pe>=p) and w.breath()==t,(pe,p,ok,w.why,w.t[a].did)
    assert seen=={True,False}
@test
def answers_to_tries_come_to_an_end():
    w,r=room(NOWAY,heard(WAY,WAY),NOTE); a=person(w,r); w.sing(a,a,WAY); assert w.t[a].did
    w,r=room(HAVEN,heard(UNMAKE,'to leip pu')); a=person(w,r); b=person(w,r); w.t[b].rules.append(w.t[r].rules.pop()); p=200-(lambda x:(x.sing(2,3,'le lom mu me la pu'),x.t[2].q['pe'])[1])((lambda x:(person(*x),person(*x),x[0])[2])(room(HAVEN)))
    assert not w.sing(a,b,'le lom mu me la pu') and 200-w.t[a].q['pe']<5*p,(w.t[a].q,p)          # an answer that is refused in its turn is not one more try, or the singer would pay for an endless quarrel
@test
def what_was_tried_on_can_answer_too():                        # the place refuses, and the one who was nearly unmade answers, from its own rule. Someone standing by doesn't hear it
    for carrier,hurt in((1,True),(2,False)):
        w,r=room(HAVEN,heard(UNMAKE,'to po le pa pa mu lu')); a=person(w,r); b=person(w,r); c=person(w,r); w.t[(0,b,c)[carrier]].rules.append(w.t[r].rules.pop())
        assert not w.sing(a,b,'le lom mu me la pu') and w.t[b].song and (w.t[a].q['le']==2)==hurt,(carrier,w.t[a].q)
CURSE='pi to pi mu mu to pe pa pa mu mo pe pa pa mu pu mu'        # etched on a thing: when time passes over this, one breath goes from it to the world
def ETCH(q): return f'le lom mu {q} mu'
def RUB(q): return f'lo le lom mu {q} mu lu'                       # the singer breaks those words on what they face: the same words, sung again
UNRUB='pi ma ma mi mu lu mu me la mu mi mu'                      # when anything breaks the words on anything, refuse
def bones(*laws,words=(CURSE,),**kw):
    w,r=room(BURN,DIE1,DIE2,DIE3,MARK2,*laws); a=person(w,r); x=w.add(r,le=9,pe=60,te=60,song=True)
    for q in words: assert w.sing(a,x,ETCH(q)),w.why
    w.t[a].q.update(pe=200,**kw); return w,r,a,x
@test
def words_can_be_broken_and_the_bone_stays_whole():
    w,r,a,x=bones(); w.turn(); w.turn(); assert w.t[x].q['pe']<60; q=dict(w.t[x].q); t=w.breath()
    assert w.sing(a,x,RUB(CURSE)),w.why
    assert not w.t[x].rules and w.t[x].q==q and w.t[x].song and not w.t[a].did and w.breath()==t          # the words are gone, he isn't, and what they took stays taken
    w.turn(); w.turn(); assert w.t[x].q['pe']==q['pe']
    assert not w.sing(a,x,RUB(CURSE)) and w.why=='no such words there'
@test
def only_the_words_that_are_sung_break():
    O='pi to peal mu mu to pi pa pa mu lu mu'; w,r,a,x=bones(words=(CURSE,CURSE,'pi to peal mu mu me la mu'))
    assert w.sing(a,x,RUB(CURSE)) and len(w.t[x].rules)==2                                          # etched twice, broken once
    assert w.sing(a,x,'lo le lom mu peal tu lu') and [m[0] for m in w.t[x].rules]==[assemble(CURSE)]     # a ward breaks as it was sung: what I face holds against fire
    assert not w.sing(a,x,'lo le lom mu mi mu lu') and len(w.t[x].rules)==1                        # without the words, nothing breaks
@test
def a_place_can_guard_words_and_keep_its_own():
    w,r,a,x=bones(UNRUB); q=dict(w.t[x].q); assert not w.sing(a,x,RUB(CURSE)) and len(w.t[x].rules)==1 and w.t[x].q==q
    w,r,a,x=bones('pi ma ma '+CURSE+' mu lu mu me la mu mi mu',words=(CURSE,'pi to peal mu mu me la mu')); assert not w.sing(a,x,RUB(CURSE)) and w.sing(a,x,'lo le lom mu peal tu lu'),w.why       # or only certain words
    w,r,a,x=bones(); n=len(w.t[r].rules); assert not w.sing(a,x,'lo mo '+BURN[:-6]+' mu lu') and len(w.t[r].rules)==n and w.why=="a place's laws hold",w.why
@test
def words_cannot_guard_words():                                    # or two lines that guard each other could never be broken by anyone
    w,r,a,x=bones(); assert not w.sing(a,x,ETCH('pi ma to mi mu lu mu me la mu')) and w.why=='only a place can guard words',w.why
    w,r,a,x=bones(words=(CURSE,'pi ma to mi mu lu mu to po le pa pa mu lu mu')); assert w.sing(a,x,RUB(CURSE)) and len(w.t[x].rules)==1 and w.t[a].q['le']==2       # they can hit back
@test
def breaking_words_costs_by_their_size():
    def cost(q): w,r,a,x=bones(words=(q,)); e=w.price(a,x,RUB(q)); w2,r2,a2,x2=bones(words=()); return e,w2.price(a2,x2,ETCH(q))
    small=cost('pi to peal mu mu me la mu'); big=cost(CURSE); great=cost(f'pi to pi mu mu {CURSE} mu')
    assert small[0]>small[1] and small[0]<big[0]<great[0] and great[0]-big[0]>=5,(small,big,great)           # it costs more to break than to etch, and more for more words
    q=CURSE; w,r,a,x=bones(); p=w.price(a,x,RUB(q))
    for pe in(1,p//2,p-1,p):
        w,r,a,x=bones(); w.t[a].q['pe']=pe; t=w.breath(); ok=w.sing(a,x,RUB(q)); assert bool(ok)==(pe>=p)==(not w.t[x].rules) and w.breath()==t,(pe,p,w.why)
@test
def breaking_words_is_a_deed():                                    # it can be heard, remembered, and tried
    D='ma ma mi mu lu'
    w,r,a,x=bones(f'pi {D} mu po po {D} mu pu mu mi mu'); assert w.sing(a,x,RUB(CURSE)) and w.t[a].did==[assemble(D)],w.t[a].did
    w,r,a,x=bones('pi peal ma lu mu po po peal ma lu mu pu mu mi mu',f'pi me peal ma lu mu mom pu mu me la mu mi mu'); q=w.place(9); w.join(r,q); w.add(r,pe=9); b=person(w,r); assert w.sing(a,x,HIT) and w.t[a].did==[assemble('peal ma lu')] and not w.sing(a,a,'lo mom pu') and w.sing(b,b,'lo mom pu'),(w.why,w.t[a].did)      # so can any breaking
    w,r,a,x=bones(UNRUB,heard(D,f'po po {D}{TRY} mu pu')); assert not w.sing(a,x,RUB(CURSE)) and len(w.t[x].rules)==1 and w.t[a].did==[assemble(D+TRY)],(w.why,w.t[a].did)
    w,r,a,x=bones('pi ma ma le mu lu mu me la mu mi mu','pi lem lep lu mu me la mu mi mu'); assert w.sing(a,x,RUB(CURSE)),w.why          # a law about breaking bodies says nothing of words
    w,r,a,x=bones(UNRUB); w.add(r,pe=9); assert w.sing(a,x,HIT) and w.t[x].q['le']==8                         # and one about words says nothing of bodies
NEWLAW='pi peal leal mu mu ma la leip pu mu mi mu'                 # a law someone might sing into a place
FROZEN='pi mo mi pu mu me la mu mi mu'                            # when the world takes a law, refuse
DEED='peal ma lu'                                                 # some deed a place can ask for
def holds(w,i,q): return assemble(q[:-6]) in [x[0] for x in w.t[i].rules]
@test
def a_place_can_refuse_new_laws():
    w,r=room(); a=person(w,r); assert w.sing(a,a,NEWLAW) and holds(w,r,NEWLAW)                                   # an open place takes them from anyone
    w,r=room(FROZEN); a=person(w,r); b=person(w,r); n=len(w.t[r].rules); assert not w.sing(a,a,NEWLAW) and len(w.t[r].rules)==n and not w.sing(a,a,FROZEN) and len(w.t[r].rules)==n
    assert w.sing(a,a,'lo peal tu') and w.sing(a,b,ETCH(CURSE)),w.why                                          # words on people and things are another matter
    assert w.law(r,NEWLAW) and holds(w,r,NEWLAW)                                                               # whoever founds it still can
@test
def a_place_can_take_laws_only_from_some():
    ONLY=f'pi mo mi pu mu pi po {DEED} la mu mu me la mu mu mi mu'                                              # when the world takes a law, when the doer hasn't done that, refuse
    w,r=room(ONLY,BURN); a=person(w,r); b=person(w,r); w.t[a].did.append(assemble(DEED)); assert w.sing(a,a,NEWLAW) and holds(w,r,NEWLAW),w.why
    assert not w.sing(b,b,'pi leal peal mu mu ma la leip pu mu mi mu') and w.sing(a,a,'pi leal peal mu mu ma la leip pu mu mi mu')
    w,r=room(f'pi mo mi pu mu pi po {DEED} mu mu me la mu mu mi mu'); a=person(w,r); b=person(w,r); w.t[a].did.append(assemble(DEED)); assert not w.sing(a,a,NEWLAW) and w.sing(b,b,NEWLAW)     # or from anyone but them
@test
def a_place_can_refuse_all_words_or_certain_ones():
    w,r=room('pi ma mi pu mu me la mu mi mu'); a=person(w,r); b=person(w,r)
    for s in(NEWLAW,'lo peal tu',ETCH(CURSE)): assert not w.sing(a,b,s) and len(w.t[r].rules)==1 and not w.t[a].rules and not w.t[b].rules,s
    w,r=room(f'pi ma {CURSE} pu mu me la mu mi mu'); a=person(w,r); b=person(w,r); assert not w.sing(a,b,ETCH(CURSE)) and w.sing(a,a,'lo peal tu') and w.sing(a,a,NEWLAW)
@test
def a_place_inside_answers_for_itself():
    w,r=room(FROZEN); hut=w.place(300,at=r); a=person(w,hut); assert w.sing(a,a,NEWLAW) and holds(w,hut,NEWLAW)   # mo is the place whose law it is
    w,r=room('pi ma mi pu mu me la mu mi mu'); hut=w.place(300,at=r); a=person(w,hut); assert not w.sing(a,a,NEWLAW) and not w.t[hut].rules        # ma is anything inside it too
@test
def a_place_s_own_law_may_add_a_law():                       # how a town can change its laws by something its people do
    w,r=room(FROZEN,'pi peal leip mu mu '+NEWLAW+' mu mi mu'); a=person(w,r); w.add(r,pe=9); s=w.add(r,le=2,pi=1); assert not w.sing(a,a,NEWLAW); w.sing(a,s,'peal leip mu'); assert holds(w,r,NEWLAW),w.why
@test
def someone_can_refuse_to_be_etched():
    w,r=room(); a=person(w,r); b=person(w,r); assert w.sing(b,b,'lo pi to mi pu mu me la mu mu'),w.why
    assert not w.sing(a,b,ETCH(CURSE)) and len(w.t[b].rules)==1
    w.t[a].q['pe']=200; assert w.sing(a,b,RUB('pi to mi pu mu me la mu')) and w.sing(a,b,ETCH(CURSE)),w.why      # but that is words too, and breaks like any others
@test
def adding_a_law_is_a_deed():
    D='mo mi pu'; w,r=room(f'pi {D} mu po po {D} mu pu mu mi mu'); a=person(w,r); assert w.sing(a,a,NEWLAW) and w.t[a].did==[assemble(D)],w.t[a].did
    w,r=room(FROZEN,heard(D,f'po po {D}{TRY} mu pu')); a=person(w,r); assert not w.sing(a,a,NEWLAW) and w.t[a].did==[assemble(D+TRY)],w.t[a].did
@test
def breath_is_never_made_or_lost():                            # whatever is sung, and a place can't pour out its own breath, for it has nobody to pour it into
    w,r=room(); a=person(w,r); q=w.t[r].q['pe']; t=w.breath()
    for s in('te mo leal pu mu','mo leal pu','mo pe la pu'): w.t[a].q['pe']=200; t=w.breath(); ok=w.sing(a,a,s); assert w.breath()==t and w.t[r].q['pe']>=q,(s,w.why)
    assert not w.sing(a,a,'mo leal pu') and w.why=='a place has nobody to give it to',w.why
    random.seed(7); W='ma la mo lo me le pe te pi lom mom leal leip peal lem mep mu mu mu lu pu pu tu pa'.split()
    w,r=room(BURN,FADE,DIE1,DIE2,DIE3); hut=w.place(300,at=r); far=w.place(90); w.join(r,far); a=person(w,r); b=person(w,r); w.add(r,pe=30); w.add(r,le=3,pi=1); snap=w.snapshot(); hits=0
    for _ in range(4000):
        w.restore(snap); snap=w.snapshot(); t=w.breath(); s=' '.join(random.choice(W) for _ in range(random.randint(2,7)))
        try: hits+=bool(w.sing(a,random.choice([b,r,hut,far]),s))
        except Exception as e: raise AssertionError((s,repr(e)))
        assert w.breath()==t,(s,t,w.breath())
    assert hits>50,hits
FIRED='peal ma lu'                                                # a deed: fire broke something
def SEEN(d): return f'{d} to mu'                                  # that deed, or those words, with a watcher
WITNESS=f'pi {FIRED} mu ma {SEEN(FIRED)} pu mu mi mu'             # when that happens, everyone here has watched it
def SHOW(d): return f'le lom mu {SEEN(d)} pu'                     # what I face becomes one who has watched it
def knows(w,i,d): return assemble(SEEN(d)) in w.t[i].did
def crowd(*laws):
    w,r=room(BURN,*laws); w.add(r,pe=9); far=w.place(90); w.join(r,far); return w,r,person(w,r),person(w,r),person(w,r),person(w,far)
@test
def a_witness_remembers_what_they_saw():
    w,r,a,b,c,d=crowd(WITNESS); assert w.sing(a,b,HIT)
    assert knows(w,b,FIRED) and knows(w,c,FIRED) and not knows(w,d,FIRED)                          # everyone who was there, and nobody else
    assert all(assemble(FIRED) not in w.t[i].did for i in(a,b,c,d)) and w.t[c].did==[assemble(SEEN(FIRED))]     # watching is not doing
    w,r,a,b,c,d=crowd(); w.sing(a,b,HIT); assert not w.t[c].did                                      # only where a place keeps such memories
@test
def a_fact_can_be_shown_and_passed_on():
    w,r,a,b,c,d=crowd(); w.t[a].did.append(assemble(FIRED)); assert w.sing(a,b,SHOW(FIRED)),w.why
    assert knows(w,b,FIRED) and not knows(w,c,FIRED) and assemble(FIRED) not in w.t[b].did
    assert w.sing(b,c,SHOW(FIRED)) and knows(w,c,FIRED)                                              # who was shown can show
    assert w.sing(a,c,f'ma {SEEN(FIRED)} pu') and not knows(w,d,FIRED) and not w.sing(a,d,SHOW(FIRED))
@test
def nobody_can_show_what_is_not_so():
    w,r,a,b,c,d=crowd(); assert not w.sing(a,b,SHOW(FIRED)) and not w.t[b].did and w.why=='that never happened',w.why
    for s in(f'lo {SEEN(FIRED)} pu',f'ma {SEEN(FIRED)} pu',f'le lom mu {FIRED} pu',f'lo ma to mu pu'): assert not w.sing(a,b,s) and not any(w.t[i].did for i in(a,b,c,d)),s
    w.t[b].did.append(assemble(FIRED)); assert not w.sing(a,b,SHOW(FIRED)) and not w.sing(a,a,f'lo {SEEN(FIRED)} pu')        # that someone else knows it doesn't help
    w,r,a,b,c,d=crowd('pi lial leal mu mu ma '+SEEN(FIRED)+' pu mu mi mu'); x=w.add(r); y=w.add(r,le=1); w.sing(a,x,'lial leal mu'); assert not w.t[b].did       # nor can a place's law lie
@test
def watching_a_killing_marks_nobody():
    w,r=room(MARK2,f'pi {UNMAKE} mu ma {SEEN(UNMAKE)} pu mu mi mu'); a=person(w,r); b=person(w,r); c=person(w,r); q=w.place(50); w.join(r,q); w.law(q,f'pi lem {UNMAKE} mu mom pu mu me la mu mi mu')
    assert w.sing(a,b,'le lom mu me la pu') and assemble(UNMAKE) in w.t[a].did and w.t[c].did==[assemble(SEEN(UNMAKE))] and w.sing(c,c,'lo mom pu') and not w.sing(a,a,'lo mom pu'),w.why
@test
def words_can_be_read_and_shown():
    w,r,a,b,c,d=crowd(); s=w.add(r,le=5,pi=1); w.sing(c,s,ETCH(CURSE)); assert w.sing(a,s,f'lo {SEEN(CURSE)} pu') and knows(w,a,CURSE),w.why
    assert not w.sing(a,s,f'lo {SEEN("pi to leal mu mu me la mu")} pu')                              # those words are nowhere here
    w.t[a].at=d and w.t[d].at; w.t[a].at=w.t[d].at; assert w.sing(a,d,SHOW(CURSE)) and knows(w,d,CURSE),w.why        # carried to someone who was never there
@test
def being_shown_something_can_be_answered():
    A=f'pi to {SEEN(FIRED)} pu mu to po le pa pa mu lu mu'
    w,r,a,b,c,d=crowd(); w.sing(b,b,f'lo {A} mu'); w.t[a].did+=[assemble(FIRED),assemble(WAY)]; assert w.sing(a,b,SHOW(WAY)) and w.t[a].q['le']==3 and w.sing(a,b,SHOW(FIRED)) and w.t[a].q['le']==2,w.why
    w.sing(a,b,SHOW(FIRED)); assert w.t[a].q['le']==1                                               # showing it again happens again
    w,r,a,b,c,d=crowd(); w.sing(b,b,'lo pi to ma to mu pu mu me la mu mu'); w.t[a].did.append(assemble(FIRED)); assert not w.sing(a,b,SHOW(FIRED)) and not w.t[b].did       # someone who won't listen to anything
@test
def a_believer_can_be_convinced_in_order():                      # two reasons, each etched words; the second rests on the first
    B1='pi to leal mu mu me la mu'; B2='pi to leip mu mu me la mu'; F1,F2=FIRED,WAY
    def go(*facts,knows=(F1,F2)):
        w,r,a,b,c,d=crowd(); w.t[b].at=None; w.t[b].at=r
        A2=f'pi to {SEEN(F2)} pu mu to to {B2} mu lu mu'
        for q in(B1,B2,f'pi to {SEEN(F1)} pu mu to to {B1} mu lu mu',f'pi ma to {B1} mu lu mu to {A2} mu mu'): w.t[b].q['pe']=200; assert w.sing(b,b,f'lo {q} mu'),w.why
        w.t[a].did+=[assemble(k) for k in knows]
        for f in facts: w.t[a].q['pe']=200; w.sing(a,b,SHOW(f))
        return [q for q in(B1,B2) if assemble(q) in [m[0] for m in w.t[b].rules]]
    assert go(F1)==[B2] and go(F1,F2)==[] and go(F2)==[B1,B2] and go(F2,F1)==[B2] and go(F2,F1,F2)==[] and go(F1,F2,knows=(F1,))==[B2]
@test
def patience_can_run_out():                                    # each thing they are shown moves them to the next line, and the last line stops listening
    DEAF='pi to ma to mu pu mu me la mu'; L1=f'pi to ma to mu pu mu to {DEAF} mu mu'; L2=f'pi to ma to mu pu mu to {L1} mu mu'
    w,r,a,b,c,d=crowd(); w.t[a].did.append(assemble(FIRED)); assert w.sing(b,b,f'lo {L2} mu'); o=[]
    for _ in range(4): w.t[a].q['pe']=200; o.append(bool(w.sing(a,b,SHOW(FIRED))))
    assert o==[True,True,False,False],o
@test
def each_call_fills_its_own_thing():                          # three helms in one line are three whole helms, not one and two empty things
    for said,n,inner in(('pe le la mu lo mu pa mo',3,0),('le le pi mu mu lo mu pa mo',6,3)):
        w=World(True); r=w.place(4000); a=person(w,r); had=set(w.t); assert w.sing(a,a,said),w.why
        new=[w.t[i] for i in w.t if i not in had]; assert len(new)==n and all(t.q['le'] or t.q['pe'] for t in new),[(t.at,t.q) for t in new]
        assert len({t.at for t in new if t.at!=r})==inner
def one(k):
    import time,traceback; t=time.time(); f=T[k]
    try: f(); r='pass'
    except Exception as e: r=f"FAIL {type(e).__name__} {str(e)[:160]} line {[x.lineno for x in traceback.extract_tb(e.__traceback__) if 'test_core' in x.filename][-1]}"
    return f.__name__,r,round(time.time()-t,1)
@test
def the_law_that_says_more_wins():
    """A broad law can't unmake what a more exact one made of a thing in the same moment, whichever is older. Of two that say as much, the older wins."""
    STONE='pi le peal mu mu le leip pu mu mi mu'; STAYS='pi leal peal mu mu leal leal pu mu mi mu'; HARDENS='pi leal peal mu mu leal leip pu mu mi mu'
    def burn(*laws):
        w,r=room(*laws); a=person(w,r); x=w.add(r,le=1); w.add(r,pe=3); assert w.sing(a,x,'le lom mu peal mu'),w.why; return w.t[x].q['pi']>0
    assert burn(STONE) and burn(HARDENS) and not burn(STAYS)
    assert not burn(STONE,STAYS) and not burn(STAYS,STONE)          # careful wording beats a broad law
    assert burn(HARDENS,STAYS) and not burn(STAYS,HARDENS)          # and age settles the rest
@test
def a_refusal_that_says_more_holds_against_a_broader_law():
    """A later, broader law can't get past an earlier one that says more, also when that one is a refusal. Nor can a broad refusal hold back a law that says more."""
    STONE='pi le peal mu mu le leip pu mu mi mu'; STAYS='pi leal leip pu mu me la mu mi mu'
    def burn(*laws):
        w,r=room(*laws); a=person(w,r); x=w.add(r,le=3); w.add(r,pe=3); p=w.t[a].q['pe']; total=w.breath(); assert w.sing(a,x,'le lom mu peal mu'),w.why; assert w.breath()==total; return w.t[x].q['pi'],w.t[x].q['le'],p-w.t[a].q['pe']
    assert burn(STONE)[0]==1 and burn(STAYS,STONE)[0]==0 and burn(STONE,STAYS)[0]==0
    assert burn(STAYS,STONE)[2]>=burn(STONE)[2]                       # whoever's song it was pays for the asking
    WHOLE='pi ma ma lu mu me la mu mi mu'                            # when anything breaks anything, refuse
    for laws in((WHOLE,BURN),(BURN,WHOLE)): assert burn(*laws)[1]==2    # the law about fire says more, whichever was sung first
    w,r=room(BURN,WHOLE); a=person(w,r); x=w.add(r,le=3); assert not w.sing(a,x,'le lom mu lo lu') and not w.sing(a,x,'lo le lom mu lu') and w.t[x].q['le']==3      # and a singer is still refused
@test
def a_flame_can_be_kept_by_law():
    EVER='pi peal peal la pu mu me la mu mi mu'                       # when a fire becomes no fire, refuse
    def left(*laws):
        w,r=room(*laws); f=w.add(r,pe=3); total=w.breath(); [w.turn() for _ in range(9)]; assert w.breath()==total; return w.t[f].q['pe']
    bare=lambda l:exact(assemble(l[:-6])); assert bare(EVER)==bare(FADE) and left(FADE)==0 and left(EVER,FADE)==1 and left(FADE,EVER)==0      # they say as much, so the older holds
@test
def or_lets_more_through_and_neither_does_not():
    x=lambda s:exact(assemble(f'pi {s} mu me la mu'))
    assert x('ma')==0<x('peal')<x('peal leip mu') and x('peal leal li')==x('peal') and x('le pe li la')>x('le pe mu la') and x('le la')==x('le')
    assert exact(assemble('pi peal mu pi peal mu me la mu mu'))==x('peal')          # saying it twice adds nothing
@test
def a_sanctuary_stops_a_strangers_fire_and_not_a_blade():
    def dead(how):
        w,r=room(HAVEN,BURN,DIE1,DIE2,DIE3); a=person(w,r); b=person(w,r,le=1); w.add(r,pe=3)
        w.strike(a,b) if how=='blade' else w.sing(a,b,'le lom mu peal mu') if how=='fire' else w.sing(b,b,'lo peal mu'); assert w.t[b].song==(w.t[b].q['le']>0); return not w.t[b].song
    assert not dead('fire') and dead('blade') and dead('own')
@test
def opening_a_space_has_one_price_and_it_is_the_new_space_s_room():
    for song in('ma la mom pu','ma la mo pu'):           # a way beside this space, and a space inside it
        w,r=room(); w.opening=128; w.free=False; a=person(w,r); x=w.add(r,le=2); tot=w.breath(); b=w.t[a].q['pe']
        assert w.sing(a,x,song),w.why
        n=[i for i,t in w.t.items() if t.place and i!=r]; assert len(n)==1,(song,n); q=w.t[n[0]].q; assert q['te']==128==q['pe'] and b-w.t[a].q['pe'] in range(128,132) and w.breath()==tot,(song,q,b-w.t[a].q['pe'])
        before=w.t[a].q['pe']; assert before<128 and not w.sing(a,x,'ma la mom pu') and w.why=='not enough breath' and w.breath()==tot and w.t[a].q['pe']>before-5 and sum(t.place for t in w.t.values())==2
    w,r=room('pi ma la mom pu mu me la mu mi mu'); w.opening=128; w.free=False; a=person(w,r); tot=w.breath(); assert not w.sing(a,a,'ma la mom pu') and w.why=='refused' and w.t[a].q['pe']>190 and w.breath()==tot      # refused, and the price comes back
@test
def a_law_that_opens_a_way_has_the_space_pay():
    for air in(4000,50):
        w=World(); r=w.place(air); assert w.law(r,'pi peal leal pu mu ma la mom pu mu mi mu'); w.opening=128; w.t[r].q['te']=500; a=person(w,r); f=w.add(r,pe=1); tot=w.breath(); assert w.sing(a,f,'peal leal pu') and w.t[a].q['pe']>160 and w.breath()==tot
        assert bool(w.t[r].joined)==(air==4000)
@test
def a_law_makes_its_own_room():
    L1='pi le peal mu mu peal le le pa pa mu lu mu mi mu'; n=runes(assemble(L1[:-6])); assert n==19
    w,r=room(); w.opening=128; w.free=False; w.t[r].q['te']=500; a=person(w,r); tot=w.breath(); te=w.t[r].q['te']
    assert w.law(r,L1) and w.t[r].q['te']==te+n and w.breath()==tot                                        # a founder pays nothing
    b=w.t[a].q['pe']; s=w.spent; assert w.sing(a,a,L1.replace('pa pa','pa ta')) and w.t[r].q['te']==te+2*n and b-w.t[a].q['pe'] in range(n,n+8) and w.breath()==tot and w.spent>n*1024
    w.t[r].q['te']=1000; b=w.t[a].q['pe']; assert w.sing(a,a,L1.replace('pa pa','pa mo')) and b-w.t[a].q['pe']>=n and w.t[r].q['te']==1000+n      # also where there is room already
    w.t[a].q['pe']=n; tot=w.breath(); k=len(w.t[r].rules); assert not w.sing(a,a,L1.replace('pa pa','pa lo')) and w.why=='not enough breath' and len(w.t[r].rules)==k and w.t[r].q['te']==1000+n and w.t[a].q['pe']>n-8 and w.breath()==tot
    assert w.sing(a,a,'lo '+L1[:-6]+' mu'),w.why                                                           # words on a person cost no room
@test
def a_law_that_is_held_back_buys_nothing():
    w,r=room('pi ma mi pu mu me la mu mi mu'); w.opening=128; w.free=False; te=w.t[r].q['te']=500; a=person(w,r); b=w.t[a].q['pe']; tot=w.breath()
    w.sing(a,a,'pi le peal mu mu peal le le pa pa mu lu mu mi mu'); assert len(w.t[r].rules)==1 and w.t[r].q['te']==te and b-w.t[a].q['pe']<12 and w.breath()==tot,(w.why,w.t[r].q)
@test
def a_song_too_great_for_a_space_stretches_it():
    def at(te,pe=200,laws=()):
        w,r=room(*laws); w.opening=128; w.free=False; w.t[r].q['te']=te; a=person(w,r,pe=pe); return w,r,a,w.breath()
    w,r,a,tot=at(1000); assert w.sing(a,a,'ma la leal pu') and w.t[r].q['te']==1000; work=w.spent; cost=200-w.t[a].q['pe']; assert work>1024 and w.t[r].used==work and w.breath()==tot       # room enough: nothing more is paid
    w.turn(); assert w.t[r].used==0
    w,r,a,tot=at(0); more=-(-work//1024); assert w.sing(a,a,'ma la leal pu') and w.t[r].q['te']==more and 200-w.t[a].q['pe'] in(cost+more,cost+more+1) and w.breath()==tot,(more,w.t[r].q,w.t[a].q)       # no room at all: all of it is stretched
    w,r,a,tot=at(1); assert w.sing(a,a,'ma la leal pu') and w.t[r].q['te']==1+-(-(work-1024)//1024)
    te=w.t[r].q['te']; assert w.sing(a,a,'ma la leal pu') and w.t[r].q['te']>te; w.turn(); te=w.t[r].q['te']                                               # the second song of a turn finds the room taken
    w,r,a,tot=at(0,cost+more-1); assert not w.sing(a,a,'ma la leal pu') and w.why=='out of breath' and w.t[r].q['te']==0 and w.breath()==tot and w.t[r].used>0       # not enough for both the song and its room
    L1='pi le peal mu mu peal le le pa pa mu lu mu mi mu'; w,r,a,tot=at(0); assert w.law(r,L1) and w.t[r].q['te']==19 and w.sing(a,a,'ma la leal pu') and w.t[r].q['te']==19+-(-w.spent//1024)       # the room of its laws is theirs
    w,r,a,tot=at(0); w.opening=0; assert w.sing(a,a,'ma la leal pu') and w.t[r].q['te']==0==w.t[r].used
@test
def more_room_costs_a_breath_each():
    for on,song in(('a','lo te pa ti pa ti mu'),('r','mo te pa ti mu')):
        w,r=room(); w.free=False; a=person(w,r); i=dict(a=a,r=r)[on]; w.t[a].q['te']=300; tot=w.breath(); had=w.t[i].q['te']; b=w.t[a].q['pe']; ok=w.sing(a,a,song); new=w.t[i].q['te']-had; assert ok and w.breath()==tot and b-w.t[a].q['pe'] in range(new,new+4) and new>0,(on,w.why,new,b-w.t[a].q['pe'])
@test
def spaces_grow_with_time_and_wake_nobody():
    w,r=room('pi ma te mu mu ma la leip pu mu mi mu'); a=person(w,r); d=w.place(5); w.grows=10; st=[(w.t[i].q['te'],len(w.t)) for i in(r,d)]; te=w.t[a].q['te']
    for k in range(35): w.turn()
    assert [(w.t[i].q['te'],len(w.t)) for i in(r,d)]==[(x+3,n) for x,n in st] and w.t[a].q['te']==te
    w.grows=0; w.turn(); assert w.t[d].q['te']==st[1][0]+3
if __name__=='__main__':
    from multiprocessing import Pool
    want=[k for k,f in enumerate(T) if not [a for a in sys.argv[1:] if a!='calls'] or any(a in f.__name__ for a in sys.argv[1:])]
    with Pool() as p: o=list(p.imap_unordered(one,want,chunksize=1))
    for n,r,s in sorted(o): print(r[:4],n,s,r[4:])
    print(sum(r=='pass' for _,r,_ in o),'of',len(want))
