#!/usr/bin/env python3
"""Check the content packages. Needs only Python 3.8+.

  validate.py                    references, rooms, audio files, walkthrough
  validate.py --source MUD2.BAS  also check that no game text was left behind

The --source check compares against the original game, so it stops being useful
once the packages are deliberately rewritten.
"""
import argparse, hashlib, html, json, re, sys
import xml.etree.ElementTree as ET
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PACKAGES = ["world", "items", "bestiary", "magic", "rules", "story", "audio", "interface"]
problems = []


def check(ok, message):
    if not ok:
        problems.append(message)


def load(path):
    return json.loads((ROOT / path).read_text(encoding="utf-8"))


def walk(node):
    """Yield every dict nested anywhere in node."""
    if isinstance(node, dict):
        yield node
        for v in node.values():
            yield from walk(v)
    elif isinstance(node, list):
        for v in node:
            yield from walk(v)


def strings(node):
    if isinstance(node, str):
        yield node
    elif isinstance(node, dict):
        for v in node.values():
            yield from strings(v)
    elif isinstance(node, list):
        for v in node:
            yield from strings(v)


def index(entries, what):
    ids = [e["id"] for e in entries]
    for i in {i for i in ids if ids.count(i) > 1}:
        check(False, f"duplicate {what} id: {i}")
    return {e["id"]: e for e in entries}


def check_manifests():
    for p in PACKAGES:
        m = load(f"{p}/manifest.json")
        for f in m["files"]:
            check((ROOT / p / f).exists(), f"{p}: missing file {f}")
        for d in m["dependsOn"]:
            check(d.split("/")[1] in PACKAGES, f"{p}: unknown dependency {d}")


def travel(room):
    """Ids of the rooms a player can travel to directly from room."""
    for e in room["exits"]:
        if e.get("to"):
            yield e["to"]
    for part in ("interactions", "onEnter"):
        for d in walk(room.get(part, [])):
            if "moveTo" in d:
                yield d["moveTo"]


def check_map():
    """The drawing, layout.json and rooms.json must describe the same world."""
    layout = load("world/layout.json")
    rooms = load("world/rooms.json")["rooms"]
    unit = 40  # drawing pixels per layout unit
    by_number = {str(r["source"]["label"]): r for r in rooms}
    xml = (ROOT / "world" / layout["map"]).read_text(encoding="utf-8")
    check((ROOT / "world" / layout["mapImage"]).exists(), f"missing map image {layout['mapImage']}")

    drawn, arrows = {}, set()
    cells = list(ET.fromstring(xml).iter("mxCell"))
    for cell in cells:
        if not cell.get("vertex"):
            continue
        label = re.sub("<[^>]+>", " ", html.unescape(cell.get("value")))
        number, name = " ".join(label.split()).split(" ", 1)
        room = by_number.get(number)
        check(room is not None, f"map: no room has the number {number}")
        if room is None:
            continue
        check(room["id"] not in drawn.values(), f"map: {number} is drawn twice")
        drawn[cell.get("id")] = room["id"]
        check(name == room["name"], f"map: {number} is '{name}', rooms.json says '{room['name']}'")
        box = cell.find("mxGeometry")
        at = {axis: float(box.get(axis, 0)) / unit for axis in ("x", "y")}
        check(at == layout["positions"].get(room["id"]), f"map: {number} is not where layout.json puts it")
    ids = {r["id"] for r in rooms}
    check(set(drawn.values()) == ids, f"map: rooms not drawn: {sorted(ids - set(drawn.values()))}")
    check(set(layout["positions"]) == ids, "layout.json does not place exactly the rooms in rooms.json")

    for cell in cells:
        if not cell.get("edge"):
            continue
        a, b = drawn.get(cell.get("source")), drawn.get(cell.get("target"))
        check(a and b, f"map: arrow {cell.get('id')} is not attached to a room at both ends")
        style = dict(part.split("=", 1) for part in cell.get("style").split(";") if "=" in part)
        if style.get("endArrow", "classic") != "none":
            arrows.add((a, b))
        if style.get("startArrow", "none") != "none":
            arrows.add((b, a))
    real = {(r["id"], to) for r in rooms for to in travel(r)}
    for a, b in sorted(real - arrows):
        check(False, f"map: no arrow from {a} to {b}")
    for a, b in sorted(arrows - real, key=str):
        check(False, f"map: arrow from {a} to {b}, which the rooms do not allow")


