# Known issues in the original game

These were found by reading `src/MUD2.BAS`; the game itself was not compiled or run. Numbers in brackets are source lines.

## Ownership to settle before publishing

- `undeadspeak.wav` and `zombiespeak.wav` carry the embedded engineer name "Glenn Stafford" and dates in 1995. He is known for his work on Blizzard's Warcraft games, so these are probably samples from one of them. The origin of the other sounds and the music was not established.
- Some names match other games: Terenas and Tol Barad (Warcraft), garland and kuja (Final Fantasy). These matches are from memory and were not looked up.
- No licence file was found in the repository.

## Content that cannot be reached

- **Zombie Dragon.** It is the tenth entry in a table rolled from 1 to 9 [7304, 7363].
- **Avenger Sword +7.** The Wight Lord needs the jade skull, which can only be stolen from Necrotalia in the last fight, so he can be met only from a save made after the ending. Beating him then sets the socket to 3, while picking up the sword requires 1 [3106-3128].
- **Five rune spells** repeat the runes of an earlier spell. They are marked `unreachable` in `magic/rune-spells.json`.
- **Levels above 17.** There is no rule from 17 to 18, nor from 22 to 23.
- **Hard difficulty** at character creation. The options menu stores 2 and character creation tests for 3 [8219-8389].
- **The bosses' fifth moves**, the familiar spell Fira and the cat's quick attack.
- **36 items** have no way to be obtained, including most body armour, the higher swords and shields, and the Mythril Dwarven Helm.

## Rules that do not do what they appear to

- High dexterity makes dodging harder: it is subtracted from a roll that must be high [7177-7179, and the same in the other fights].
- Magic lowers the ordinary enemy's hitpoints, not the separate totals the two bosses use.
- Kick and punch kill an ordinary enemy outright about half the time.
- Enemy strength and speed bonuses are stored but not used in the fight calculations.
- The rune spell pos-uch-sho kills the player, and several others kill the enemy at once.
- Saves leave out whether the Sword +2 has been taken, and store `A14Key2%` where the game uses `A14Key1%` [11328, 13812].
- Clearing the story flags after the ending also clears the player's class.
- The FreeBASIC port dropped `DEFINT A-Z`, so some names written without `%` may now be separate variables, such as `XanathusFleeTime` [14320].

## Contradictions in the story

- The world is Forgaia in the opening and Fargaia at its end and in the save messages [470, 10887, 10898].
- It is home to "humans and elves", then to "humans and dwarves" [10894, 10898].
- Spelling varies between daemons and demons, and between orcs and orks.
- The opening calls the player a boy whichever sex is chosen.
- Sir Jacob is pinned by a magic field before the final fight and never mentioned again.
- The archangel's last words point back to Helmsburg, where nothing follows.
- A shrine room's text puts the pool of blood to the east, but its exit is to the west [2929].

## Where the map and the code disagree

The packages follow the code in every case. All the other connections on `world/map.drawio.png` match it.

| Rooms | Map | Code |
| --- | --- | --- |
| Encampment (230) and Below the Platform (990) | One way, down from the Encampment | Both ways, by using the chaos star after reading the pillar inscription. It is a command, not an exit. |
| Raised Platform (880) and Below the Platform (990) | Both ways | Down only, once the gem puzzle is solved. The text says the lift cannot be made to go back up. |
| Below the Platform (990) and Summoning Necrotalia (1000000) | Both ways | In only. Going south from there starts the final confrontation. |
| Dungeon Cells 370 and 390 | 370 is west, 390 is east | 370 is east, 390 is west [1855-1857]. `layout.json` follows the code. |

Two labels on the map also differ from the code. The Watch Tower beside room 740 is numbered 780, but the code calls it 790. Summoning Necrotalia is numbered 100000, but the code uses 1000000. The package spells "The Firey Pit" as "The Fiery Pit".

## Linked content to change together

The capitalised words in the platform symbol text (Hatred, Darkness, Death, Evil, Xanathus, Necromancer, Fire, Necrotalia) are the clue to the gem order. If that text is rewritten, update `world/puzzles.json` too.
