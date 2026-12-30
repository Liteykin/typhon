"""`max` and `sorted` ask `key` for each value, so `partial` can't have some of them already."""

from functools import partial

words = ["cc", "a"]
print(partial(max, "a")("bbb", key=len))
print(partial(sorted, words)(key=len))
