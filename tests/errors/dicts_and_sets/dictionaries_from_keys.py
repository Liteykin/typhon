"""Wrong arguments for `dict.fromkeys`."""

make = dict.fromkeys
print(dict.fromkeys())
print(dict.fromkeys(iterable=[1]))
print(dict.fromkeys([1], 2, 3))
print(dict.fromkeys(*[[1], 2]))
print(dict.fromkeys([1], value=2))
ages = dict.fromkeys([1, 2])
ages[1] = 5
