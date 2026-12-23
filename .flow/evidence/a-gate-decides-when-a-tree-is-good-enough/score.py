"""Scores stored answers against the key. Everything here is code; no model is asked.

  python3 -I score.py <key.json> <run dir> <drawn dir> [--set main] [--json out.json]
<run dir> holds <arm>.json (names and marks, from bundle.py) and answers/<arm>.<judge>.<batch>.txt.
"""
import glob, itertools, json, math, os, re, sys
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import rules

ORDER = {"PASS": 0, "DOUBT": 1, "CARD": 2, "REFUSE": 3}  # CARD: only the library card needs work
SEVERE = {"fatal", "major"}
LETTERS = set("HSLZCFBAIVPTKWXR")
SHARED = {"T", "K", "W"}  # one fault when both judges name it (owner's draft rubric, 23 Dec 2026)
NOTHING = re.compile(r"(none|no faults?|nothing|n/?a|-+|\u2013|\u2014)?\W*$", re.I)


def interval(k, n):
    """Clopper-Pearson 95 %."""
    if not n:
        return 0, 1
    tail = lambda p, a, b: sum(math.comb(n, i) * p**i * (1 - p)**(n - i) for i in range(a, b + 1))

    def solve(f):
        lo, hi = 0, 1
        for _ in range(50):
            mid = (lo + hi) / 2
            lo, hi = (mid, hi) if f(mid) else (lo, mid)
        return lo
    return (0 if k == 0 else solve(lambda p: tail(p, k, n) < .025), 1 if k == n else solve(lambda p: tail(p, 0, k) > .025))


def share(k, n):
    lo, hi = interval(k, n)
    return f"{k}/{n} ({lo * 100:.0f} to {hi * 100:.0f} %)"


def findings(text):
    """(letter, severity, text) of every finding. What cannot be read is kept as ("?", "unsure", text), so a person is asked."""
    out = []
    for part in re.split(r"\s;\s|;(?=\s*[A-Z]:)", text.strip()):
        part = part.strip().strip("`*|").strip()
        m = re.match(r"([A-Z])\s*:\s*(fatal|major|minor|unsure|later)\s*:\s*(.*)", part, re.I | re.S)
        if m and m[1].upper() in LETTERS:
            letter, severity = m[1].upper(), m[2].lower()
            # `later` belongs to X and X to `later`; any other pairing is a slip that a person settles.
            out.append((letter, severity if (letter == "X") == (severity == "later") else "unsure", m[3].strip()))
        elif re.match(r"\S{1,12}\s*:", part) or (part and not out and not NOTHING.match(part)):
            out.append(("?", "unsure", part))
        elif part and out and not NOTHING.match(part):  # a semicolon inside a finding's own text
            out[-1] = out[-1][:2] + (out[-1][2] + "; " + part,)
    return out


def together(first, second):
    """Two judges on one tree: a trunk, forking or flower-place fault both name is major if either calls it so.
    Same letter counts as same fault; code cannot compare what they wrote."""
    shared = {c for c, *_ in first} & {c for c, *_ in second} & SHARED
    raised = {c for c, s, _ in first + second if c in shared and s in SEVERE}
    lift = lambda found: [(c, "major" if c in raised and s not in SEVERE else s, t) for c, s, t in found]
    return lift(first), lift(second)


def outcome(first, second=None, refused=False):
    """What happens to a tree, from {"findings", "verdict"} of the first judge and, once he or the numbers (`refused`) refuse it, of the second."""
    a = coded(first["findings"], first["verdict"])
    if a != "REFUSE" and not refused:
        return a
    if second is None:
        return "SECOND"  # not settled: the second judge has to look
    b = coded(together(first["findings"], second["findings"])[1], second["verdict"])
    return "REFUSE" if b in ("REFUSE", "CARD") else "DOUBT"


def coded(found, own="PASS"):
    """The plain rule over one judge's findings and his own verdict."""
    severe = {letter for letter, s, _ in found if s in SEVERE}
    if severe == {"P"}:
        return "CARD"
    if severe or own == "REFUSE":
        return "REFUSE"
    return "DOUBT" if own == "DOUBT" or any(s == "unsure" for _, s, _ in found) else "PASS"


