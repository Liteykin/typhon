"""`update(**...)`, which isn't supported yet."""

ages = {"Ada": 36}
ages.update(**{"Alan": 41})
best = max(ages, key=str)
print(list(map(str, ages)), "%s" % ages)
