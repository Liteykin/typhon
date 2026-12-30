"""A generator that only gives `None`, and everything that can be made of it."""

from collections.abc import Iterator


def pause() -> Iterator[None]:
    yield None
    yield


def pair(n: int) -> tuple[int, str | None]:
    return n, None


def takes(xx: tuple[int, str | None]) -> None:
    print(xx, xx[1], xx[1] is None)


print(list(pause()))
print(tuple(pause()))
print(set(pause()))
print([x for x in pause()])
print({x for x in pause()})
print({x: 1 for x in pause()})
print({1: x for x in pause()})
print(sorted([1, 2]), len(list(pause())))
print(None in pause(), all(pause()), any(pause()))
print([*pause()], (*pause(),), {*pause()})
xs: list[str | None] = list(pause())
xs.append("a")
print(xs, xs[0] is None)
ys: set[int | None] = set(pause())
ys.add(3)
print(len(ys), None in ys, 0 in ys, 3 in ys)
zs: tuple[int | None, ...] = tuple(pause())
print(zs, len(zs), zs[1])


def count_none(x: list[float | None]) -> int:
    return len([y for y in x if y is None])


print(count_none(list(pause())))
print(str(list(pause())), f"{list(pause())}", repr(tuple(pause())))
print(list(pause()) == [None, None], list(pause()) + [None])

y: str | None
for y in pause():
    print(y, y is None)
z: int | None = 3
for z in pause():
    print(z, z is None)
w: int | str | None = "a"
for w in pause():
    print(w, w is None)
v: list[int] | None = [1]
for v in pause():
    print(v, v is None)
for u in pause():
    print(u, u is None)
s: str | None
s = None
print(s)
for i, a in enumerate(pause()):
    print(i, a)
b: tuple[int, str | None]
for b in enumerate(pause()):
    print(b)
all_none: list[int | None] = [None for _ in pause()]
print(all_none)
same_none: list[int | None] = [c for c in pause()]
print(same_none)
o: object
for o in pause():
    print(o)

for bb in enumerate(pause()):
    print(bb)
cc: tuple[int, str | None]
for cc in enumerate(pause()):
    print(cc, cc[1])
xx: tuple[int, str | None] = (1, None)
print(xx, xx[1], xx[1] is None)
yy: tuple[int, str | None] = xx
print(yy, yy[1])
takes(xx)
takes(pair(3))
for dd in zip([1, 2], pause()):
    print(dd)
many: list[tuple[int, str | None]] = [(1, None), pair(2)]
print(many)
print([pair(n) for n in range(2)])
print(list(enumerate(pause())))
print(dict(enumerate(pause())))
print(tuple(pause()), set(pause()))
print(next(pause()), max([1, 2]))
