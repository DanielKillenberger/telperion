#!/usr/bin/env python3
"""Refuse a zip that names a folder of the machine it was built on.

    scripts/check-zip-paths.py <zip> <build-dir> <folder>...

Every file is read unpacked, as bytes and as UTF-16, which Unreal's strings are.
A folder is found by its full path, also after a row of `../`, and by the path
a file under <build-dir> reaches it by, as a library's search path does.
"""
import os
import re
import sys
import zipfile


def patterns(build_dir, folders):
    texts = set()
    for folder in {f(d) for d in [build_dir, *folders] for f in (os.path.abspath, os.path.realpath)}:
        texts.add(folder)
        for start in {os.path.abspath(build_dir), os.path.realpath(build_dir)}:
            way = os.path.relpath(folder, start)
            rest = re.sub(r"^(\.\./)+", "", way)
            if way.startswith("../") and rest != "..":
                texts.add("../" + rest)
    texts.discard("/")
    found = "|".join(re.escape(t) for t in sorted(texts, key=len, reverse=True))
    return re.compile(rf"(?:{found})(?![\w.-])[^\0\s\"':\]]*")


def named(archive, pattern):
    for name in archive.namelist():
        held = archive.read(name)
        for text in (held.decode("latin-1"), *(held[i:].decode("utf-16-le", "replace") for i in (0, 1))):
            yield from ((name, hit) for hit in {m.group() for m in pattern.finditer(text)})


if __name__ == "__main__":
    if len(sys.argv) < 4:
        sys.exit(__doc__)
    with zipfile.ZipFile(sys.argv[1]) as zipped:
        hits = sorted(set(named(zipped, patterns(sys.argv[2], sys.argv[3:]))))
    for name, hit in hits:
        print(f"{name}: {hit}", file=sys.stderr)
    sys.exit(f"{len(hits)} paths of the build machine in {sys.argv[1]}" if hits else 0)
