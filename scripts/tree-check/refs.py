"""Helper for building and checking a species' reference pack.

  python3 -I refs.py photos <dir> "<scientific name>" ["extra search words"]
        lists free-licensed photographs, writes <dir>/candidates.json and a
        numbered contact sheet <dir>/candidates.jpg; a * marks a caption that
        may give a size, an age or a person. Another search adds to the list
  python3 -I refs.py take <dir> <number> <slot>
        fetches candidate <number> at 960 px as <dir>/<slot>.jpg
        (slot: whole1 whole2 trunk leaves) and notes its page, author, licence,
        caption and the day it was taken
  python3 -I refs.py page <dir> <url>
        prints a page's readable text (cached in <dir>/pages/)
  python3 -I refs.py check <dir>
        checks <dir>/pack.json: every quote must stand word for word on its page,
        and every photograph must have a size or age that its source supports,
        or say that it is unknown
Everything fetched is data. Needs ImageMagick for the sheet.
"""

from concurrent.futures import ThreadPoolExecutor
import hashlib, html, json, math, os, re, subprocess, sys, time, urllib.parse, urllib.request

API = "https://commons.wikimedia.org/w/api.php"
AGENT = {"User-Agent": "reference-pack-check/1.0"}
SIZED = re.compile(
    r"\d\s*-?(m|metres?|meters?|ft|feet|foot|years?|yrs?|jahre|ans|años)\b"
    r"|\b(planted|accessioned|tall|height|girth|circumference|champion|gepflanzt|planté)"
    r"|\b(naturdenkmal|pomnik przyrody|arbre remarquable|natural monument)",
    re.I,
)
PEOPLE = re.compile(
    r"\b(person|people|man|woman|men|women|boy|girl|child|children|standing|beside|next to)\b", re.I
)
PARTS = re.compile(
    r"herbari|illustration|seed|cone|fruit|flower|leaves|leaf|wood|timber|product|cuisine|food|map|disease"
    r"|cultivar|galls|fossil|bonsai|stamp|specimen",
    re.I,
)
FREE = re.compile(r"^(cc0|cc by(-sa)?[ -]|public domain|pd|attribution|no restrictions)", re.I)


def pace(host):
    """One request at a time to a Wikimedia host, whoever on this machine asks: 5 s between
    API calls, 0.25 s between pictures. Several species at once otherwise get HTTP 429."""
    import fcntl

    with open(f"/tmp/refs-pace-{os.getuid()}-{host}", "a+") as f:
        fcntl.flock(f, fcntl.LOCK_EX)
        f.seek(0)
        time.sleep(max(0, min(90, float(f.read() or 0) - time.time())))
        f.truncate(0)
        f.write(str(time.time() + (5 if "commons" in host else 0.25)))


def hold(host, seconds):
    with open(f"/tmp/refs-pace-{os.getuid()}-{host}", "w") as f:
        f.write(str(time.time() + seconds))


def get(url, tries=6):
    host = urllib.parse.urlparse(url).hostname or ""
    for n in range(tries):
        if "wikimedia.org" in host:
            pace(host)
        try:
            with urllib.request.urlopen(urllib.request.Request(url, headers=AGENT), timeout=40) as r:
                return r.read(), r.headers.get("Content-Type", ""), r.geturl()
        except urllib.error.HTTPError as e:
            if e.code not in (429, 503) or n == tries - 1:
                raise
            wait = min(90, int(e.headers.get("Retry-After") or 8 * (n + 1)) + 1)
            hold(host, wait) if "wikimedia.org" in host else time.sleep(wait)


def api(**q):
    q |= {"action": "query", "format": "json", "formatversion": "2"}
    for n in range(3):
        got = json.loads(get(API + "?" + urllib.parse.urlencode(q))[0])
        if "error" not in got:
            return got
        time.sleep(15 * (n + 1))  # "search is too busy" comes as a normal answer
    print("Commons:", got["error"]["info"])
    return {}


def files(got):
    """The free photographs of an answer that asked for ABOUT."""
    out = []
    for p in got.get("query", {}).get("pages", []):
        i = (p.get("imageinfo") or [{}])[0]
        m = {
            k: re.sub("<[^>]+>", "", str(v.get("value", ""))).strip()
            for k, v in i.get("extmetadata", {}).items()
        }
        if i.get("mime") in ("image/jpeg", "image/png") and FREE.match(m.get("LicenseShortName", "")):
            out.append(
                {
                    "title": p["title"],
                    "thumb": i["thumburl"],
                    "page": i["descriptionurl"],
                    "width": i["width"],
                    "height": i["height"],
                    "licence": m["LicenseShortName"],
                    "author": m.get("Artist", "")[:80],
                    "text": html.unescape(m.get("ImageDescription", "")),
                    "taken": m.get("DateTimeOriginal", ""),
                }
            )
    return out