def read(run, arm, judge):
    """item -> {marks, verdict, findings, ...}. No readable line, or fewer than all but one mark: not judged, a person is asked."""
    held, out = json.load(open(f"{run}/{arm}.json")), {}
    for path in sorted(glob.glob(f"{run}/answers/{arm}.{judge}.*.txt")):
        for line in open(path):
            cells = [c.strip().strip("`*") for c in line.strip().strip("|").split("|")]
            if len(cells) < 3 or cells[0] not in held:
                continue
            h = held[cells[0]]
            said = re.findall(r"[A-Z][2-9]", cells[1])
            a = {"marks": sum(x == y for x, y in zip(said, h["marks"])), "of": len(h["marks"]), "batch": h["batch"]}
            if arm.startswith("blind"):
                a |= {"guesses": [g.strip().strip("*") for g in cells[2].split(";")], "text": "|".join(cells[3:])}
                a["severe"] = re.findall(r"(fatal|major)\s*:", a["text"], re.I)
            elif arm.startswith("oneword"):
                a |= {"verdict": "PASS" if cells[2].upper().startswith("GOOD") else "REFUSE" if cells[2].upper().startswith("BAD") else "DOUBT", "sure": float(re.findall(r"\d+", cells[3])[0]), "findings": [], "text": cells[-1]}
            else:
                f = findings("|".join(cells[3:]))
                own = re.search(r"PASS|REFUSE|DOUBT", cells[2].upper())
                a |= {"verdict": own[0] if own else "DOUBT", "findings": f, "text": "|".join(cells[3:])}
                a["coded"] = coded(f, a["verdict"])
            out[h["item"]] = a
    blank = {"marks": 0, "verdict": "DOUBT", "coded": "DOUBT", "findings": [], "guesses": [], "severe": [], "text": "not judged"}
    for h in held.values():
        a = out.get(h["item"])
        if not a or a["marks"] < a["of"] - 1:
            out[h["item"]] = blank | {"of": len(h["marks"]), "batch": h["batch"], "unread": True}
    return out


def worst(*verdicts):
    return max(verdicts, key=ORDER.get)


def panel(verdicts):
    """Unanimous counts, everything else asks a person."""
    kinds = set(verdicts)
    return verdicts[0] if len(kinds) == 1 else "REFUSE" if kinds == {"CARD", "REFUSE"} else "DOUBT"


def table(key, verdicts, named=None):
    """The figures of one design. verdicts: item -> PASS | DOUBT | REFUSE."""
    r = {"missing": sum(k["item"] not in verdicts for k in key), "passed_sound": 0}
    for name, test in (("preset", lambda k: k["source"] == "shipped preset"), ("library", lambda k: k["kind"] == "sound" and k["source"] != "shipped preset"),
                       ("gross", lambda k: k["strength"] == "gross"), ("medium", lambda k: k["strength"] == "medium"), ("subtle", lambda k: k["strength"] == "subtle")):
        got = [verdicts[k["item"]] for k in key if test(k) and k["item"] in verdicts]
        r[name] = {"n": len(got)} | {v: got.count(v) for v in ORDER}
    r["false_pass"] = r["gross"]["PASS"] + r["medium"]["PASS"]
    r["faults"] = r["gross"]["n"] + r["medium"]["n"]
    r["false_refusal"] = r["preset"]["REFUSE"] + r["library"]["REFUSE"]
    r["sound"] = r["preset"]["n"] + r["library"]["n"]
    r["passed_sound"] = r["preset"]["PASS"] + r["library"]["PASS"]
    r["card"] = r["preset"]["CARD"] + r["library"]["CARD"]
    r["asked"] = sum(r[g]["DOUBT"] for g in ("preset", "library", "gross", "medium", "subtle"))
    r["n"] = r["faults"] + r["sound"] + r["subtle"]["n"]
    r["missed"] = [f"{k['species']} {k['truth']}" for k in key if k["strength"] in ("gross", "medium") and verdicts.get(k["item"]) == "PASS"]
    r["refused_sound"] = [k["species"] for k in key if k["kind"] == "sound" and verdicts.get(k["item"]) == "REFUSE"]
    if named is not None:
        faulty = [k for k in key if k["strength"] and k["item"] in named]
        r["named"] = sum(any(c in k["codes"] and s in SEVERE for c, s, _ in named[k["item"]]) for k in faulty)
        r["named_of"] = len(faulty)
    return r


def line(name, r):
    named = f"{r['named']}/{r['named_of']}" if "named" in r else ""
    return (f"{name:34} false pass {share(r['false_pass'], r['faults']):22} subtle passed {r['subtle']['PASS']}/{r['subtle']['n']}  "
            f"refused sound {share(r['false_refusal'], r['sound']):20} (presets {r['preset']['REFUSE']}/{r['preset']['n']})  passed sound {r['passed_sound']} (presets {r['preset']['PASS']})  card only {r['card']}  asked {r['asked']}/{r['n']}  named {named}  missing {r['missing']}")


def genus(name):
    words = re.findall(r"[a-z]{3,}", name.lower())
    return words[0] if words else "?" + name