class Content:
    def __init__(self):
        world = load("world/rooms.json")
        self.start = world["startRoom"]
        self.rooms = index(world["rooms"], "room")
        self.regions = index(load("world/regions.json"), "region")
        self.flags = index(load("world/flags.json"), "flag")
        self.puzzles = index(load("world/puzzles.json"), "puzzle")
        self.items = index(load("items/items.json"), "item")
        self.shops = index(load("items/shops.json"), "shop")
        self.enemies = index(load("bestiary/enemies.json"), "enemy")
        self.tables = index(load("bestiary/encounters.json"), "encounter table")
        self.scenes = index(load("story/scenes.json"), "scene")
        self.dialogue = index(load("story/dialogue.json"), "dialogue")
        self.lore = index(load("story/lore.json"), "lore text")
        self.characters = index(load("story/characters.json"), "character")
        self.ambience = index(load("story/ambience.json"), "ambience")
        self.music = index(load("audio/music.json"), "music")
        self.sounds = index(load("audio/sound-effects.json"), "sound")
        self.spells = index(load("magic/rune-spells.json"), "spell")
        self.runes = load("magic/runes.json")
        self.classes = index(load("rules/classes.json"), "class")


def check_references(c):
    def ref(table, key, where, what):
        check(key in table, f"{where}: unknown {what} '{key}'")

    for r in c.rooms.values():
        w = f"room {r['id']}"
        ref(c.regions, r["region"], w, "region")
        for e in r["exits"]:
            if e["to"] is not None:
                ref(c.rooms, e["to"], w, "room")
        for n in r.get("npcs", []):
            ref(c.characters, n, w, "character")
        for i in r.get("items", []):
            ref(c.items, i["item"], w, "item")
        if "randomEncounter" in r:
            ref(c.tables, r["randomEncounter"]["table"], w, "encounter table")
        if "ambience" in r:
            ref(c.ambience, r["ambience"], w, "ambience")
        dirs = [e["direction"] for e in r["exits"]]
        check(len(dirs) == len(set(dirs)), f"{w}: repeated exit direction")

    for t in c.tables.values():
        for roll in t["rolls"]:
            ref(c.enemies, roll["enemy"], f"table {t['id']}", "enemy")
    for s in c.shops.values():
        for i in s["sells"] + s["buys"]:
            ref(c.items, i["item"], f"shop {s['id']}", "item")
        for i in s["quest"]["gives"] + [s["quest"]["item"]]:
            ref(c.items, i, f"shop {s['id']}", "item")
    for e in c.enemies.values():
        if e.get("steal") and "item" in e["steal"]:
            ref(c.items, e["steal"]["item"], f"enemy {e['id']}", "item")
        for i in e.get("reward", {}).get("items", []):
            ref(c.items, i, f"enemy {e['id']}", "item")
        if "sound" in e:
            ref(c.sounds, e["sound"], f"enemy {e['id']}", "sound")
    for s in c.spells.values():
        for r in s["runes"]:
            ref(c.runes, r, s["id"], "rune")
    for s in c.scenes.values():
        for b in s["beats"]:
            if "character" in b:
                ref(c.characters, b["character"], f"scene {s['id']}", "character")

    everything = [list(x.values()) for x in (c.rooms, c.shops, c.enemies, c.scenes, c.dialogue, c.puzzles)]
    for d in walk(everything):
        for key, table, what in (("flag", c.flags, "flag"), ("setFlag", c.flags, "flag"),
                                 ("give", c.items, "item"), ("take", c.items, "item"),
                                 ("has", c.items, "item"), ("scene", c.scenes, "scene"),
                                 ("say", c.dialogue, "dialogue"), ("openDialogue", c.dialogue, "dialogue"),
                                 ("read", c.lore, "lore text"), ("openShop", c.shops, "shop"),
                                 ("music", c.music, "music"), ("moveTo", c.rooms, "room")):
            if isinstance(d.get(key), str):
                ref(table, d[key], "effect or condition", what)
        for key, value in (("flag", "is"), ("setFlag", "to")):
            if key in d and d[key] in c.flags:
                allowed = c.flags[d[key]].get("values", [True, False])
                check(d[value] in allowed, f"flag {d[key]}: value {d[value]!r} not allowed")
        b = d.get("battle")
        if isinstance(b, dict):
            ref(c.enemies, b["enemy"], "battle", "enemy") if "enemy" in b else ref(c.tables, b["table"], "battle", "encounter table")
    for r in c.regions.values():
        ref(c.music, r["music"], f"region {r['id']}", "music")
    used = {d["flag"] for d in walk(everything) if "flag" in d} | {"gems-pressed", "vampire-hints-bought"}
    for f in c.flags:
        check(f in used, f"flag {f} is never read")


