"""`key=counts.get`, and the order of tuples of different lengths like `sys.version_info`."""

import sys
from collections import Counter, defaultdict

counts = {"a": 3, "b": 1}
print(max(counts, key=counts.get), min(counts, key=counts.get))
print(sorted(counts, key=counts.get, reverse=True), min(["a", "b"], key=lambda w: counts.get(w)))
words = Counter("hello world")
print(max(words, key=words.get), sorted(words, key=words.get)[:2])
d: defaultdict[str, float] = defaultdict(float)
d["x"] += 1.5
d["y"] += 0.5
print(max(d, key=d.get))
print(
    sys.version_info >= (3, 10),
    sys.version_info > (3, 15, 3, "final", 0),
    sys.version_info[:2] == (3, 15),
    sys.version_info < (3, 15),
)
print(sys.version_info[0] == 3, sys.version_info <= (4,))
if sys.version_info >= (3, 11):
    print("new")
a = (1, "b", 2.0)
for b in [(1, "b"), (1, "a"), (1, "c"), (0, "z"), (2, "a")]:
    print(a < b, a <= b, a > b, a >= b, b < a)
print((1, (2, 3)) < (1, (2, 3), 5), (1, 2, 3) < (1.5,), (1.0, 2) > (1,))
