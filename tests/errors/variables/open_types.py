"""Lists, dictionaries and tuples of `None` or of nothing, without a type."""

a = (None, 2)
b = [None]
c = {"a": None}
d = [[]]
match (None, 0.5):
    case (None, x):
        print(x)
match [None], 1:
    case _:
        pass
e = []
f = None
