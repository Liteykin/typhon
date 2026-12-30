"""`dict(x=1)` and `update(x=1)`: names as keys, in the order in which they are written."""


def show(name: str) -> int:
    print("asked", name)
    return len(name)


a = dict(x=1, y=2)
b = dict(a, z=3, x=9)
c = dict(**a)
d: dict[str, float] = dict(w=1.5, class_=2.5)
print(a, b, c, d, dict(b), dict([("k", 1)]), dict({"q": 1}, r=2,), dict(a,))
c["x"] = 100
print(a["x"], c["x"], list(b), dict(one=dict(two=[3])))
a.update(z=show("z"), y=show("yyy"))
print(a)
a.update(b, new=show("new"))
print(a)
a.update({"m": 1}, m=2)
a.update({"only": 5})
print(a)


def make(**options: int) -> dict[str, int]:
    return dict(options, extra=1)


print(make(p=1), make())
for key, value in dict(u="1", v="2").items():
    print(key, value)
e: dict[str, list[int]] = {}
e.update(k=[], j=[1])
print(e)
if dict(a=1) == {"a": 1}:
    print("same")
