"""`reversed` turns a range around, whatever its step is."""

for number in reversed(range(10, 0, -1)):
    print(number, end=" ")
for number in reversed(range(3, 8)):
    print(number, end=" ")
for number in reversed(range(0, 10, 3)):
    print(number, end=" ")
print()
for place, number in enumerate(reversed(range(5))):
    print(place, number, end=" ")
for number, letter in zip(reversed([1, 2, 3]), reversed("abc")):
    print(number, letter, end=" ")
print(list(reversed(range(5, 1, -1))), sum(reversed(range(4, 0, -1))))
