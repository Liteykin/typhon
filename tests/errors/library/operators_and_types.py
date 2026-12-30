"""`itemgetter(2)` of a pair, and a missing attribute for `attrgetter`."""

import operator
from operator import attrgetter, itemgetter

rows = [{"name": "a"}, {"name": "b"}]
print(sorted([(1, "a")], key=itemgetter(2)))
print(sorted(rows, key=attrgetter("size")))
print(operator.add([1], 2))
print(operator.neg("a"))
