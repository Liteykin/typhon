"""What a block imports can only be used inside of it."""

for number in [1, 2]:
    import math
    from json import dumps

if number > 1:
    from collections import OrderedDict as Ordered

print(math.pi, dumps(number), math.floor(1.5), Ordered())
