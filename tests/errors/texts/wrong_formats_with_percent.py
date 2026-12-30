"""Formats with `%` that don't fit their values."""

print("%s %s" % (1,))
print("%s" % (1, 2))
print("%(a)s" % (1,))
print("%5.2q" % 1)
print("%" % 1)
print("%d" % "a", "%c" % 2.5)
