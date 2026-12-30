from shapes import SIZE


def more(n: int) -> int:
    from shapes import SAME

    return SIZE + n if n > 2 else n + SAME["x"]
