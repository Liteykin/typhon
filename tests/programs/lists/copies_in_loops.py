"""Loops over a copy of what they change, and over one of what they only read."""

xs = [1, 2, 3]
for x in xs[:]:
    if x in xs and 2 in xs:
        xs.remove(x)
print(xs)
ys = "abc"
for c in list(ys):
    print(c in ys, ys.find(c), ys.replace(c, ys), "x".join(ys))
zs = [1, 2]
for z in list(zs):
    zs.insert(0, z)
print(zs)