def check_audio(c):
    for a in list(c.music.values()) + list(c.sounds.values()):
        p = ROOT / "audio" / a["file"]
        ok = p.exists() and hashlib.sha256(p.read_bytes()).hexdigest() == a["sha256"]
        check(ok, f"audio {a['id']}: file missing or changed")


class Player:
    """Plays the package data with every fight won, to prove the game can be finished."""

    def __init__(self, c):
        self.c, self.room, self.done = c, None, False
        self.flags = {f["id"]: f["initial"] for f in c.flags.values()}
        self.bag, self.pressed = {}, 0
        self.ground = {(r["id"], i["item"]): i["count"] for r in c.rooms.values() for i in r.get("items", [])}
        self.enter(c.start)

    def true(self, cond):
        if cond is None:
            return True
        if "all" in cond:
            return all(map(self.true, cond["all"]))
        if "not" in cond:
            return not self.true(cond["not"])
        if "flag" in cond:
            return self.flags[cond["flag"]] == cond["is"]
        if "has" in cond:
            return self.bag.get(cond["has"], 0) > 0
        if "itemsHere" in cond:
            return self.ground.get((self.room, cond["itemsHere"]), 0) >= cond["atLeast"]
        raise ValueError(cond)

    def fight(self, enemy):
        e = self.c.enemies[enemy]
        for i in e.get("reward", {}).get("items", []):
            self.bag[i] = self.bag.get(i, 0) + 1
        won = e.get("onDefeat", {})
        self.apply(won.get("effects", []))
        if won.get("then") == "ending":
            self.done = True

    def apply(self, effects):
        for e in effects:
            if "setFlag" in e:
                self.flags[e["setFlag"]] = e["to"]
            elif "give" in e:
                self.bag[e["give"]] = self.bag.get(e["give"], 0) + e["count"]
            elif "take" in e:
                self.bag[e["take"]] -= e["count"]
            elif "pickUp" in e:
                self.ground[(self.room, e["pickUp"])] -= 1
                self.bag[e["pickUp"]] = self.bag.get(e["pickUp"], 0) + 1
            elif "moveTo" in e:
                self.enter(e["moveTo"])
            elif "battle" in e and "enemy" in e["battle"]:
                self.fight(e["battle"]["enemy"])
            elif "openShop" in e:
                q = self.c.shops[e["openShop"]]["quest"]
                if self.bag.get(q["item"], 0):
                    self.bag[q["item"]] -= 1
                    for i in q["gives"]:
                        self.bag[i] = self.bag.get(i, 0) + 1
                    self.apply(q["effects"])
            elif "pressGem" in e:
                p = self.c.puzzles["gem-order"]
                if self.pressed < len(p["order"]) and p["order"][self.pressed]["gem"] == e["pressGem"]:
                    self.pressed += 1
                    if self.pressed == len(p["order"]):
                        self.apply(p["onSolved"])

    def enter(self, room):
        if self.room == "camp":
            self.flags["camp-revisited"] = True
        self.room = room
        for ev in self.c.rooms[room].get("onEnter", []):
            if self.true(ev.get("when")):
                self.apply(ev["effects"])
                if self.room != room:
                    return

    def do(self, command):
        if command.startswith("defeat "):
            return self.fight(command[7:]) or True
        r = self.c.rooms[self.room]
        for e in r["exits"]:
            if e["direction"] == command:
                if not self.true(e.get("when")):
                    return False
                self.apply(e.get("effects", []))
                self.enter(e["to"]) if e["to"] else self.apply([e["then"]])
                return True
        for i in r.get("interactions", []):
            if i["command"] == command and self.true(i.get("when")):
                self.apply(i.get("effects", []))
                return True
        return False


