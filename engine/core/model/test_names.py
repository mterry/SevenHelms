"""From the review of 2027-01-01. Naming makes the thing. A thing stays what it was sung as. Calling is an impulse that a law of the space must support."""
from test_core import *
T.clear()
NAME=lambda d,w:f'{d} {w} mep mu mu'
ICE='leal pi mu'; IRON='leip ti mu'
def made(w,had): return [i for i in w.t if i not in had]
def sung(w,a,r,s): had=set(w.t); assert w.sing(a,r,s),(s,w.why); return made(w,had)
@test
def naming_makes_the_thing():
    w,r=room(); w.words={}; a=person(w,r); x,=sung(w,a,r,NAME('pe le la mu','peal').replace('mep mu mu','me mu mu')); assert w.t[x].q['pe']==1 and w.ask(a,x,'peal')
    assert w.sing(a,a,'peal lo mu') and not w.sing(a,a,NAME('pe le la mu','peal').replace('mep mu mu','me mu mu')) and len(w.t)==3                  # and then it is there to be found, and a name is given once
@test
def naming_what_isnt_a_thing_only_names():
    w,r=room(); w.words={}; a=person(w,r)
    for d,n in(('me pe mu','mep'),('lo mo mu','lom'),('pi le mu','piel'),('le ma mu','leam'),('le me pe mu mu la','mual')): assert sung(w,a,r,NAME(d,n).replace('mep mu mu','me mu mu'))==[] and n in w.words,(d,w.why)
@test
def naming_a_path_opens_it():
    w,r=room(); w.words={}; a=person(w,r); assert sung(w,a,r,NAME('mo mo mu','mom').replace('mep mu mu','me mu mu')) and w.t[r].joined and w.sing(a,a,'lo mom pu') and w.t[a].at!=r
@test
def naming_a_deed_does_it():                                      # a tree, broken, is the soul of wood
    w,r=room(); a=person(w,r); sung(w,a,r,NAME('le pe mu pi mu','peip')); x,=sung(w,a,r,NAME('lo peip lu','peul')); assert w.ask(a,x,'peul') and not w.ask(a,x,'peip')
@test
def a_ring_is_not_water():
    w,r=room(); a=person(w,r); ring,=sung(w,a,r,NAME('le le mu','lel')); water,=sung(w,a,r,'ma la leal pu')
    assert w.t[ring].q==w.t[water].q                                                                             # the same four amounts
    assert w.ask(a,ring,'lel') and not w.ask(a,ring,'leal') and w.ask(a,water,'leal') and not w.ask(a,water,'lel')
    assert w.law(r,'pi peal leal mu mu ma la lial pu mu mi mu'); f=w.add(r,pe=3); n=len(w.t); assert w.sing(a,ring,'peal le lom mu mu') and len(w.t)==n and w.sing(a,water,'peal le lom mu mu') and len(w.t)==n+1       # a law about water doesn't hear the ring
@test
def one_kind_can_be_another():
    w,r=room(); a=person(w,r); mud,=[i for i in sung(w,a,r,NAME('leal leip mu','leum')) if w.t[i].at==r]; plant=[i for i in sung(w,a,r,NAME('leum pe mu','muep')) if w.t[i].at==r][0]; p=sung(w,a,r,'ma la lem pu')[0]
    assert w.ask(a,mud,'leal') and w.ask(a,plant,'lep') and w.ask(a,p,'lep') and not w.ask(a,plant,'leal') and not w.ask(a,plant,'lem')
@test
def iron_ice_and_stone():
    w,r=room(); a=person(w,r); ice,=sung(w,a,r,NAME(ICE,'tial')); stone,=sung(w,a,r,'ma la leip pu'); iron,=sung(w,a,r,NAME('leip leip mu','toil')) [:1] if 0 else sung(w,a,r,NAME('le le mu pi mu pe la mu','toil'))
    was=lambda x:[n for n in('leip','leal','tial','toil') if w.ask(a,x,n)]; assert [was(x) for x in(stone,ice,iron)]==[['leip'],['leip','tial'],['leip','toil']],[was(x) for x in(stone,ice,iron)]
    water,=sung(w,a,r,'ma la leal pu'); assert was(water)==['leal'] and w.sing(a,water,'le lom mu pi mu') and was(water)==['leip','tial'] and w.sing(a,water,'le lom mu pi la mu') and was(water)==['leal'],was(water)      # water given time is ice, and melts
@test
def becoming_changes_what_it_is():
    w,r=room(); a=person(w,r); x,=sung(w,a,r,NAME('le le mu','lel')); assert w.sing(a,x,'le lom mu leal pu') and w.ask(a,x,'leal') and not w.ask(a,x,'lel'),w.why
    w.law(r,'pi leal peal pu mu ma la lial pu mu mi mu'); n=len(w.t); assert w.sing(a,x,'le lom mu peal pu') and len(w.t)==n+1 and w.ask(a,x,'peal')
@test
def the_dead_are_not_water():
    w,r=room(); a=person(w,r); p,=sung(w,a,r,'ma la lem pu'); w.t[p].q['pe']=0; w.t[p].song=False; assert not w.ask(a,p,'leal') and not w.ask(a,p,'lem') and w.ask(a,p,'le')
