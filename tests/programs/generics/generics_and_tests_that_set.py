"""A test that sets a variable, in a generic function whose code isn't for every type."""


def picked(x: int | str) -> int | str:
    return x


def nested[T](x: T) -> int:
    match x:
        case bool() as y:
            z = picked(1)
            match z:
                case int():
                    return 2
                case str() as w:
                    print(w)
    return 1


def simple[T](x: T) -> int:
    match x:
        case bool() as y:
            print("bool", y)
        case int() as y:
            print("int", y)
    return 1


def walrus[T](x: T) -> int:
    if isinstance(x, bool) and (y := x):
        print("yes", y)
        return 0
    return 1


def rest[T](x: T) -> int:
    if not isinstance(x, str):
        return 0
    if (n := len(x)) > 2 and (last := x[-1]):
        print(n, last)
    return n


print(nested(3), nested("a"), nested(True))
print(simple(3), simple("a"), simple(True))
print(walrus(3), walrus("a"), walrus(True), walrus(False))
print(rest(3), rest("abc"), rest("a"), rest([1]))


class Left:
    pass


class Right:
    pass


def after_a_pattern[T](x: T) -> int:
    kind: Left | int | Right = abs(-7)
    match kind:
        case Left() as found:
            print(found is None)
        case _:
            left = -3
    if isinstance(kind, Right) and (other := kind):
        print(other is None)
    else:
        right = 4
    return left * right


def a_lambda_in_a_test[T](x: T, xs: list[int]) -> int:
    if any((last := y) for y in map(lambda a, b=xs: a > len(b), xs)) and (False and 0.0):
        pass
    return len(xs)


print(after_a_pattern("a"), after_a_pattern(1))
print(a_lambda_in_a_test("a", [1, 2]), a_lambda_in_a_test(1, []))


def inside_what_is_gone[T](x: T) -> int:
    kind: Left | int = abs(-7)
    if isinstance(kind, Left):

        def never(a: int) -> str:
            return str((a is None) + (False and True)) + ("a" if False else "b")

        print(never(1))
    return 5


print(inside_what_is_gone("a"), inside_what_is_gone(2.5))
