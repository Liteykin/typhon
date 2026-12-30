"""`try` in loops and in each other, with `break`, `continue`, `return` and `finally`."""


def g(xs: list[int], i: int) -> int:
    return xs[i]


def h(xs: list[int], i: int) -> int:
    total = 0
    for k in range(3):
        try:
            total += g(xs, i + k)
        except IndexError:
            total -= 100
            continue
        finally:
            total += 1
        if total > 50:
            break
    else:
        return total
    return -total


def nested(n: int) -> str:
    out = ""
    try:
        out += "a"
        try:
            out += "b"
            if n == 1:
                raise ValueError("inner")
            if n == 2:
                raise TypeError("inner2")
            if n == 3:
                return out + "ret"
            out += "c"
        except ValueError as e:
            out += "[" + str(e) + "]"
            if n == 1:
                raise RuntimeError("from handler") from e
        finally:
            out += "f"
    except RuntimeError as e:
        out += "{" + str(e) + "}"
    except TypeError as e:
        out += "<" + str(e) + ">"
    finally:
        out += "F"
        print("finally", out)
    return out


print(h([1, 2, 3], 0), h([1, 2, 3], 1), h([1, 60, 3], 0), h([], 0))
for i in range(5):
    print(i, nested(i))


def again(n: int) -> None:
    try:
        try:
            raise KeyError(n)
        except KeyError:
            print("first")
            raise
    except LookupError as e:
        print("second", e)


again(5)
