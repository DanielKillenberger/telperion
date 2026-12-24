"""A small model guides `tune search`: python3 drive.py SESSION [--rounds N] [--photos 0,1]

SESSION is a tune session made with `init`. `--photos` names the brief's photographs that show the
whole tree, 0 the first. Each round has two steps, one over the rows that shape the growing tree
and one over the rows of twigs, leaves, bark and flowers. In each step:
1. photograph beside our tree: the small model says which traits are off, and how far;
2. it has read every row's own description: the rows that should mend those traits are searched;
3. of the tries that keep the habit, some that differ most are drawn, and the small model says of
   each whether it is nearer to the photograph than our tree is. What is not is thrown out. The
   five nearest are looked at once more at another seed, and the best of them is the next tree.
Nothing here is a verdict: the last sheet is for the caller to judge.
"""
import argparse
import json
import os
import re
import shlex
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

import ask

TUNE = os.environ.get("TUNE", "target/ci/tune")
HEADLESS = os.environ.get("HEADLESS", "target/ci/examples/headless")
PAGE = Path(__file__).resolve().parents[4] / "docs/tuning-search.md"
ROOT = Path(os.environ.get("TUNE_ROOT", "."))
# Every core grows a tree at once and a heavy tree needs over a GB, so the cores are what bounds the memory.
QUEUES = ("telperion-heavy 10 -- taskset -c 0-9", "telperion-heavy 12 -- taskset -c 0-2")
DRAW = "telperion-heavy 4 --share --minutes 20 -- sh -c"
CAMERA = '{"fill":0.8,"elevation":4,"fov":40}'
CLOSE = '{"fill":2.4,"elevation":4,"targetHeight":0.42,"fov":40}'  # for leaves and bark, which a whole tree does not show
HABIT = ("equal_stems", "equal_stems.from", "equal_stems.lean_deg", "crown_widest_share", "crown_width_height_ratio")
GROUPS = ("/traits/form/", "/canopy/", "/element/", "/material/", "/surface/", "/traits/roots/", "/bloom/")
# Organs a broadleaved tree does not have, and what is only the cost of drawing.
OTHER = ("rosette", "frond", "palm", "cone", "needle", "conifer", "monocot", "aerial root", "sides each", "triangles", "atlas",
         "culm", "cactus", "glow", "emission", "supernatural", "snow", "dew", "tuft", "leafbase", "peel", "season", "drawn from far")
SHADES = {"/material/bark": "how light the bark is as a whole, from dark to light, its hue kept",
          "/material/mature": "how light the old bark low on the trunk is, from dark to light, its hue kept",
          "/material/leafFront": "how light the leaves are as a whole, from dark to light, their hue kept"}
# rows moved at once, tries, tries drawn, and what each is judged by
STEPS = {"form": (7, 72, 20, ("shape", "wood", "leaves", "whole")),
         "look": (6, 32, 16, ("leaves", "colour", "flowers"))}
OFF = 0.3     # a trait nearer than this to the photograph is left alone
GAIN = {"form": 0.25, "look": 0.15}   # how much nearer a candidate has to be, on a scale of 2
SEEN = 0.01   # a row whose far end changes the picture by less than this share is asleep in this tree
WORN = 0.6   # what is left of a row's weight each time it has been searched


def tune(*words):
    for queue in QUEUES:
        done = subprocess.run([*queue.split(), TUNE, "--root", str(ROOT), *words], capture_output=True, text=True)
        if done.returncode not in (137, 124):
            break
    try:
        return json.loads(done.stdout.strip().splitlines()[-1])
    except (ValueError, IndexError):
        raise SystemExit(f"tune {words[0]}: {done.stdout[-300:]} {done.stderr[-300:]}") from None


def lay(family, rows):
    """A family with rows set: `/a/b` to value."""
    out = json.loads(json.dumps(family))
    for path, value in rows.items():
        *groups, last = path.strip("/").split("/")
        at = out
        for group in groups:
            at = at[group]
        at[last] = value
    return out