ABOUT = {"prop": "imageinfo", "iiprop": "url|extmetadata|mime|size", "iiurlwidth": "250"}


def filed(name):
    """The photographs in the species' category on Commons and the ones below it: somebody
    named the plant, where a search only finds the words. Fourteen requests at most."""
    found, seen, todo = [], set(), [("Category:" + name, None)]
    for _ in range(14):
        if not todo:
            break
        title, on = todo.pop(0)
        seen.add(title)
        q = {"generator": "categorymembers", "gcmtitle": title, "gcmtype": "file|subcat", "gcmlimit": "50"}
        got = api(**q, **ABOUT, **({"gcmcontinue": on} if on else {}))
        found += files(got)
        below = [p["title"] for p in got.get("query", {}).get("pages", []) if p["title"].startswith("Category:")]
        todo += [(t, None) for t in below if t not in seen and not PARTS.search(t)]
        if on := got.get("continue", {}).get("gcmcontinue"):
            todo.append((title, on))
    return found


def naturalist(name):
    """Research-grade observations, so more than one person named the plant."""
    q = {
        "taxon_name": name,
        "photo_license": "cc0,cc-by,cc-by-sa",
        "quality_grade": "research",
        "order_by": "votes",
        "per_page": "20",
    }
    out = []
    for o in json.loads(get("https://api.inaturalist.org/v1/observations?" + urllib.parse.urlencode(q))[0])[
        "results"
    ]:
        for p in o["photos"][:2]:
            if p.get("license_code") in ("cc0", "cc-by", "cc-by-sa"):
                out.append(
                    {
                        "title": f"iNat:{o['id']}-{p['id']}",
                        "thumb": p["url"].replace("square", "small"),
                        "large": p["url"].replace("square", "large"),
                        "page": o["uri"],
                        "width": 1024,
                        "height": 1024,
                        "licence": p["license_code"],
                        "author": p["attribution"][:80],
                        "text": f"{o['taxon']['name']}. {o.get('description') or ''}",
                        "taken": o.get("observed_on") or "",
                    }
                )
    return out[:20]


def likely(found):
    """Captions that may give a size first, then those with a person, four photographs an
    author at most: one survey's series would fill the list."""

    def rank(p):
        return 0 if SIZED.search(p["text"]) else 1 if PEOPLE.search(p["text"]) else 2

    kept, by = [], {}
    for p in sorted(found, key=rank):
        by[p["author"]] = by.get(p["author"], 0) + 1
        if by[p["author"]] <= 4 or not p["author"]:
            kept.append(p)
    return kept


def photos(d, name, extra=""):
    os.makedirs(d + "/t", exist_ok=True)
    path = d + "/candidates.json"
    keep = json.load(open(path)) if os.path.exists(path) else []
    held = {p["title"] for p in keep}
    bad = re.compile(
        r"herbari|specimen|illustration|köhler|seed|map|distribution|stamp|painting|drawing|microscop"
        r"|catalogue|annual report",
        re.I,
    )
    q = {"generator": "search", "gsrnamespace": "6", "gsrlimit": "50"}
    found = [] if extra else filed(name)
    found += files(api(**q, gsrsearch=f'"{name}" {extra}'.strip(), **ABOUT))
    new = {p["title"]: p for p in found if p["title"] not in held and not bad.search(p["title"])}
    keep += likely(new.values())[:48]
    if not extra:
        keep += [p for p in naturalist(name)[:12] if p["title"] not in held]

    def small(n):
        path = f"{d}/t/{n:02d}.jpg"
        if os.path.exists(path):
            return ["-label", str(n), path]
        try:
            body = get(keep[n]["thumb"])[0]
            if body[:2] == b"\xff\xd8" or body[:4] == b"\x89PNG":
                open(path, "wb").write(body)
                return ["-label", str(n), path]
        except Exception:
            pass
        return []

    with ThreadPoolExecutor(4) as pool:
        tiles = sum(pool.map(small, range(len(keep))), [])
    with open(path, "w") as f:
        json.dump(keep, f, indent=1)
    subprocess.run(
        ["magick", "montage", *tiles, "-geometry", "180x180+3+3", "-tile", "10x", d + "/candidates.jpg"],
        check=True,
    )
    for n, p in enumerate(keep):
        said = SIZED.search(p["text"]) or PEOPLE.search(p["text"])
        start = max(0, said.start() - 60) if said else 0
        words = p["text"][start : start + (160 if said else 70)].replace("\n", " ")
        print(n, "*" if said else "", p["title"][5:85], "|", p["licence"], "|", words)


