"""More nested `try` blocks, written by `tests/fuzz/fuzz.py`."""


class E0(Exception):
    pass


class E1(E0):
    pass


class E2(E0):
    def __init__(self, code: int, text: str) -> None:
        super().__init__(text, code)
        self.code = code


class E3(ValueError):
    def __init__(self, code: int) -> None:
        self.items = [code]

    def __str__(self) -> str:
        return "E3:" + str(self.items)


def f1(a: int, s: str, xs: list[int]) -> int:
    x = 1
    t = s
    ys = xs
    d = {"1": 2, "a": 5}
    try:
        try:
            try:
                for k2 in range(4):
                    try:
                        print("p", d[str(1)])
                    except RuntimeError as e3:
                        print(59, e3)
                        print(len(s), str(7))
                    except OverflowError:
                        raise
                    except E1:
                        t = str((0 + a))
                        print("b", 2)
                    print("b", a)
            finally:
                print("b", 2)
        except (TypeError, E0) as e4:
            print("b", 2)
        except E3 as e5:
            print(82, e5)
            print("b", a)
        print("b", 7)
    except KeyError:
        print("b", 2)
    finally:
        print("b", a)
    print("b", 0)
    return x + a + len(t)


def f6(a: int, s: str, xs: list[int]) -> int:
    x = 1
    t = s
    ys = xs
    d = {"1": 2, "a": 5}
    xs[(a + a)] = x
    print("p", 5)
    t = t
    if x > a:
        raise TypeError()
    try:
        xs[a] = len(t)
        print("p", int(t[:2]))
    except TypeError:
        for k7 in [0 // q for q in xs][:4]:
            print("p", (x * x % 1001))
            for k8 in ys[:4]:
                x = f1(sum(ys), "", ys)
                assert (a + x) != ys[x]
        if a > a:
            raise KeyError("7")
    except KeyError:
        raise RuntimeError
    except (TypeError, Exception) as e9:
        print(68, e9)
        print(e9, repr(e9), type(e9).__name__)
        if -1 > x:
            raise E1 from e9
    else:
        print(f1((x + 0), "a", ys), (s + s)[:9])
        print(ys[(7 - x)], t)
        print("p", a)
    return x + a + len(t)


def f10(a: int, s: str, xs: list[int]) -> int:
    x = 1
    t = s
    ys = xs
    d = {"1": 2, "a": 5}
    if (0 * -1 % 1001) == f1(1, (t + t)[:9], [(0 % 1), 3]):
        try:
            if (5 % 7) == 2:
                try:
                    try:
                        xs[(x * a % 1001)] = sum(ys)
                        raise IndexError from None
                    except (IndexError, KeyError) as e11:
                        print(69, e11)
                        raise
                    try:
                        if -1 > x:
                            raise ValueError("xyz")
                        ys = [a // q for q in xs]
                        ys = xs
                    except ZeroDivisionError:
                        d["12"] = x
                        x = a
                except E0 as e12:
                    print(14, e12)
                    x = (len(t) * (5 - 2) % 1001)
                    try:
                        x += d[str((-1 % 7))]
                    except (KeyError, Exception) as e13:
                        print(3, e13)
                        print("b", 5)
                    finally:
                        print("b", 3)
                finally:
                    print("b", x)
            print("b", x)
        except E1 as e14:
            print(45, e14)
            print("b", 2)
        else:
            print("b", x)
        print("b", x)
    print("b", a)
    return x + a + len(t)


try:
    print(f10(5, '12', [5, 1]))
except (ValueError, E0) as e0x:
    print('top', repr(e0x), e0x)
try:
    print(f1(2, '', [-3, -3]))
except LookupError as e1x:
    print('top', repr(e1x), e1x)
try:
    print(f1(1, '12', [5, -1, -3]))
except (ValueError, E0) as e2x:
    print('top', repr(e2x), e2x)
