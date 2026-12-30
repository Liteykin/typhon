"""A list as a key in a comprehension with several loops."""

print({[x]: y for x in range(3) for y in range(3)})
