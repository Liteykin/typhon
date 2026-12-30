"""`%` with tuples of any length."""


def of_tuple(row: tuple[int, ...]) -> str:
    return "%s" % row


print("%s %s" % tuple([1, 2]))
