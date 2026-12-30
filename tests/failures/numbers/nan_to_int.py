"""`int` of something that isn't a number."""

x = 1e308 * 10
print(int(x - x))
