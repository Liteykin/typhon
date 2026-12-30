"""A copy of an object of the library goes its own way."""

import copy
import random
import sys
from array import array
from collections import Counter, OrderedDict, defaultdict, deque

n = len(sys.argv)
source = random.Random(n)
source.random()
twin = copy.copy(source)
print([source.random() for _ in range(3)] == [twin.random() for _ in range(3)])
source.random()
print(source.random() == twin.random())
numbers = array("i", [1, 2, n])
other = copy.copy(numbers)
other.append(4)
print(numbers, other, copy.deepcopy(numbers) == numbers)
line = deque([n], maxlen=3)
longer = copy.copy(line)
longer.append(2)
print(line, longer)
counts = Counter("aab")
more = copy.copy(counts)
more["z"] += 1
print(counts, more)
groups = defaultdict(list, {n: [1]})
shared = copy.copy(groups)
shared[2].append(3)
shared[n].append(5)
print(groups, shared)
ordered = OrderedDict(a=1)
last = copy.copy(ordered)
last["b"] = n
print(ordered, last)