def take(d, n, slot):
    p = json.load(open(d + "/candidates.json"))[int(n)]
    url = (
        p["large"]
        if "large" in p
        else re.sub(r"/\d+px-", "/960px-", p["thumb"])
        if p["width"] > 960
        else p["thumb"]
    )
    try:
        body = get(url)[0]
    except Exception:
        body = get(p["thumb"])[0]
    open(f"{d}/{slot}.raw", "wb").write(body)
    kind = "png:" if body[:4] == b"\x89PNG" else "jpeg:"  # else ImageMagick takes ".raw" for a camera file
    subprocess.run(
        [
            "magick",
            f"{kind}{d}/{slot}.raw",
            "-auto-orient",
            "-resize",
            "1024x1024>",
            "-strip",
            "-quality",
            "86",
            f"{d}/{slot}.jpg",
        ],
        check=True,
    )
    path = d + "/photos.json"
    held = json.load(open(path)) if os.path.exists(path) else {}
    rows = subprocess.check_output(["magick", "identify", "-format", "%h", f"{d}/{slot}.jpg"])
    held[slot] = {k: p.get(k, "") for k in ("title", "page", "author", "licence", "text", "taken")}
    held[slot]["rows"] = int(rows)
    json.dump(held, open(path, "w"), indent=1)
    print("took", slot, p["title"])


def text(d, url):
    os.makedirs(d + "/pages", exist_ok=True)
    path = f"{d}/pages/{hashlib.sha256(url.encode()).hexdigest()[:16]}.txt"
    if not os.path.exists(path):
        body, kind, _ = get(url, 3)
        if "pdf" in kind or body[:4] == b"%PDF":
            open(path + ".pdf", "wb").write(body)
            t = subprocess.run(
                ["pdftotext", "-layout", path + ".pdf", "-"], capture_output=True, text=True
            ).stdout
        else:
            t = body.decode("utf8", "replace")
            t = re.sub(r"(?is)<(script|style|noscript).*?</\1>", " ", t)
            t = html.unescape(re.sub(r"(?s)<[^>]+>", " ", t))
        open(path, "w").write(re.sub(r"[ \t\r\f\v\u00a0]+", " ", re.sub(r"\s*\n\s*", "\n", t)))
    return open(path).read()


def plain(s):
    s = re.sub(r"\[\s*\w{1,3}\s*\]", " ", s)
    s = (
        re.sub(r"[\u2010-\u2015\u2212]", "-", s)
        .replace("\u2019", "'")
        .replace("\u201c", '"')
        .replace("\u201d", '"')
    )
    s = re.sub(r"(?<=[\d.,])\s+(?=\d)", "_", s)  # "in 2019 14 m" is two numbers
    return re.sub(r"\s+", "", s).lower()


def stands(quote, source):
    """Whether the quote stands word for word in the source, with no number cut short:
    "4 m tall" does not stand in "14 m tall"."""
    q = plain(quote)
    before = r"(?<![\d./])(?<!\d,)" if q[:1].isdigit() else ""
    after = r"(?!\d|[.,/]\d)" if q[-1:].isdigit() else ""
    return len(quote) > 8 and bool(re.search(before + re.escape(q) + after, plain(source)))


UNIT = {
    "mm": 0.001,
    "millimetre": 0.001,
    "millimeter": 0.001,
    "cm": 0.01,
    "centimetre": 0.01,
    "centimeter": 0.01,
    "m": 1,
    "metre": 1,
    "meter": 1,
    "ft": 0.3048,
    "feet": 0.3048,
    "foot": 0.3048,
    "'": 0.3048,
    "in": 0.0254,
    "inch": 0.0254,
    "inche": 0.0254,
    '"': 0.0254,
}
NUMBER = r"\d+(?:\.\d+)?"
MEASURE = re.compile(
    rf"({NUMBER}(?:\s*(?:-|to|or|and|x|by|up to|\()+\s*{NUMBER})*)\s*-?\s*({'|'.join(sorted(map(re.escape, UNIT), key=len, reverse=True))})(?:s|\.)?(?![a-z])"
)


