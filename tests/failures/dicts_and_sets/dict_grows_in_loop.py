"""A loop over a dictionary that puts something into it."""

d = {1: 2}
for k in d:
    print(k)
    d[k + 1] = 3
print("no")