def draw(wanted, camera=CAMERA):
    """Each (family, seed, picture), all in one stay in the queue; those already drawn are kept."""
    lines = []
    for family, seed, out in wanted:
        if out.exists():
            continue
        file = out.with_suffix(".json")
        file.write_text(json.dumps(family))
        lines.append(shlex.join([HEADLESS, "--preset", "ordinary", "--family", str(file), "--seed", str(seed), "--camera", camera,
                                 "--size", "1200x900", "--no-figure", "--out", str(out)]))
    if lines:
        done = subprocess.run([*DRAW.split(), "; ".join(lines)], capture_output=True, text=True)
        missing = [str(out) for _, _, out in wanted if not out.exists()]
        if missing:
            raise SystemExit(f"not drawn: {missing[:3]} {done.stderr[-300:]}")
    return [out for _, _, out in wanted]


def known_to_act():
    """The rows the tool's own page names against a fault: many others sleep in most trees, which no description tells."""
    table = PAGE.read_text().split("## Which rows act on what")[1]
    names = re.findall(r"`([/A-Za-z]+)`", table)
    return {n if n.startswith("/") else "/traits/form/" + n for n in names}


def rows_of(session):
    """The rows a search may move here: numbers, known to act, none a measured fact; a colour as one."""
    rows, flowering, acts = {}, False, known_to_act()
    dials = tune("dials", "--session", session)["rows"]
    for row in dials:
        flowering |= row["path"] == "/bloom/flowering" and (row["current"] or 0) > 0
    for row in dials:
        path = row["path"]
        words = (path + " " + (row["meaning"] or "")).lower()
        if ((path in acts or path.startswith("/traits/form/")) and path.startswith(GROUPS) and row["kind"] == "real" and row["reads"] and not row["guarded"]
                and isinstance(row["current"], (int, float)) and not any(o in words for o in OTHER)
                and not path.endswith(("Red", "Green", "Blue")) and (flowering or not path.startswith("/bloom/")) and row["span"]):
            rows[path] = row
    for path, meaning in SHADES.items():
        today = [r["current"] for r in dials if r["path"] in (path + "Red", path + "Green", path + "Blue")]
        roof = min(1 / max(today), 2.0) if today and max(today) > 0 else 0
        if roof > 1.05:
            rows[path] = {"path": path, "meaning": meaning, "current": 1.0, "span": [0.4, roof], "reads": ["draw"],
                          "bounds": {"low": 0.3, "high": roof}}
    return rows


def effects(rows):
    """trait -> row -> what raising the row does to it, asked once from the descriptions and kept for every session."""
    file = ROOT / ".tune" / "effects.json"
    known = json.loads(file.read_text()) if file.exists() else {}
    told = {t: {p: r["meaning"] for p, r in rows.items() if p not in known.get(t, {})} for t in ask.TRAITS}
    asked = [t for t in told if told[t]]
    with ThreadPoolExecutor(6) as pool:
        for trait, answer in zip(asked, pool.map(lambda t: ask.effect(t, told[t]), asked)):
            known[trait] = {**known.get(trait, {}), **answer}
    file.write_text(json.dumps(known))
    return known


def many(work, items):
    with ThreadPoolExecutor(8) as pool:
        return list(pool.map(work, items))


def reach(row, up):
    """From a little behind today's value to the far end of what the shipped presets span."""
    today, (low, high), bounds = row["current"], row["span"], row["bounds"]
    wide = max(high - low, abs(today) * 0.6, 1e-3)
    ahead = max((high - today) if up else (today - low), 0.45 * wide)
    ends = [today - 0.2 * ahead, today + ahead] if up else [today - ahead, today + 0.2 * ahead]
    if bounds["low"] is not None:
        ends[0] = max(ends[0], bounds["low"] + (1e-3 * wide if bounds.get("lowOpen") else 0))
    if bounds["high"] is not None:
        ends[1] = min(ends[1], bounds["high"])
    return ends if ends[1] - ends[0] > 1e-6 else None


