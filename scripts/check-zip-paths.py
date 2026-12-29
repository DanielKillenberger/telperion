#!/usr/bin/env python3
"""Refuse a zip that names a folder of the machine it was built on.

    scripts/check-zip-paths.py <zip> <folder>...

Every file is read unpacked, as UTF-8 and as UTF-16, which Unreal's strings are.
A folder is found by its full path, and after `../` by the end of its path from
any folder above it: `../../ada/engine` names /home/ada/engine.
"""
import os
import re
import sys
import zipfile


def pattern(folders):
    texts = set()
    for folder in {way(f) for f in folders for way in (os.path.abspath, os.path.realpath)}:
        texts.add(folder)
        parts = folder.strip("/").split("/")
        texts.update("../" + "/".join(parts[i:]) for i in range(len(parts)))
    found = "|".join(re.escape(text) for text in sorted(texts, key=len, reverse=True))
    return re.compile(rf"(?:{found})(?=[/\0-\x20\"'`:;,)>\]\ufffd]|$)[^\0\s\"':\]]*")


def named(archive, wanted):
    for name in archive.namelist():
        held = archive.read(name)
        texts = [held.decode("utf-8", "replace"), *(held[i:].decode("utf-16-le", "replace") for i in (0, 1))]
        yield from ((name, hit.group()) for text in texts for hit in wanted.finditer(text))


if __name__ == "__main__":
    if len(sys.argv) < 3:
        sys.exit(__doc__)
    with zipfile.ZipFile(sys.argv[1]) as zipped:
        hits = sorted(set(named(zipped, pattern(sys.argv[2:]))))
    for name, hit in hits:
        print(f"{name}: {hit}", file=sys.stderr)
    sys.exit(f"{len(hits)} paths of the build machine in {sys.argv[1]}" if hits else 0)
