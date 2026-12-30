"""Nested `try` blocks, written by `tests/fuzz/fuzz.py`."""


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
    if a > 5:
        return a
    print((sum(ys) // x), str((7 % (a - a))))
    xs[a] = ((5 * x % 1001) // (5 % 3))
    if (2 * a % 1001) == a:
        try:
            try:
                try:
                    print((x + int(t[:2])), t)
                    print("p", (2 % a))
                    xs.append(xs[a])
                except (ValueError, RuntimeError):
                    d["xyz"] = a
                    print("b", 5)
                except Exception:
                    print("b", a)
                print("b", -1)
            except RuntimeError as e2:
                print("b", 7)
            except (E0, TypeError) as e3:
                print("b", 0)
            print("b", x)
        except (ZeroDivisionError, E1):
            print("b", 1)
        finally:
            print("b", a)
        print("b", x)
    print("b", a)
    return x + a + len(t)


def f4(a: int, s: str, xs: list[int]) -> int:
    x = 1
    t = s
    ys = xs
    d = {"1": 2, "a": 5}
    try:
        print("p", 3)
    except ArithmeticError as e5:
        try:
            print(len(s), str(f1(x, s, [x // q for q in ys])))
            xs.append(((a - 2) % (x * a % 1001)))
            print((int(t[:2]) // len(s)), t)
        except ArithmeticError as e6:
            print(71, e6)
            ys = ys
        except Exception:
            return (f1(1, str(x), xs) - x)
        finally:
            try:
                print(0, t)
            except E3:
                print("p", ys[0])
                xs.append(ys[d[str(1)]])
            print(e5, repr(e5), type(e5).__name__)
        print(2, (s + s)[:9])
    for k7 in range(4):
        print(0, "xyz")
    for k8 in xs[:4]:
        try:
            assert (k8 - x) != d[str(a)], t
            a = (sum(xs) // (7 - k8))
            if 1 < (x * 0 % 1001):
                print("p", (k8 * 1 % 1001))
                try:
                    print(((a - x) % d[str(x)]), str(k8))
                except TypeError:
                    print("b", x)
        except (LookupError, E0) as e9:
            print(45, e9)
            print("b", 1)
        finally:
            print("b", -1)
        print("b", -1)
    print("b", 2)
    return x + a + len(t)


try:
    print(f4(3, '12', [1, 3]))
except Exception as e0x:
    print('top', repr(e0x), e0x)
try:
    print(f4(1, '12', [5, 0, 0]))
except (ValueError, E0) as e1x:
    print('top', repr(e1x), e1x)
print(f4(2, '', [3, 5, 3]))
try:
    print(f4(2, '12', [5, 3, -1]))
except Exception as e3x:
    print('top', repr(e3x), e3x)
