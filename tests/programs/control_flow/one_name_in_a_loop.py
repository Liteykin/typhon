"""One name in a loop gets the whole item, however it is written and whatever it was called before."""

from os import getcwd as place

print([place * 2 for place in [1, 2]], {place: 1 for place in "ab"}, place() != "")
print([(x) for (x) in [3, 4]])
for (number) in [5, 6]:
    print(number)
for ((letter)) in "cd":
    print(letter)
for (first,) in [(7,), (8,)]:
    print(first)
print([one for one, in [(9,), (10,)]], [two for (two), in [(11,)]])
