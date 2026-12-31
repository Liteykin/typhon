# Later on Windows: antigravity
# Python can fly, and this shows how.
import hashlib
import webbrowser

_is_read = False

# Only the first import opens the page.
def _fly() -> None:
    global _is_read
    if not _is_read:
        _is_read = True
        webbrowser.open("https://xkcd.com/353/")

def geohash(latitude: float, longitude: float, datedow: bytes) -> None:
    text = hashlib.md5(datedow, usedforsecurity=False).hexdigest()
    p, q = [("%f" % float.fromhex("0." + part)) for part in (text[:16], text[16:32])]
    print("%d%s %d%s" % (latitude, p[1:], longitude, q[1:]))