def digits(s):
    """1,200 is 1200, but 14,5 is 14.5 and 0,125 is 0.125."""
    s = re.sub(r"(?<![\d.,])0,(?=\d)", "0.", s)
    s = re.sub(r"(\d),(\d{3})\b", r"\1\2", s)
    return re.sub(r"(\d),(\d{1,2})(?!\d)", r"\1.\2", s)


def normalize_measurements(quote):
    q = (
        quote.lower()
        .replace("\u00bd", ".5")
        .replace("\u00bc", ".25")
        .replace("\u2032", "'")
        .replace("\u2033", '"')
        .replace("\u2019", "'")
        .replace("\u201d", '"')
    )
    q = re.sub(r"[\u2010-\u2015\u2212\u00d7]", "-", q)
    q = digits(q)
    q = re.sub(
        r"\b(one|two|three|four|five|six|eight|ten)\b",
        lambda m: str(
            {"one": 1, "two": 2, "three": 3, "four": 4, "five": 5, "six": 6, "eight": 8, "ten": 10}[m[1]]
        ),
        q,
    )
    for part, end in (("1/2", ".5"), ("3/4", ".75"), ("1/4", ".25")):
        q = re.sub(rf"(\d+)[ -]{part}", rf"\g<1>{end}", q).replace(part, "0" + end)
    return q


def supported(value, quote):
    """Whether this length in metres stands in the quote with its own unit, to 6 %."""
    q = normalize_measurements(quote)
    return any(
        abs(float(n) * UNIT[unit] - value) <= 0.06 * value + 1e-6
        for text, unit in MEASURE.findall(q)
        for n in re.findall(NUMBER, text)
    )


UNITS = "|".join(sorted(map(re.escape, UNIT), key=len, reverse=True))
LEAST = re.compile(
    rf"(?<!less )(?<!no more )(?<!rarely )(?<!seldom )(?:than|over|above|exceed(?:s|ing)?)\s*({NUMBER})\s*({UNITS}|[\u2019\u2032])|({NUMBER})\s*({UNITS})?s?\.?\s*(?:\([^)]*\)\s*)?(?:or more|\+)"
)


def least(f):
    """Whether a size with one value is only a lower bound in its own quote: "wider than 8 metres", "15 m or more"."""
    if not f.get("high") or f.get("low") not in (None, f["high"]):
        return False
    said = LEAST.findall(digits(f["quote"].lower()))
    return any(
        abs(float(a or c) * UNIT.get(b or d or "ft", 0.3048) - f["high"]) <= 0.06 * f["high"]
        for a, b, c, d in said
    )


PERSON = 1.7  # metres, somebody standing


def beside(tree, person, rows):
    """The height of a plant from a person at its foot: [top, foot] of each, in the pixel
    rows of a photograph that has so many."""
    if not all(0 <= y <= rows for y in (*tree, *person)):
        raise ValueError(f"a row lies outside the photograph, which has {rows}")
    high, tall = tree[1] - tree[0], person[1] - person[0]
    if tall < 20 or high <= 0:
        raise ValueError("the person is too small to measure by")
    if tree[0] < 3:
        raise ValueError("the top of the plant is cut off")
    if abs(tree[1] - person[1]) > tall / 4:
        raise ValueError("the person does not stand level with the foot of the plant")
    return PERSON * high / tall


YEARS = r"(?:years?|yrs?|jahre|jährig|ans|años|anos|anni|jaar|lat|let)"
PLANTED = r"\w*(?:plant|pflanz|piant|sow|accession)\w*"
MONTH = r"(?:jan|feb|mar|apr|may|jun|jul|aug|sep|oct|nov|dec)[a-z]*"
TAKEN = re.compile(
    rf"(?:taken (?:on|in) )?(?:\d\d? {MONTH} |{MONTH} (?:\d\d?, )?)?((?:1[89]|20)\d\d)(?:[-:]\d\d[-:]\d\d)?"
    r"(?:[ t,]+\d\d?:\d\d(?::\d\d)?z?)?(?: \(according to exif data\))?"
)


