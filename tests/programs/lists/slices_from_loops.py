"""Slices that take what a loop gives, and `max` of several values by a key."""

import sys

one = len(sys.argv)
arr = [5, 3, 8, one, 9, 2]
arr[:3] = reversed(arr[:3])
print(arr)
arr[1 : one + 3] = reversed(arr[1 : one + 3])
print(arr)
arr[::2] = range(3)
print(arr)
arr[one:] = (x * x for x in arr)
print(arr)
arr[:0] = map(abs, [-1, -2])
arr[len(arr) :] = filter(None, [0, 7, 0, 8])
print(arr)
words = ["a", "bb", "ccc"]
print(max("abc", "de", key=len), min("abc", "de", key=len), max(words[0], words[2], words[1], key=lambda w: -len(w)))
best = ""
for start in range(4):
    best = max(best, "abcd"[start : start + 2], key=len)
print(
    best,
    max(3, -7, 5, key=abs),
    min(one, 2, key=lambda x: -x),
    max([1, 2], [3], key=len),
    max((1, 2), (0, 3), key=lambda p: p[1]),
)
board = [[1, 2, 3], [4, 5, 6]]
for column in zip(*board, strict=False):
    print(column, sum(column))
