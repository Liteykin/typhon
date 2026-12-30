"""`itemgetter` and other functions of `operator` that aren't supported in this form."""

import operator
from operator import attrgetter, itemgetter, methodcaller

key = "name"
rows = [{"name": "a"}, {"name": "b"}]
print(sorted(rows, key=itemgetter(key)))
print(sorted([(1, "a")], key=itemgetter(2)))
print(sorted(rows, key=attrgetter("size")))
print(sorted(["a"], key=methodcaller("upper case")))
print(operator.add([1], 2))
print(operator.iadd([1], [2]))
print(itemgetter)
