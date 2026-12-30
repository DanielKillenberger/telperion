"""Single trees out of the Munich archive by range requests: its tree zip lies uncompressed inside the outer one.
fetch.py list <out>            every entry
fetch.py get <folder> <id>...  those trees, as text points"""
import io, os, sys, time, urllib.error, urllib.request, zipfile, zlib
from concurrent.futures import ThreadPoolExecutor
URL = "https://ndownloader.figshare.com/files/41996031"

def get(lo, hi):
    for k in range(6):
        try:
            q = urllib.request.Request(URL, headers={"Range": f"bytes={lo}-{hi}", "User-Agent": "generic-client"})
            with urllib.request.urlopen(q, timeout=60) as r:
                assert r.status == 206
                return r.read(), int(r.headers["Content-Range"].split("/")[1])
        except (urllib.error.URLError, OSError) as e:
            if k == 5: raise
            time.sleep(2 ** k)

class Part(io.RawIOBase):
    def __init__(s, at, n): s.at, s.n, s.p = at, n, 0
    def seekable(s): return True
    def readable(s): return True
    def tell(s): return s.p
    def seek(s, o, w=0):
        s.p = (0, s.p, s.n)[w] + o
        return s.p
    def readinto(s, b):
        n = min(len(b), s.n - s.p)
        if n <= 0: return 0
        b[:n] = get(s.at + s.p, s.at + s.p + n - 1)[0]
        s.p += n
        return n

def inner():
    size = get(0, 0)[1]
    outer = zipfile.ZipFile(io.BufferedReader(Part(0, size), 1 << 16))
    e = next(i for i in outer.infolist() if i.filename.endswith("Dataset_tree.zip"))
    assert e.compress_type == 0
    h = get(e.header_offset, e.header_offset + 29)[0]
    at = e.header_offset + 30 + int.from_bytes(h[26:28], "little") + int.from_bytes(h[28:30], "little")
    return at, e.file_size

if __name__ == "__main__":
    at, size = inner()
    z = zipfile.ZipFile(io.BufferedReader(Part(at, size), 4 << 20))
    if sys.argv[1] == "list":
        open(sys.argv[2], "w").writelines(f"{i.file_size} {i.compress_size} {i.filename}\n" for i in z.infolist() if not i.is_dir())
    else:
        names = {os.path.splitext(os.path.basename(i.filename))[0]: i for i in z.infolist()}
        def one(t):
            i, to = names[t], f"{sys.argv[2]}/{t}.txt"
            if os.path.exists(to): return
            raw = get(at + i.header_offset, at + i.header_offset + i.compress_size + 400)[0]
            skip = 30 + int.from_bytes(raw[26:28], "little") + int.from_bytes(raw[28:30], "little")
            body = raw[skip: skip + i.compress_size]
            if i.compress_type == 8: body = zlib.decompress(body, -15)
            assert zlib.crc32(body) == i.CRC
            open(to + ".part", "wb").write(body); os.rename(to + ".part", to)
        with ThreadPoolExecutor(4) as p: list(p.map(one, sys.argv[3:]))
