"""A loop over the items of a dictionary that takes one out of it."""

d = {1: 2, 5: 6}
for k, v in d.items():
    print(k)
    del d[k]
print("no")
