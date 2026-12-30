"""Places and counts that are too large, and who catches what comes of it."""

from math import sqrt


def f0(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs.insert(n, 5))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f1(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs.insert(n, 5))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f2(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs.pop(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f3(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs.pop(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f4(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[n])
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f5(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[n])
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f6(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        xs[n] = 1
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f7(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        xs[n] = 1
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f8(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        xs[n] += 1
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f9(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        xs[n] += 1
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f10(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs * n)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f11(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs * n)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f12(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print([0] * n)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f13(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print([0] * n)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f14(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.ljust(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f15(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.ljust(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f16(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.rjust(n, "-"))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f17(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.rjust(n, "-"))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f18(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.center(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f19(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.center(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f20(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.zfill(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f21(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.zfill(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f22(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.expandtabs(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f23(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.expandtabs(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f24(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.split(",", n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f25(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.split(",", n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f26(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.rsplit(",", n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f27(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.rsplit(",", n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f28(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.replace("a", "b", n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f29(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.replace("a", "b", n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f30(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t[n])
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f31(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t[n])
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f32(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[n:])
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f33(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[n:])
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f34(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[:n])
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f35(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[:n])
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f36(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t[n:])
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f37(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t[n:])
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f38(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.find("a", n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f39(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.find("a", n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f40(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        del xs[n]
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f41(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        del xs[n]
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f42(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(chr(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f43(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(chr(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f44(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(int("12", n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f45(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(int("12", n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f46(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(n * 1.5)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f47(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(n * 1.5)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f48(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(n / 3)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f49(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(n / 3)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f50(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(float(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f51(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(float(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f52(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(3 / n)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f53(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(3 / n)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f54(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(1.5 ** n)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f55(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(1.5 ** n)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f56(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(1 >> n)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f57(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(1 >> n)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f58(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(sqrt(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f59(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(sqrt(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f60(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(round(2.5, n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f61(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(round(2.5, n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f62(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[::n])
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f63(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs[::n])
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f64(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(d[n])
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f65(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(d[n])
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f66(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(n in xs)
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f67(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(n in xs)
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f68(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(d.get(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f69(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(d.get(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f70(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(hash(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f71(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(hash(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f72(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(str(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f73(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(str(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f74(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(max(n, 3))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f75(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(max(n, 3))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f76(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs.count(n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f77(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(xs.count(n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f78(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.startswith("a", n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f79(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.startswith("a", n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f80(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.count("a", n))
    except (OverflowError, IndexError) as e:
        print("caught", type(e).__name__, e)
    print(xs)


def f81(xs: list[int], t: str, d: dict[int, int], n: int) -> None:
    try:
        print(len(xs))
        print(t.count("a", n))
    except Exception as e:
        print("caught", type(e).__name__, e)
    print(xs)


for n in [2, 0]:
    try:
        f0([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs.insert(n, 5)', type(e).__name__, e)
    try:
        f1([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs.insert(n, 5)', type(e).__name__, e)
    try:
        f2([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs.pop(n)', type(e).__name__, e)
    try:
        f3([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs.pop(n)', type(e).__name__, e)
    try:
        f4([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n]', type(e).__name__, e)
    try:
        f5([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n]', type(e).__name__, e)
    try:
        f6([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n] = 1', type(e).__name__, e)
    try:
        f7([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n] = 1', type(e).__name__, e)
    try:
        f8([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n] += 1', type(e).__name__, e)
    try:
        f9([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n] += 1', type(e).__name__, e)
    try:
        f10([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs * n', type(e).__name__, e)
    try:
        f11([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs * n', type(e).__name__, e)
    try:
        f12([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('[0] * n', type(e).__name__, e)
    try:
        f13([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('[0] * n', type(e).__name__, e)
    try:
        f14([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.ljust(n)', type(e).__name__, e)
    try:
        f15([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.ljust(n)', type(e).__name__, e)
    try:
        f16([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.rjust(n, "-")', type(e).__name__, e)
    try:
        f17([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.rjust(n, "-")', type(e).__name__, e)
    try:
        f18([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.center(n)', type(e).__name__, e)
    try:
        f19([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.center(n)', type(e).__name__, e)
    try:
        f20([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.zfill(n)', type(e).__name__, e)
    try:
        f21([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.zfill(n)', type(e).__name__, e)
    try:
        f22([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.expandtabs(n)', type(e).__name__, e)
    try:
        f23([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.expandtabs(n)', type(e).__name__, e)
    try:
        f24([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.split(",", n)', type(e).__name__, e)
    try:
        f25([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.split(",", n)', type(e).__name__, e)
    try:
        f26([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.rsplit(",", n)', type(e).__name__, e)
    try:
        f27([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.rsplit(",", n)', type(e).__name__, e)
    try:
        f28([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.replace("a", "b", n)', type(e).__name__, e)
    try:
        f29([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.replace("a", "b", n)', type(e).__name__, e)
    try:
        f30([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t[n]', type(e).__name__, e)
    try:
        f31([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t[n]', type(e).__name__, e)
    try:
        f32([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n:]', type(e).__name__, e)
    try:
        f33([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[n:]', type(e).__name__, e)
    try:
        f34([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[:n]', type(e).__name__, e)
    try:
        f35([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[:n]', type(e).__name__, e)
    try:
        f36([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t[n:]', type(e).__name__, e)
    try:
        f37([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t[n:]', type(e).__name__, e)
    try:
        f38([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.find("a", n)', type(e).__name__, e)
    try:
        f39([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.find("a", n)', type(e).__name__, e)
    try:
        f40([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('del xs[n]', type(e).__name__, e)
    try:
        f41([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('del xs[n]', type(e).__name__, e)
    try:
        f42([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('chr(n)', type(e).__name__, e)
    try:
        f43([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('chr(n)', type(e).__name__, e)
    try:
        f44([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('int("12", n)', type(e).__name__, e)
    try:
        f45([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('int("12", n)', type(e).__name__, e)
    try:
        f46([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('n * 1.5', type(e).__name__, e)
    try:
        f47([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('n * 1.5', type(e).__name__, e)
    try:
        f48([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('n / 3', type(e).__name__, e)
    try:
        f49([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('n / 3', type(e).__name__, e)
    try:
        f50([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('float(n)', type(e).__name__, e)
    try:
        f51([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('float(n)', type(e).__name__, e)
    try:
        f52([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('3 / n', type(e).__name__, e)
    try:
        f53([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('3 / n', type(e).__name__, e)
    try:
        f54([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('1.5 ** n', type(e).__name__, e)
    try:
        f55([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('1.5 ** n', type(e).__name__, e)
    try:
        f56([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('1 >> n', type(e).__name__, e)
    try:
        f57([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('1 >> n', type(e).__name__, e)
    try:
        f58([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('sqrt(n)', type(e).__name__, e)
    try:
        f59([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('sqrt(n)', type(e).__name__, e)
    try:
        f60([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('round(2.5, n)', type(e).__name__, e)
    try:
        f61([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('round(2.5, n)', type(e).__name__, e)
    try:
        f62([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[::n]', type(e).__name__, e)
    try:
        f63([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs[::n]', type(e).__name__, e)
    try:
        f64([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('d[n]', type(e).__name__, e)
    try:
        f65([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('d[n]', type(e).__name__, e)
    try:
        f66([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('n in xs', type(e).__name__, e)
    try:
        f67([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('n in xs', type(e).__name__, e)
    try:
        f68([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('d.get(n)', type(e).__name__, e)
    try:
        f69([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('d.get(n)', type(e).__name__, e)
    try:
        f70([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('hash(n)', type(e).__name__, e)
    try:
        f71([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('hash(n)', type(e).__name__, e)
    try:
        f72([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('str(n)', type(e).__name__, e)
    try:
        f73([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('str(n)', type(e).__name__, e)
    try:
        f74([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('max(n, 3)', type(e).__name__, e)
    try:
        f75([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('max(n, 3)', type(e).__name__, e)
    try:
        f76([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs.count(n)', type(e).__name__, e)
    try:
        f77([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('xs.count(n)', type(e).__name__, e)
    try:
        f78([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.startswith("a", n)', type(e).__name__, e)
    try:
        f79([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.startswith("a", n)', type(e).__name__, e)
    try:
        f80([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.count("a", n)', type(e).__name__, e)
    try:
        f81([1, 2, 3], "a,b,c", {1: 2}, n)
    except Exception as e:
        print('t.count("a", n)', type(e).__name__, e)
try:
    f0([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs.insert(n, 5)', type(e).__name__, e)
try:
    f1([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs.insert(n, 5)', type(e).__name__, e)
try:
    f2([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs.pop(n)', type(e).__name__, e)
try:
    f3([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs.pop(n)', type(e).__name__, e)
try:
    f4([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n]', type(e).__name__, e)
try:
    f5([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n]', type(e).__name__, e)
try:
    f6([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n] = 1', type(e).__name__, e)
try:
    f7([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n] = 1', type(e).__name__, e)
try:
    f8([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n] += 1', type(e).__name__, e)
try:
    f9([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n] += 1', type(e).__name__, e)
try:
    f10([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs * n', type(e).__name__, e)
try:
    f11([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs * n', type(e).__name__, e)
try:
    f12([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('[0] * n', type(e).__name__, e)
try:
    f13([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('[0] * n', type(e).__name__, e)
try:
    f14([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.ljust(n)', type(e).__name__, e)
try:
    f15([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.ljust(n)', type(e).__name__, e)
try:
    f16([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.rjust(n, "-")', type(e).__name__, e)
try:
    f17([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.rjust(n, "-")', type(e).__name__, e)
try:
    f18([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.center(n)', type(e).__name__, e)
try:
    f19([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.center(n)', type(e).__name__, e)
try:
    f20([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.zfill(n)', type(e).__name__, e)
try:
    f21([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.zfill(n)', type(e).__name__, e)
try:
    f22([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.expandtabs(n)', type(e).__name__, e)
try:
    f23([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.expandtabs(n)', type(e).__name__, e)
try:
    f24([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.split(",", n)', type(e).__name__, e)
try:
    f25([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.split(",", n)', type(e).__name__, e)
try:
    f26([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.rsplit(",", n)', type(e).__name__, e)
try:
    f27([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.rsplit(",", n)', type(e).__name__, e)
try:
    f28([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.replace("a", "b", n)', type(e).__name__, e)
try:
    f29([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.replace("a", "b", n)', type(e).__name__, e)
try:
    f30([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t[n]', type(e).__name__, e)
try:
    f31([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t[n]', type(e).__name__, e)
try:
    f32([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n:]', type(e).__name__, e)
try:
    f33([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[n:]', type(e).__name__, e)
try:
    f34([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[:n]', type(e).__name__, e)
try:
    f35([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[:n]', type(e).__name__, e)
try:
    f36([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t[n:]', type(e).__name__, e)
try:
    f37([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t[n:]', type(e).__name__, e)
try:
    f38([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.find("a", n)', type(e).__name__, e)
try:
    f39([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.find("a", n)', type(e).__name__, e)
try:
    f40([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('del xs[n]', type(e).__name__, e)
try:
    f41([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('del xs[n]', type(e).__name__, e)
try:
    f42([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('chr(n)', type(e).__name__, e)
try:
    f43([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('chr(n)', type(e).__name__, e)
try:
    f44([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('int("12", n)', type(e).__name__, e)
try:
    f45([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('int("12", n)', type(e).__name__, e)
try:
    f46([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('n * 1.5', type(e).__name__, e)
try:
    f47([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('n * 1.5', type(e).__name__, e)
try:
    f48([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('n / 3', type(e).__name__, e)
try:
    f49([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('n / 3', type(e).__name__, e)
try:
    f50([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('float(n)', type(e).__name__, e)
try:
    f51([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('float(n)', type(e).__name__, e)
try:
    f52([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('3 / n', type(e).__name__, e)
try:
    f53([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('3 / n', type(e).__name__, e)
try:
    f54([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('1.5 ** n', type(e).__name__, e)
try:
    f55([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('1.5 ** n', type(e).__name__, e)
try:
    f56([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('1 >> n', type(e).__name__, e)
try:
    f57([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('1 >> n', type(e).__name__, e)
try:
    f58([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('sqrt(n)', type(e).__name__, e)
try:
    f59([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('sqrt(n)', type(e).__name__, e)
try:
    f60([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('round(2.5, n)', type(e).__name__, e)
try:
    f61([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('round(2.5, n)', type(e).__name__, e)
try:
    f62([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[::n]', type(e).__name__, e)
try:
    f63([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs[::n]', type(e).__name__, e)
try:
    f64([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('d[n]', type(e).__name__, e)
try:
    f65([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('d[n]', type(e).__name__, e)
try:
    f66([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('n in xs', type(e).__name__, e)
try:
    f67([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('n in xs', type(e).__name__, e)
try:
    f68([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('d.get(n)', type(e).__name__, e)
try:
    f69([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('d.get(n)', type(e).__name__, e)
try:
    f70([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('hash(n)', type(e).__name__, e)
try:
    f71([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('hash(n)', type(e).__name__, e)
try:
    f72([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('str(n)', type(e).__name__, e)
try:
    f73([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('str(n)', type(e).__name__, e)
try:
    f74([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('max(n, 3)', type(e).__name__, e)
try:
    f75([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('max(n, 3)', type(e).__name__, e)
try:
    f76([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs.count(n)', type(e).__name__, e)
try:
    f77([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('xs.count(n)', type(e).__name__, e)
try:
    f78([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.startswith("a", n)', type(e).__name__, e)
try:
    f79([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.startswith("a", n)', type(e).__name__, e)
try:
    f80([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.count("a", n)', type(e).__name__, e)
try:
    f81([1, 2, 3], "a,b,c", {1: 2}, 10**30)
except Exception as e:
    print('t.count("a", n)', type(e).__name__, e)
try:
    f0([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs.insert(n, 5)', type(e).__name__, e)
try:
    f1([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs.insert(n, 5)', type(e).__name__, e)
try:
    f2([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs.pop(n)', type(e).__name__, e)
try:
    f3([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs.pop(n)', type(e).__name__, e)
try:
    f4([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n]', type(e).__name__, e)
try:
    f5([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n]', type(e).__name__, e)
try:
    f6([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n] = 1', type(e).__name__, e)
try:
    f7([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n] = 1', type(e).__name__, e)
try:
    f8([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n] += 1', type(e).__name__, e)
try:
    f9([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n] += 1', type(e).__name__, e)
try:
    f10([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs * n', type(e).__name__, e)
try:
    f11([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs * n', type(e).__name__, e)
try:
    f12([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('[0] * n', type(e).__name__, e)
try:
    f13([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('[0] * n', type(e).__name__, e)
try:
    f14([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.ljust(n)', type(e).__name__, e)
try:
    f15([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.ljust(n)', type(e).__name__, e)
try:
    f16([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.rjust(n, "-")', type(e).__name__, e)
try:
    f17([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.rjust(n, "-")', type(e).__name__, e)
try:
    f18([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.center(n)', type(e).__name__, e)
try:
    f19([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.center(n)', type(e).__name__, e)
try:
    f20([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.zfill(n)', type(e).__name__, e)
try:
    f21([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.zfill(n)', type(e).__name__, e)
try:
    f22([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.expandtabs(n)', type(e).__name__, e)
try:
    f23([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.expandtabs(n)', type(e).__name__, e)
try:
    f24([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.split(",", n)', type(e).__name__, e)
try:
    f25([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.split(",", n)', type(e).__name__, e)
try:
    f26([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.rsplit(",", n)', type(e).__name__, e)
try:
    f27([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.rsplit(",", n)', type(e).__name__, e)
try:
    f28([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.replace("a", "b", n)', type(e).__name__, e)
try:
    f29([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.replace("a", "b", n)', type(e).__name__, e)
try:
    f30([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t[n]', type(e).__name__, e)
try:
    f31([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t[n]', type(e).__name__, e)
try:
    f32([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n:]', type(e).__name__, e)
try:
    f33([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[n:]', type(e).__name__, e)
try:
    f34([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[:n]', type(e).__name__, e)
try:
    f35([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[:n]', type(e).__name__, e)
try:
    f36([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t[n:]', type(e).__name__, e)
try:
    f37([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t[n:]', type(e).__name__, e)
try:
    f38([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.find("a", n)', type(e).__name__, e)
try:
    f39([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.find("a", n)', type(e).__name__, e)
try:
    f40([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('del xs[n]', type(e).__name__, e)
try:
    f41([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('del xs[n]', type(e).__name__, e)
try:
    f42([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('chr(n)', type(e).__name__, e)
try:
    f43([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('chr(n)', type(e).__name__, e)
try:
    f44([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('int("12", n)', type(e).__name__, e)
try:
    f45([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('int("12", n)', type(e).__name__, e)
try:
    f46([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('n * 1.5', type(e).__name__, e)
try:
    f47([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('n * 1.5', type(e).__name__, e)
try:
    f48([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('n / 3', type(e).__name__, e)
try:
    f49([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('n / 3', type(e).__name__, e)
try:
    f50([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('float(n)', type(e).__name__, e)
try:
    f51([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('float(n)', type(e).__name__, e)
try:
    f52([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('3 / n', type(e).__name__, e)
try:
    f53([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('3 / n', type(e).__name__, e)
try:
    f54([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('1.5 ** n', type(e).__name__, e)
try:
    f55([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('1.5 ** n', type(e).__name__, e)
try:
    f56([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('1 >> n', type(e).__name__, e)
try:
    f57([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('1 >> n', type(e).__name__, e)
try:
    f58([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('sqrt(n)', type(e).__name__, e)
try:
    f59([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('sqrt(n)', type(e).__name__, e)
try:
    f60([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('round(2.5, n)', type(e).__name__, e)
try:
    f61([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('round(2.5, n)', type(e).__name__, e)
try:
    f62([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[::n]', type(e).__name__, e)
try:
    f63([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs[::n]', type(e).__name__, e)
try:
    f64([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('d[n]', type(e).__name__, e)
try:
    f65([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('d[n]', type(e).__name__, e)
try:
    f66([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('n in xs', type(e).__name__, e)
try:
    f67([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('n in xs', type(e).__name__, e)
try:
    f68([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('d.get(n)', type(e).__name__, e)
try:
    f69([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('d.get(n)', type(e).__name__, e)
try:
    f70([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('hash(n)', type(e).__name__, e)
try:
    f71([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('hash(n)', type(e).__name__, e)
try:
    f72([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('str(n)', type(e).__name__, e)
try:
    f73([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('str(n)', type(e).__name__, e)
try:
    f74([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('max(n, 3)', type(e).__name__, e)
try:
    f75([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('max(n, 3)', type(e).__name__, e)
try:
    f76([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs.count(n)', type(e).__name__, e)
try:
    f77([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('xs.count(n)', type(e).__name__, e)
try:
    f78([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.startswith("a", n)', type(e).__name__, e)
try:
    f79([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.startswith("a", n)', type(e).__name__, e)
try:
    f80([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.count("a", n)', type(e).__name__, e)
try:
    f81([1, 2, 3], "a,b,c", {1: 2}, -(10**30))
except Exception as e:
    print('t.count("a", n)', type(e).__name__, e)