def main():
    key_path, run, drawn = sys.argv[1:4]
    opt = lambda k, d: sys.argv[sys.argv.index(k) + 1] if k in sys.argv else d
    which = opt("--set", "main").split(",")
    key = [k for k in json.load(open(key_path)) if k["set"] in which]
    packs = {k["species"]: json.load(open(f"{HERE}/raw/packs/{k['species']:03d}/checked.json")) for k in key}
    results, said = {}, {}

    counted = {k["item"]: rules.judge(packs[k["species"]], json.load(open(f"{drawn}/{k['item']}/numbers.json")), k["claimed_age"], k["claimed_phase"]) for k in key}
    numbers = {i: rules.verdict(f) for i, f in counted.items()}
    results["numbers alone"] = table(key, numbers, counted)
    # What of the numbers may refuse alone: identical seeds, the wrong date, simple for compound, a size far outside.
    firm = {i: "REFUSE" if any(s in SEVERE for _, s, _ in f) else "PASS" for i, f in counted.items()}

    arms = sorted({tuple(os.path.basename(p).split(".")[:2]) for p in glob.glob(run + "/answers/*.txt")})
    arms = [a for a in arms if os.path.exists(f"{run}/{a[0]}.json")]
    for arm, judge in arms:
        said[arm, judge] = a = read(run, arm, judge)
        if not any(k["item"] in a for k in key):
            continue
        unread = sum(bool(x.get("unread")) for x in a.values())
        marks = sum(x["marks"] for x in a.values()), sum(x["of"] for x in a.values())
        if arm.startswith("blind"):
            v = {}
            for k in key:
                if k["item"] in a:
                    known = genus(packs[k["species"]]["scientific"]) in [genus(g) for g in a[k["item"]]["guesses"]]
                    v[k["item"]] = "REFUSE" if a[k["item"]]["severe"] else "PASS" if known else "DOUBT"
            results[f"{arm} {judge}"] = table(key, v) | {"marks": marks, "unread": unread, "recognised_sound": sum(genus(packs[k["species"]]["scientific"]) in [genus(g) for g in a[k["item"]]["guesses"]] for k in key if k["kind"] == "sound" and k["item"] in a)}
            continue
        results[f"{arm} {judge}"] = table(key, {i: x["verdict"] for i, x in a.items()}, {i: x["findings"] for i, x in a.items()} if arm != "oneword" else None) | {"marks": marks, "unread": unread}
        if "coded" in next(iter(a.values())):
            results[f"{arm} {judge}, rule decides"] = table(key, {i: x["coded"] for i, x in a.items()}, {i: x["findings"] for i, x in a.items()}) | {"marks": marks}

    judges = [j for a, j in arms if a == "informed"]
    J = {j: said["informed", j] for j in judges}
    items = [k["item"] for k in key if all(k["item"] in J[j] for j in judges)]
    if judges:
        for j in judges:
            results[f"{j} + numbers"] = table(key, {i: worst(J[j][i]["coded"], firm[i]) for i in items}, {i: J[j][i]["findings"] + counted[i] for i in items})
        for n in range(2, len(judges) + 1):
            for group in itertools.combinations(judges, n):
                v = {i: [J[j][i]["coded"] for j in group] for i in items}
                f = {i: sum((J[j][i]["findings"] for j in group), []) for i in items}
                name = " + ".join(group)
                results[f"{name}, any refuses"] = table(key, {i: worst(*v[i]) for i in items}, f)
                results[f"{name}, split asks"] = table(key, {i: panel(v[i]) for i in items}, f)
                results[f"{name} + numbers, split asks"] = table(key, {i: worst(panel(v[i]), firm[i]) for i in items}, {i: f[i] + counted[i] for i in items})
        for j in judges:
            if ("blind", j) in said:
                b = said["blind", j]
                seen = lambda k: genus(packs[k["species"]]["scientific"]) in [genus(g) for g in b[k["item"]]["guesses"]]
                fatal = lambda k: any(x.lower() == "fatal" for x in b[k["item"]]["severe"])
                v = {k["item"]: worst(J[j][k["item"]]["coded"], "REFUSE" if fatal(k) else "PASS" if seen(k) else "DOUBT") for k in key if k["item"] in b and k["item"] in items}
                results[f"{j} informed + blind"] = table(key, v)
    for name, r in results.items():
        print(line(name, r), f"marks {r['marks'][0]}/{r['marks'][1]} unread {r.get('unread', '')}" if "marks" in r else "")
    # The same item judged twice by the same judge.
    for (arm, judge), a in said.items():
        base = re.sub(r"-(repeat|solo|single).*", "", arm)
        if base != arm and (base, judge) in said:
            b = said[base, judge]
            both = [i for i in a if i in b]
            print(f"{judge} {arm}: same verdict {sum(a[i]['coded'] == b[i]['coded'] for i in both)}/{len(both)}, pass against refuse {sum({a[i]['coded'], b[i]['coded']} == {'PASS', 'REFUSE'} for i in both)}")
    if "--json" in sys.argv:
        json.dump(results, open(opt("--json", ""), "w"), indent=1)


if __name__ == "__main__":
    main()
