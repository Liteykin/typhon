"""Where the library takes an object below a tuple, bytes, a set or a number."""

import copy
import hashlib
import json
import pickle
import struct
import sys
from typing import Any


class Digest(bytes):
    pass


class Buffer(bytearray):
    pass


class Tags(frozenset[str]):
    pass


class Pair(tuple[str, int]):
    pass


class Row(tuple[str, ...]):
    pass


n = len(sys.argv)
d, b = Digest(b"abc"), Buffer(b"xyz")
print(b"-".join([d, b"q", d]), b"".join([b]))
data = bytearray(b"12")
data += d
data += b
data.extend(d)
data[0:1] = d
print(data, d + b, b + d, bytes(b) + d, d in b"xabcx", d.replace(b"b", d), d.join([b"1", b"2"]))
print(hashlib.sha256(d).hexdigest()[:8], hashlib.md5(b).hexdigest()[:8], struct.unpack(">BH", d), struct.pack("3s", d))
print(d.startswith((b"x", b"a")), sorted([d, b"b"]), [d, b"b"], max(d, b"b"), d if n else b"c")
s = {"a", "b"}
s |= Tags("bc")
s.update(Tags("d"))
s -= Tags("a")
print(sorted(s), sorted(s & Tags("bz")), Tags("a") in {Tags("a")}, Tags("a") == {"a"}, {"a"} >= Tags("a"))
pairs = [Pair(("b", 2)), Pair(("a", n))]
print(dict(pairs), sorted(pairs), {k: v for k, v in pairs}, pairs[0] in pairs, [*map(len, pairs)])
for name, count in sorted(pairs, key=lambda pair: pair[1]):
    print(name, count)
names, counts = zip(*[tuple(pair) for pair in pairs])
print(names, counts, list(zip(Row("ab"), Row("cd"))), "".join(Row("xy")))
xs = ["z"]
xs += Row("ab")
xs.extend(Row("c"))
print(xs, xs + list(Row("d")), set(Row("aab")) == {"a", "b"})


def first(row: Row | tuple[str, ...]) -> str:
    return row[0]


print(first(Row("q")), first(("r",)), isinstance(d, (str, bytes)), issubclass(Digest, bytes), issubclass(Pair, tuple), Digest.__name__)
print(Digest.fromhex("6162"), Buffer.fromhex("6162"), type(Digest.fromhex("61")).__name__, dict.fromkeys(Tags("a"), 1))


class P(tuple[int, int]):
    def total(self) -> int:
        return self[0] + self[1]


class R(tuple[str, ...]):
    pass


class B(bytes):
    pass


class A(bytearray):
    pass


class F(frozenset[str]):
    pass


class Z(complex):
    pass


n = len(sys.argv)
print(json.dumps(P((n, 2))), json.dumps({"r": R("ab")}))
print(Z("1+2j"), Z("1+2j").conjugate(), abs(Z(3, 4)), Z(1.5), Z(n, 2))
for thing in (P((n, 2)), R("ab"), B(b"x"), A(b"y"), Z(1)):
    pass
p = pickle.loads(pickle.dumps(P((n, 2))))
print(p, type(p).__name__)
print(copy.copy(P((n, 2))), copy.deepcopy(R("ab")), type(copy.copy(B(b"x"))).__name__, copy.copy(A(b"x")))