def check_walkthrough(c):
    p = Player(c)
    seen = {p.room}
    for n, line in enumerate((ROOT / "tools/walkthrough.txt").read_text().splitlines(), 1):
        for command in filter(None, (x.strip() for x in line.split("#")[0].split(","))):
            where = p.room
            if not p.do(command):
                check(False, f"walkthrough line {n}: '{command}' does not work in {where}")
                return
            seen.add(p.room)
    check(p.done, "walkthrough does not reach the ending")
    return len(seen)


def check_reachable(c):
    seen, todo = set(), [c.start]
    while todo:
        r = todo.pop()
        if r not in seen:
            seen.add(r)
            todo += [e["to"] for e in c.rooms[r]["exits"] if e["to"]]
            todo += [d["moveTo"] for d in walk(c.rooms[r]) if "moveTo" in d]
    for r in set(c.rooms) - seen:
        check(False, f"room {r} cannot be reached")


def squash(s):
    return re.sub(r"\s+", "", s).lower()


def check_source(path):
    left_out = load("tools/not-extracted.json")
    known = {squash(x["text"]) for x in left_out["lines"]}
    patterns = [re.compile(p["pattern"]) for p in left_out["patterns"]]
    corpus = "\n".join(squash(s) for p in PACKAGES for f in sorted((ROOT / p).glob("*.json")) for s in strings(json.loads(f.read_text(encoding="utf-8"))))
    corpus = re.sub(r"\{[^}]*\}", "|", corpus)
    total = missing = excluded = 0
    lines = Path(path).read_text(encoding="latin1").splitlines()
    for n, line in enumerate(lines, 1):
        code = line.strip()
        continues = n > 1 and re.search(r"\s_\s*$", lines[n - 2]) and code.startswith('"')
        m = re.search(r"\b(?:PRINT|INPUT)\b(.*)", code)
        if code.startswith("'") or not (m or continues) or re.search(r"\b(?:INPUT|PRINT) #", code):
            continue
        for text in re.findall(r'"([^"]*)"', m.group(1) if m else code):
            text = re.sub(r"XanathusAI(?=[nml])", "ai", text)
            t = squash(text)
            if len(t) < 3:
                continue
            total += 1
            if t in corpus or squash(re.sub(r"^\s*[\w ]*>", "", text)) in corpus and ">" in text:
                continue
            label = re.match(r"\s+(?:north|south|east|west|northeast|northwest|southeast|southwest|up|down)\s*:\s*(.*?)\.?$", text, re.I)
            if label and squash(label.group(1)) in corpus:
                continue
            if t in known or any(p.search(text) for p in patterns):
                excluded += 1
                continue
            missing += 1
            check(False, f"source line {n} is not in any package: {text!r}")
    return total, excluded, missing


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--source", help="path to the original MUD2.BAS")
    args = ap.parse_args()
    check_manifests()
    check_map()
    c = Content()
    check_references(c)
    check_audio(c)
    check_reachable(c)
    visited = check_walkthrough(c)
    print(f"{len(c.rooms)} rooms, {len(c.items)} items, {len(c.enemies)} enemies, {len(c.spells)} rune spells, {len(c.scenes)} scenes")
    if visited:
        print(f"walkthrough reaches the ending through {visited} rooms")
    if args.source:
        total, excluded, missing = check_source(args.source)
        print(f"source text: {total} strings, {total - excluded - missing} in the packages, {excluded} left out on purpose, {missing} missing")
    for p in problems:
        print("PROBLEM:", p)
    print("OK" if not problems else f"{len(problems)} problem(s)")
    sys.exit(bool(problems))


if __name__ == "__main__":
    main()
