"""components.py <png> ...: each still's 8-connected foreground components.

Foreground is every pixel more than 30 (summed over RGB, of 765) from the
top-left pixel's colour. Prints the count and the largest sizes in pixels,
and exits 1 unless every still is one component: a leaf whose leaflets all
touch it.
"""
import subprocess
import sys


def components(path):
    size = subprocess.run(
        ["magick", "identify", "-format", "%w %h", path],
        capture_output=True, check=True, text=True,
    ).stdout.split()
    w, h = int(size[0]), int(size[1])
    raw = subprocess.run(
        ["magick", path, "-depth", "8", "rgb:-"], capture_output=True, check=True
    ).stdout
    ground = raw[0:3]
    fore = bytearray(w * h)
    for i in range(w * h):
        p = raw[3 * i:3 * i + 3]
        fore[i] = sum(abs(p[c] - ground[c]) for c in range(3)) > 30
    sizes = []
    for start in range(w * h):
        if fore[start] != 1:
            continue
        fore[start] = 2
        stack, n = [start], 0
        while stack:
            i = stack.pop()
            n += 1
            x, y = i % w, i // w
            for ny in range(max(y - 1, 0), min(y + 2, h)):
                for nx in range(max(x - 1, 0), min(x + 2, w)):
                    j = ny * w + nx
                    if fore[j] == 1:
                        fore[j] = 2
                        stack.append(j)
        sizes.append(n)
    return sorted(sizes, reverse=True)


whole = True
for path in sys.argv[1:]:
    sizes = components(path)
    whole &= len(sizes) == 1
    print(path.split("/")[-1], len(sizes), sizes[:10])
sys.exit(0 if whole else 1)
