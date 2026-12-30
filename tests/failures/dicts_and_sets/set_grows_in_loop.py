"""A loop over a set that puts something into it."""

s = {1, 2, 3}
for k in s:
    print(k)
    s.add(k + 10)
print("no")