def choose(step, wrong, rows, does, used, inert):
    """The rows whose descriptions say they mend what is off, with the way each should go."""
    traits = {t: v for t, v in wrong.items() if abs(v) >= OFF}
    scored = []
    for path, row in rows.items():
        if ("grow" in row["reads"]) != (step == "form") or path in inert:
            continue
        pull = sum(-v * does[t][path] for t, v in traits.items())
        ends = reach(row, pull > 0)
        if ends:
            scored.append((abs(pull) * WORN ** used.get(path, 0), path, ends))
    scored.sort(reverse=True)
    return [(path, ends) for weight, path, ends in scored[:STEPS[step][0]] if weight > 0.2]


def loses_habit(tried, start):
    def inside(metrics, name):
        return metrics["targets"][name]["status"] == "inside"
    # A picture shows no size, so a height or a trunk the brief states is kept too.
    return any(inside(start, name) and not inside(tried, name) for name in (*HABIT, "height_m", "dbh_m") if name in start["targets"])


def apart(a, b, spans):
    """How different two tries are: in what they measure, and in the rows they set."""
    names = [f"crown_profile.{i}" for i in range(10)] + ["height_m", "crown_width_m", "dbh_m", "leaf_area_m2", "branch_count",
                                                          "leaf_hang_deg", "equal_stems", "equal_stems.lean_deg"]

    def step(x, y):
        return abs(x - y) / (abs(x) + abs(y)) if x or y else 0
    measured = sum(step(a["mean"].get(n) or 0, b["mean"].get(n) or 0) for n in names) / len(names)
    rows = [abs(a["set"].get(p, today) - b["set"].get(p, today)) / wide for p, (today, wide) in spans.items()]
    return measured + 0.5 * sum(rows) / max(1, len(rows))


def spread(tries, here, spans, count):
    """The tries farthest from today's tree and from each other."""
    pool, taken = list(range(len(tries))), []
    while pool and len(taken) < count:
        far = max(pool, key=lambda i: min(apart(tries[i], t, spans) for t in [here, *(tries[j] for j in taken)]))
        pool.remove(far)
        taken.append(far)
    return [tries[i] for i in taken]


def parts(path):
    return [path + c for c in ("Red", "Green", "Blue")] if path in SHADES else [path]


def value(family, path):
    for part in path.strip("/").split("/"):
        family = family[part]
    return family


def asleep(rows, family, seed, home):
    """The rows of the second step that change no picture of this tree, tried once at the end farthest from today."""
    today = draw([(family, seed, home / f"c0-{seed}.png")], CLOSE)[0]
    wanted = []
    for path, row in rows.items():
        if "grow" not in row["reads"]:
            ends = [e for e in (reach(row, True), reach(row, False)) if e]
            far = max((v for e in ends for v in e), key=lambda v: abs(v - row["current"]), default=None)
            if far is not None:
                sets = {p: value(family, p) * far if path in SHADES else far for p in parts(path)}
                wanted.append((path, (lay(family, sets), seed, home / f"row-{path.strip('/').replace('/', '-')}.png")))
    draw([w for _, w in wanted], CLOSE)

    def change(picture):
        told = subprocess.run(["magick", "compare", "-metric", "RMSE", str(today), str(picture), "null:"], capture_output=True, text=True).stderr
        return float(told.split("(")[1].split(")")[0])
    changes = many(lambda pair: change(pair[1][2]), wanted)
    return {path: round(c, 4) for (path, _), c in zip(wanted, changes)}