@test
def a_shard_is_stone_and_wood_isnt():
    w,r=room(); a=person(w,r); s,=sung(w,a,r,'ma la leip pu'); c,=sung(w,a,s,'lo le lom mu lu'); assert w.ask(a,c,'leip')
    t,=sung(w,a,r,NAME('le pe mu pi mu','peip')); c,=sung(w,a,t,'lo le lom mu lu'); assert not w.ask(a,c,'leip') and w.ask(a,c,'lo peip lu')
@test
def what_was_never_sung_goes_by_its_amounts():                    # as before
    w,r=room(); a=person(w,r); x=w.add(r,le=1); assert w.ask(a,x,'leal') and w.ask(a,x,'le le mu')
COME=lambda x:f'pi {x} la mu ma la {x} pu mu mi mu'          # when there is no such thing, and someone calls for it, it comes
@test
def calling_is_an_impulse():
    def go(*laws,song='peal le lom mu mu',things=()):
        w=World(True); r=w.place(4000); w.root=r; 
        for l in laws: assert w.law(r,l),l
        a=person(w,r); s=w.add(r,le=3,pi=1)
        for k in things: w.add(r,**k)
        n=len(w.t); ok=w.sing(a,s,song); return bool(ok),len(w.t)-n,w.why
    assert go()==(False,0,'nothing here brings it')                                                                # nobody's law supports fire
    assert go(COME('peal'))[:2]==(True,1) and go(COME('leal'))[:2]==(False,0) and go(COME('ma'))[:2]==(True,1),(go(COME('peal')),go(COME('leal')),go(COME('ma')))
    assert go(COME('ma'),'pi ma la peal pu mu me la mu mi mu')[:2]==(False,0)                                      # a space that forbids fire still forbids it
    assert go(things=[dict(pe=3)])[:2]==(True,0)                                                                   # fire that is already here just answers
@test
def the_singer_pays_for_what_comes():
    w=World(True); r=w.place(4000); w.law(r,COME('peal')); a=person(w,r); s=w.add(r,le=3,pi=1); p=w.price(a,s,'peal le lom mu mu'); assert w.sing(a,s,'peal le lom mu mu') and w.price(a,s,'peal le lom mu mu')<p          # the singer pays for the coming
@test
def a_name_sung_alone_calls_the_thing():                          # it hears, and nothing else happens to it or to anyone
    w,r=room('pi leal lem mu mu ma la lial pu mu mi mu'); a=person(w,r); b=person(w,r); q=dict(w.t[b].q); assert not w.sing(a,b,'leal') and w.t[b].q==q,w.why      # no water here, and nobody is drained
    x,=sung(w,a,r,'ma la leal pu'); q=dict(w.t[x].q); n=len(w.t); assert w.sing(a,b,'leal') and len(w.t)==n+1 and w.t[x].q==q,(w.why,len(w.t)-n)
    w=World(True); r=w.place(4000); w.law(r,COME('ma')); a=person(w,r); x,=sung(w,a,a,'leal'); assert w.ask(a,x,'leal') and sung(w,a,a,'leal')==[]                                # the first call brings it, the next finds it
FEEL=lambda s:f'{s} mi to mu mu'; OFFER=lambda s:f'{s} mi te mu mu'
@test
def a_song_can_be_felt_before_it_is_sung():
    def at(pe,te=200): w,r=room(BURN,DIE1,DIE2,DIE3); a=person(w,r,pe=pe,te=te); b=person(w,r); w.add(r,pe=9); return w,a,b
    n=runes(assemble(HIT))
    w,a,b=at(200); t=w.breath(); assert w.sing(a,b,FEEL(HIT)) and w.t[b].q['le']==3 and w.breath()==t; f=w.felt; p=w.t[a].q['pe']; assert 200-p<=n and w.sing(a,b,HIT) and p-w.t[a].q['pe']==f['costs'] and f['enough'],(f,p,w.t[a].q)
    w,a,b=at(30); assert w.sing(a,b,FEEL(HIT)) and w.felt['costs']>30 and not w.felt['enough'] and w.t[a].q['te']==200                 # they can hold it, and haven't got it now
    w,a,b=at(20,20); assert w.sing(a,b,FEEL(HIT)) and w.felt is None                                                         # more than they can hold, and that is all they feel
    w,a,b=at(20); assert w.sing(a,b,OFFER(HIT)) and w.felt['capacity']==w.felt['costs']-w.t[a].q['pe'] and w.t[a].q['te']==200        # what it would take from them, if they gave it
    w,a,b=at(3); assert not w.sing(a,b,FEEL(HIT))                                                                    # feeling has a price of its own, a breath a rune
