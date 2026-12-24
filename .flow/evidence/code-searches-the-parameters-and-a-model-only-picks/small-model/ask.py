"""The small model: questions about trees in, scores out. Every call is counted against one purse."""
import base64
import fcntl
import json
import os
import subprocess
import time
import urllib.error
import urllib.request

URL = "https://generativelanguage.googleapis.com/v1beta/decisions"
MODEL = "gemini-decision-2"
USD_PER_TOKEN = 1e-7
PURSE = os.environ.get("SMALL_MODEL_PURSE", "purse.jsonl")
MOST_USD = 1.9

# trait -> (what is looked at, less of it, more of it)
FORM = {
    "fork_height": ("the height at which the trunk first divides into large limbs, as a share of the tree's height", "lower down", "higher up"),
    "main_stems": ("the number of nearly equal main stems or leaders", "fewer", "more"),
    "limb_steepness": ("how steeply the main limbs rise", "flatter, more spreading", "steeper, more upright"),
    "crown_width": ("the width of the crown against its height", "narrower", "wider"),
    "crown_top": ("where the crown is widest and how full its top is", "widest lower down, pointed at the top", "widest higher up, broad and rounded at the top"),
    "crown_density": ("how closed the crown is, how little sky shows through", "more open", "denser, more closed"),
    "leaf_amount": ("the amount of leaves", "fewer leaves", "more leaves"),
    "twig_amount": ("the number of branches and twigs", "fewer branches and twigs", "more branches and twigs"),
    "droop": ("how far leaves and outer twigs hang down", "hang less, stand more upright", "hang more"),
    "clumping": ("how far leaves gather in separate clumps or plumes with gaps between", "spread more evenly", "gathered in more distinct clumps"),
    "trunk_thickness": ("the thickness of the trunk against the height of the tree", "thinner", "thicker"),
    "trunk_bend": ("how far the trunk leans and bends", "straighter", "more bent or leaning"),
    "irregularity": ("how uneven and irregular the tree is", "more regular and even", "more irregular"),
}
LOOK = {
    "bark_tone": ("how dark the bark is", "paler", "darker"),
    "bark_relief": ("how rough and furrowed the bark is", "smoother", "rougher, more furrowed"),
    "leaf_tone": ("how dark the leaves are", "paler, lighter green", "darker green"),
    "flowers": ("how much of the crown is covered by flowers", "fewer flowers or none", "more flowers"),
}
TRAITS = {**FORM, **LOOK}


def spent():
    if not os.path.exists(PURSE):
        return 0, 0.0
    with open(PURSE) as f:
        lines = [json.loads(line) for line in f]
    return len(lines), sum(line["tokens"] for line in lines) * USD_PER_TOKEN


def picture(path, size=1024):
    jpg = subprocess.run(["magick", str(path), "-auto-orient", "-strip", "-resize", f"{size}x{size}>", "-quality", "88", "jpg:-"],
                         capture_output=True, check=True).stdout
    return {"type": "image", "data": base64.b64encode(jpg).decode(), "mime_type": "image/jpeg", "resolution": "high"}


def text(t):
    return {"type": "text", "text": t}


def call(parts, questions, why):
    if spent()[1] > MOST_USD:
        raise SystemExit("the purse is empty")
    body = json.dumps({"model": MODEL, "input": parts, "questions": questions}).encode()
    with open(os.environ["SMALL_MODEL_KEY_FILE"]) as f:
        key = f.read().strip()
    for n in range(6):
        try:
            request = urllib.request.Request(URL, body, {"x-goog-api-key": key, "Content-Type": "application/json"})
            began = time.time()
            with urllib.request.urlopen(request, timeout=120) as answer:
                reply = json.load(answer)
            with open(PURSE, "a") as f:
                fcntl.flock(f, fcntl.LOCK_EX)
                f.write(json.dumps({"tokens": reply["usage"]["total_input_tokens"], "why": why, "s": round(time.time() - began, 1)}) + "\n")
            return {k: v["score"] - 2 for k, v in reply["answers"].items()}
        except urllib.error.HTTPError as e:
            told = e.read().decode()[:400].replace(key, "<key>")
            if e.code not in (429, 500, 502, 503) or n == 5:
                raise SystemExit(f"{e.code} {told}") from None
        except (urllib.error.URLError, TimeoutError):
            if n == 5:
                raise SystemExit("no answer") from None
        time.sleep(6 * (n + 1))


def scale(low, high):
    return [f"clearly {low}", f"slightly {low}", "about the same", f"slightly {high}", f"clearly {high}"]


def compare(first, second, why):
    """trait -> -2 to 2: how much more of it the second tree has. Asked both ways round, which cancels a liking for one side."""
    questions = {k: {"type": "score", "criteria": scale(low, high),
                     "instructions": f"Look at {what}. Compared with the tree in picture 1, the tree in picture 2 is or has:"}
                 for k, (what, low, high) in TRAITS.items()}

    def once(a, b):
        return call([text("Two pictures of a tree. Picture 1:"), picture(a), text("Picture 2:"), picture(b)], questions, why)
    there, back = once(first, second), once(second, first)
    return {k: (there[k] - back[k]) / 2 for k in TRAITS}


ASPECTS = {
    "shape": "the outline of the crown: its width, where it is widest, how full and rounded its top is",
    "wood": "the branching: how many main stems, where they part, how steeply and how irregularly the limbs run",
    "leaves": "the foliage: how much of it, how it gathers in clumps, layers or a closed mass, how it hangs",
    "whole": "the tree as a whole, as a botanist would judge the species' habit",
    "colour": "the colours: of the bark, of the leaves and of the flowers if there are any",
    "flowers": "the flowers: how much of the crown they cover and how they are spread over it, or that there are none",
}


def closer(photo, first, second, why):
    """aspect -> -2 to 2: how much nearer to the photograph the second model tree is than the first. Asked both ways round."""
    questions = {k: {"type": "score", "criteria": ["clearly picture 2", "slightly picture 2", "both the same", "slightly picture 3", "clearly picture 3"],
                     "instructions": "Picture 1 is a photograph of a real tree. Pictures 2 and 3 are drawings of two model trees. "
                                     f"Look only at {what}. Which model is more like the real tree?"}
                 for k, what in ASPECTS.items()}

    def once(a, b):
        return call([text("Picture 1:"), picture(photo), text("Picture 2:"), picture(a), text("Picture 3:"), picture(b)], questions, why)
    there, back = once(first, second), once(second, first)
    return {k: (there[k] - back[k]) / 2 for k in ASPECTS}


def effect(trait, rows):
    """row -> -2 to 2: what raising it does to the trait, read from the row's description alone."""
    what, low, high = TRAITS[trait]
    names = list(rows)
    questions = {f"q{i}": {"type": "score", "criteria": scale(low, high),
                           "instructions": f"A program grows and draws a tree from settings. One setting, {name.split('/')[-1]}: {rows[name]} "
                                           f"When only this setting is raised, {what} becomes:"}
                 for i, name in enumerate(names)}
    answers = call([text("Settings of a program that grows broadleaved trees year by year, as a botanist would describe them.")], questions, "effect")
    return {name: answers[f"q{i}"] for i, name in enumerate(names)}
