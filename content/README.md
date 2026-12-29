# Seven Helms content packages

The content of the original game, taken out of `src/MUD2.BAS` and stored as plain JSON. Nothing here depends on BASIC or on any engine.

| Package | Holds |
| --- | --- |
| `world/` | 70 rooms in 6 regions, their map positions, exits, room objects and their commands, story flags, the gem puzzle |
| `story/` | 18 scenes, dialogue, lore texts, characters, places, ambient text |
| `items/` | 66 items and Samael's shop |
| `bestiary/` | 20 enemies, how they fight, random encounter tables |
| `magic/` | runes, the 100 rune spells, familiars and their spells |
| `rules/` | classes, attributes, levels, combat actions |
| `audio/` | music and sound list, with copies of the files from `assets/` |
| `interface/` | menus, prompts and system messages |

Each package has a `manifest.json` naming its files, the packages it refers to and the source commit it came from.
Two other files matter: [`KNOWN-ISSUES.md`](KNOWN-ISSUES.md) lists the original's bugs, unreachable content and contradictions, and `corrections.json` lists the repaired words.

## How the data works

**Ids.** Everything is referred to by a lower-case id such as `throne-room` or `sword-plus-1`. Treat ids as permanent and change names instead.

**Map.** `world/map.drawio` is the map of the game, corrected to match the code. Edit it in draw.io, then export it over `world/map.drawio.png` so the picture stays current; the check below reads only the drawing. Each box holds the room's line number in the source and its name. An arrow means the player can travel that way, by an exit, by using the chaos star, or on the lift under the raised platform. The code only numbers its rooms, so the names come from the map. Names repeat (there are four Watch Towers), so use ids to tell rooms apart. `world/layout.json` holds each room's position on the map.

**Source.** `source.lines` gives the first and last line in `src/MUD2.BAS` that an entry came from.

**Placeholders.** Text may contain `{player}`, `{enemy}`, `{familiar}`, `{damage}`, `{item}` and similar, to be filled in by the engine.

**Conditions** (`when`, and inside `all` and `not`):

| Form | True when |
| --- | --- |
| `{"flag": id, "is": value}` | the flag has that value; flags and their allowed values are in `world/flags.json` |
| `{"has": item}` | the player carries the item |
| `{"itemsHere": item, "atLeast": n}` | at least that many are left in the room |
| `{"all": [...]}`, `{"not": ...}` | all hold; it does not hold |

**Effects** run in order. Room, story and shop effects are `setFlag`/`to`, `give`, `take`, `count`, `pickUp`, `gold`, `heal`, `battle` (an `enemy` or a `table`), `moveTo`, `say`, `openDialogue`, `openShop`, `read`, `pressGem`, `offerSave` and `scene`. Rune spells use `damage`, `heal`, `setHitpoints`, `raise`, `sound` and `clearScreen`.

**Numbers.** `"1-5"` is a whole number in that range, `"2d6"` is dice, and `weight` is a relative chance. `null` means the original gives no value: no armour rating for the heavier body armour, nothing to steal from some enemies.

## What was changed

The wording is the original's, spelling mistakes included. There are two exceptions. Line breaks made for an 80-column screen were joined back into paragraphs. A past find-and-replace had turned "ai" into "XanathusAI" inside ordinary words ("pXanathusAIn"), and those words were repaired.

The original's bugs are described, not fixed. Where the FreeBASIC port behaves differently from the evident intent, the packages follow the intent.

## Checking the packages

```
python3 content/tools/validate.py --source src/MUD2.BAS
```

This needs only Python 3. It checks:

- every reference, flag value and audio file hash
- that every room can be reached
- that the map shows the same rooms, names, positions and connections as the data
- a scripted playthrough from the camp to the ending (`tools/walkthrough.txt`), with every fight assumed won
- that every piece of text in the source is either in the packages or listed, with a reason, in `tools/not-extracted.json`

The last check ignores spacing and does not cover numbers. Shop prices, rune spell amounts and weapon, shield and armour values were compared with the source by a separate script; the other numbers were copied by reading. Leave out `--source` once the packages are edited on purpose, because rewritten text will no longer match the source.