KEY_='pi to pi mu mu leip mu'
@test
def a_law_can_ask_which_words_someone_carries():                  # a permission that can be taken back
    w,r=room(f'pi ma la mom pu mu pi po {KEY_} mu la mu me la mu mu mi mu'); a=person(w,r); b=person(w,r)
    may=lambda i:(lambda s:(bool(w.sing(i,i,'ma la mom pu')),w.restore(s))[0])(w.snapshot())
    assert not may(a) and not may(b) and w.sing(a,b,f'le lom mu {KEY_} mu') and may(b) and not may(a),w.why
    w.t[a].q['pe']=200; assert w.sing(a,b,f'lo le lom mu {KEY_} mu lu') and not may(b) and w.ask(a,b,f'lem {KEY_} mu la')
@test
def a_new_space_is_heard():
    w,r=room('pi ma la mo pu mu me la mu mi mu'); a=person(w,r); n=len(w.t); assert not w.sing(a,a,'ma la mo pu') and len(w.t)==n and w.sing(a,a,'ma la leip pu') and w.sing(a,a,'ma la mom pu')        # a room inside, not a way out
    w,r=room('pi ma la mom pu mu me la mu mi mu'); a=person(w,r); assert w.sing(a,a,'ma la mo pu') and not w.sing(a,a,'ma la mom pu')
@test
def giving_breath_is_a_deed():
    GIVE='lo pe pa te mu le lom mu pe pa te mu pu'; D='po pe pa te mu me pe pa te mu pu'
    w,r=room(f'pi {D} mu ma {D} to mu pu mu mi mu'); a=person(w,r); b=person(w,r,pe=5); c=person(w,r); assert w.sing(a,b,GIVE) and assemble(D+' to mu') in w.t[c].did and w.t[b].q['pe']>=15,w.why
    w,r=room(f'pi {D} mu ma {D} to mu pu mu mi mu'); a=person(w,r); b=person(w,r,pe=5); c=person(w,r); assert w.sing(a,b,GIVE.replace('te','pa')) and not w.t[c].did       # one breath isn't ten
@test
def words_on_a_doer_can_hold_their_hand():                        # a charm: you can't raise a hand against me
    w,r=room(BURN); a=person(w,r); b=person(w,r); c=person(w,r); assert w.sing(a,b,'le lom mu pi to lo lu mu me la mu mu'),w.why
    assert not w.sing(b,a,'lo le lom mu lu') and w.t[a].q['le']==3 and w.sing(b,c,'lo le lom mu lu') and w.t[c].q['le']==2 and w.sing(c,a,'lo le lom mu lu'),w.why
@test
def what_the_world_takes_is_said_too():                          # a burnt tree is fire, a dead fire is air, and nobody had to sing it
    w,r=room(BURN,FADE); a=person(w,r); x=[i for i in sung(w,a,r,'ma la leal leip mu pu') if w.t[i].at==r][0]
    for s in('le lom mu pe mu','le lom mu pi mu'): w.t[a].q['pe']=200; assert w.sing(a,x,s)
    f=w.add(r,pe=3); w.t[a].q['pe']=200; assert not w.ask(a,x,'peal') and w.ask(a,x,'lep') and w.sing(a,x,'le lom mu peal mu'),w.why
    assert w.t[x].q['le']==0 and w.t[x].q['pe']==1 and w.ask(a,x,'peal') and w.ask(a,x,'peal leip mu') and not w.ask(a,x,'lep')          # fire, holding stone
    for _ in range(3): w.turn()
    assert w.t[x].q['pe']==0 and w.ask(a,x,'lial') and not w.ask(a,x,'peal')
@test
def a_body_is_not_water_or_stone():
    w,r=room(DIE1); a=person(w,r); p,=sung(w,a,r,'ma la lem pu'); w.law(r,'pi lem pi mu mu lem pe pa pa mu mo pe pa pa mu pu mu mi mu'); w.turn(); assert w.t[p].q['pe']==0 and not any(w.ask(a,p,n) for n in('leal','leip','lem','lep','lial'))
@test
def a_law_is_read_once_when_it_is_taught():                     # whoever teaches it pays for the reading, and nobody who wakes it pays for that again
    L_='pi me po la mu me la le la li leip li pu mu po po me po la mu me la le la li leip li pu mu pu mu mi mu'; read=World().read; c=World().core[1]
    w,r=room(); a=person(w,r); q=assemble(L_,w.words)[1][0]; b=w.t[a].q['pe']; assert w.sing(a,a,L_); k=read(c,q)[1]; assert b-w.t[a].q['pe']>=k//UNIT>5
    w.steps=0; w.wake(r,q,a,a,(2,a,(r,[3,200,200,0],True,[],[])),True); once=w.steps; w.steps=0; w.wake(r,q,a,a,(2,a,(r,[3,200,200,0],True,[],[])),False); assert w.steps==once+k and once<k//3,(once,k)
@test
def nobody_can_teach_a_law_too_long_to_read():                  # it would never be heard, so it is refused when it is taught, not silently deaf
    w,r=room(); w.free=True; a=person(w,r); long=' '.join(['peal leip mu leal mu lem mu']+['le pe li la leal leip mu mu li']*400); assert not w.sing(a,a,f'pi {long} leal mu mu me la mu mi mu') and w.why=='too long to learn' and not w.t[r].rules,w.why
if __name__=='__main__':
    for k in range(len(T)): n,r,s=one(k); print(r[:4],n,s,r[4:])