def aged(value, quote):
    """Whether the quote gives this number of years, alone or as an end of a range."""
    n, to = rf"(?<![\d.,/]){re.escape(str(value))}(?![\d/]|[.,]\d)", r"\s*(?:[-\u2013]|to|or|and|bis)\s*"
    return bool(re.search(rf"{n}(?:{to}\d+)?\s*-?\s*{YEARS}\b", digits(quote.lower())))


def planted(value, quote):
    """Whether the quote names this year as the one of the planting: nothing but a day, a
    month or a small word stands between, and the year is no decade, range or guess."""
    n = rf"(?<![\d/\u2013-]){int(value):04}(?![\ds/?]|\s*(?:[-\u2013?]|or\b|to\b|bis\b))"
    small = rf"(?:[\s:]|\b(?:in|on|the|year|date|im|jahr|en|\d\d?|{MONTH})\b[,.]?)*"
    return bool(re.search(rf"\b{PLANTED}{small}{n}|{n} {PLANTED}", quote.lower()))


def year(taken):
    """The year a photograph was taken in, or None when its date is a range or a guess."""
    day = TAKEN.fullmatch(" ".join(taken.lower().split()))
    return int(day[1]) if day else None


def sized(d, photo, said):
    """What a photograph shows, as `stage` and `known_by` of pairs.json want it. A size its
    own source does not support is refused."""
    what = said["what"]
    if what == "person":
        high = beside(said["tree"], said["person"], photo["rows"])
        return f"about {high:.2g} m tall", f"a person at its foot, taken as {PERSON} m"
    quote, value = said["quote"], said["value"]
    source = text(d, said["url"]) if said.get("url") else photo["text"]
    if not stands(quote, source):
        raise ValueError("quote is not in the source")
    if what == "planted":
        taken = year(photo["taken"])
        if not planted(value, quote):
            raise ValueError(f"the quote does not say it was planted in {value}")
        if not taken or taken < value:
            raise ValueError("planted, but the photograph has no later date of its own")
        stage = f"{taken - value} years old"
    elif what == "age_years":
        if not aged(value, quote):
            raise ValueError(f"{value} years is not in the quote")
        stage = f"{value} years old"
    elif what in ("height_m", "trunk_diameter_m", "trunk_girth_m"):
        if not supported(value, quote):
            raise ValueError(f"{value} m is not in the quote")
        across = value / math.pi if what == "trunk_girth_m" else value
        stage = f"{value:g} m tall" if what == "height_m" else f"trunk {across:.2g} m thick"
    else:
        raise ValueError(f"no such measure: {what}")
    where = urllib.parse.urlparse(said["url"]).hostname if said.get("url") else "its caption"
    return stage, f'{where}: "{quote if len(quote) < 80 else quote[:77] + "..."}"'


def photographs(d, pack):
    """Every photograph taken gets its stage, or "size unknown" and why."""
    path = d + "/photos.json"
    held = json.load(open(path)) if os.path.exists(path) else {}
    said, known = pack.setdefault("photographs", {}), 0
    for slot, photo in held.items():
        size = said[slot] = said[slot] if isinstance(said.get(slot), dict) else {}
        why = size.get("unknown")
        try:
            if not why:
                size["stage"], size["known_by"] = sized(d, photo, size)
                known += 1
                continue
        except KeyError as e:
            why = f"no {e.args[0]} is given"
        except Exception as e:
            why = str(e)
        if not size.get("unknown"):
            print("NO SIZE", slot, "|", why)
        size["stage"], size["known_by"] = "size unknown", why
    print(f"{known} of {len(held)} photographs have a size or an age")


def check(d):
    pack = json.load(open(d + "/pack.json"))
    good = bad = 0
    for f in pack["facts"]:
        try:
            ok = stands(f["quote"], text(d, f["url"]))
            why = "" if ok else "quote is not on the page"
        except Exception as e:
            ok, why = False, f"page not reachable: {e}"
        good, bad = good + ok, bad + (not ok)
        f["quote_found"] = ok
        if "low" in f or "high" in f:
            f["not_in_quote"] = [k for k in ("low", "high") if f.get(k) and not supported(f[k], f["quote"])]
        if not ok:
            print("NOT FOUND", f["what"], "|", f["url"], "|", why)
    photographs(d, pack)
    with open(d + "/checked.json", "w") as f:
        json.dump(pack, f, indent=1)
    print(f"{good} quotes found word for word, {bad} not")


if __name__ == "__main__":
    {"photos": photos, "take": take, "check": check, "page": lambda d, u: print(text(d, u)[:60000])}[
        sys.argv[1]
    ](*sys.argv[2:])
