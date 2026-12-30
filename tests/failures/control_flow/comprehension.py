"""A division by zero in a list comprehension."""

xs = [2, 1, 0]
print([10 // x for x in xs if x > 0])
print([10 // x for x in xs])