def one_step(s, step, number, head, state, photos, seeds, home):
    _, count, drawn, aspects = STEPS[step]
    place = ROOT / ".tune" / s / "iter"
    family = json.loads((place / str(head) / "family.json").read_text())
    here = json.loads((place / str(head) / "metrics.json").read_text())
    start = json.loads((place / "0" / "metrics.json").read_text())
    today = draw([(family, seed, home / f"v{head}-{seed}.png") for seed in seeds[:2]])
    camera = CAMERA if step == "form" else CLOSE
    beside = today if step == "form" else draw([(family, seed, home / f"c{head}-{seed}.png") for seed in seeds[:2]], CLOSE)
    rows = rows_of(s)
    does = effects(rows)
    pairs = many(lambda pair: ask.compare(*pair, "traits"), [(p, t) for p in photos for t in today])
    wrong = {t: sum(p[t] for p in pairs) / len(pairs) for t in ask.TRAITS}
    moved = choose(step, wrong, rows, does, state["used"], state["inert"])
    entry = {"round": number, "step": step, "from": head, "off": {t: round(v, 2) for t, v in wrong.items()}, "rows": dict(moved)}
    state["steps"].append(entry)
    if not moved:
        return head
    for path, _ in moved:
        state["used"][path] = state["used"].get(path, 0) + 1
    words = [w for p, (low, high) in moved for w in ("--row", f"{p}={low:.5g}:{high:.5g}")]
    fault = ", ".join(t for t, v in wrong.items() if abs(v) >= OFF)
    found = tune("search", s, *words, "--tries", str(count), "--show", "1", "--seed", str(number + 1), "--metrics-only", "--fault", fault)
    if not found.get("ok"):
        entry["refused"] = found["error"]["message"]
        return head
    k = found["search"]
    tries = json.loads((ROOT / ".tune" / s / "search" / str(k) / "search.json").read_text())["tries"]
    for i, tried in enumerate(tries):
        tried["i"] = i
    grew = [t for t in tries if t.get("mean") and t["set"]]
    if step == "form":
        for path, _ in moved:
            alone = [t for t in grew if set(t["set"]) == {path}]
            if alone and all(t["mean"] == here["mean"] for t in alone):
                state["inert"].append(path)
    keeps = [t for t in grew if not loses_habit(t, start) and (step == "look" or t["mean"] != here["mean"])]
    spans = {}
    for path, (low, high) in moved:
        for name in parts(path):
            now = value(family, name)
            spans[name] = (now, max(1e-9, (high - low) * (now if path in SHADES else 1)))
    # Half are the nearest to the numbers of the brief, half the most different ones.
    near = sorted(keeps, key=lambda t: t["distance"])[:drawn // 2] if step == "form" else []
    rest = [t for t in keeps if t not in near]
    shown = near + spread(rest, {"mean": here["mean"], "set": {}}, spans, drawn - len(near))
    entry.update(search=k, tried=len(tries), astray=len(grew) - len(keeps))
    draw([(lay(family, t["set"]), seeds[0], home / f"s{k}-{t['i']}-{seeds[0]}.png") for t in shown], camera)

    # A new form changes most traits at once, so its answers are a mean; a leaf or a bark changes one or two, so theirs are a sum.
    mending = sum(abs(v) >= OFF for v in wrong.values())
    parts_of, share = (len(aspects), max(1, mending)) if step == "form" else (2, 2)

    def nearer(tried, at):
        """Two answers in one: is it nearer to the photograph than ours, and does what changed mend what is off?"""
        picture = home / f"s{k}-{tried['i']}-{seeds[at]}.png"
        told = [ask.closer(p, beside[at], picture, "candidates") for p in photos]
        seen = sum(t[a] for t in told for a in aspects) / len(told) / parts_of
        change = ask.compare(beside[at], picture, "candidates")
        mended = sum(abs(wrong[t]) - abs(wrong[t] + change[t]) for t in ask.TRAITS) / share
        return (seen + mended) / 2 if seen > -0.1 else min(seen, mended)
    first = many(lambda t: nearer(t, 0), shown)
    entry["judged"] = [{"try": t["i"], "nearer": round(v, 3)} for t, v in zip(shown, first)]
    entry["thrown_out"] = sum(v < GAIN[step] for v in first)
    best = [(v, shown[n]) for v, n in sorted(zip(first, range(len(shown))), reverse=True)[:5] if v >= GAIN[step]]
    if best and len(seeds) > 1:
        draw([(lay(family, t["set"]), seeds[1], home / f"s{k}-{t['i']}-{seeds[1]}.png") for _, t in best], camera)
        again = many(lambda pair: nearer(pair[1], 1), best)
        entry["again"] = [{"try": t["i"], "nearer": round(v, 3)} for (_, t), v in zip(best, again)]
        best = [((v + w) / 2, t) for (v, t), w in zip(best, again) if w > 0]
    gain, tried = max(best, key=lambda pair: pair[0], default=(0, None))
    if gain < GAIN[step]:
        return head
    sets = [w for p, v in tried["set"].items() for w in ("--set", f"{p}={v!r}")]
    made = tune("patch", s, "--from", str(head), *sets, "--note", f"search {k}, try {tried['i']}: {fault}"[:300], "--metrics-only")
    if not made.get("ok"):
        entry["refused"] = made["error"]["message"]
        return head
    entry.update(picked=tried["i"], gain=round(gain, 3), set=tried["set"], to=made["iter"])
    return made["iter"]


def last_sheet(s, head, photos, seeds, home):
    """The photographs, then the start and the last tree at every seed, large enough to judge."""
    rows = []
    for n in (0, head):
        family = json.loads((ROOT / ".tune" / s / "iter" / str(n) / "family.json").read_text())
        rows.append([str(t) for t in draw([(family, seed, home / f"v{n}-{seed}.png") for seed in seeds])])
    out = home / "last.jpg"
    row = [["(", *files, "-resize", "x520", "+append", ")"] for files in ([str(p) for p in photos], *rows)]
    subprocess.run(["magick", *row[0], *row[1], *row[2], "-background", "#181818", "-append", "-quality", "88", str(out)], check=True)
    return str(out)


def main():
    args = argparse.ArgumentParser()
    args.add_argument("session")
    args.add_argument("--rounds", type=int, default=4)
    args.add_argument("--photos", default="0")
    args = args.parse_args()
    s = args.session
    home = (ROOT / ".tune" / s / "small-model").resolve()
    home.mkdir(exist_ok=True)
    brief = json.loads((ROOT / ".tune" / s / "brief.json").read_text())
    photos = [ROOT / ".tune" / s / brief["references"][int(n)] for n in args.photos.split(",")]
    seeds, head = brief["seeds"], int((ROOT / ".tune" / s / "HEAD").read_text())
    state = {"steps": [], "used": {}, "inert": []}
    family = json.loads((ROOT / ".tune" / s / "iter" / str(head) / "family.json").read_text())
    state["changes"] = asleep(rows_of(s), family, seeds[0], home)
    state["inert"] = [p for p, change in state["changes"].items() if change < SEEN]
    for number in range(args.rounds):
        for step in STEPS:
            head = one_step(s, step, number, head, state, photos, seeds, home)
            (home / "run.json").write_text(json.dumps(state, indent=1))
    steps, (calls, usd) = state["steps"], ask.spent()
    judged = [j for e in steps for j in e.get("judged", [])]
    print(json.dumps({"session": s, "version": head, "steps": len(steps), "picks": sum("picked" in e for e in steps),
                      "rows_moved": len({p for e in steps for p in e.get("set", {})}), "judged": len(judged),
                      "thrown_out": sum(e.get("thrown_out", 0) for e in steps), "small_model": {"calls": calls, "usd": round(usd, 3)},
                      "sheet": last_sheet(s, head, photos, seeds, home)}))


if __name__ == "__main__":
    main()
