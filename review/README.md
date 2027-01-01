# Reviewing a change

Tests can say that a change works. Only a person can say that it belongs. So work goes to `rebuild-claude-staging` once its tests pass, and nothing goes from there to `rebuild-claude` until the person who decides has looked at it.

The page reads from the top down: the architecture (`architecture.json`), the language (`language.json`), and the First Song in runes as the proof of both (`first-song.json`), with what is given, what each step proves and where the gaps are. Single changes come last. `engine/tests/matches_the_model.rs` sings the whole song in the engine and checks every step that is called proved.

1. Every pull request comes with a file in `changes/`: what changed in plain words, which principles it touches and how, songs to play, the tests behind it, and what its maker isn't sure of.
2. `python3 review/review.py make origin/rebuild-claude origin/rebuild-claude-staging <folder>` plays those songs on the version before and the version after, takes pictures, runs every test, and makes one page to read on a phone. Nobody writes the results by hand.
3. The person goes through the page, says "It belongs" or "Not yet" to each change, and gives the final word.
4. Only then, `review.py approve` writes down the fingerprint of exactly those files. If any file changes afterwards, the approval no longer counts.

`principles.json` holds the principles. Some are guarded by tests, and some, like the voice of the prose, can only be judged by reading.

On GitHub, the `review` check fails for a pull request into staging that explains nothing, and for a pull request into `rebuild-claude` that nobody approved. The check can't know who wrote the approval. It is a seatbelt, not a lock.
