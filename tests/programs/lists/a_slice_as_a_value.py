"""A `slice` in a variable, in a program without anything else like it."""

part = slice(1, 3)
print([1, 2, 3, 4][part], "abcd"[part])
