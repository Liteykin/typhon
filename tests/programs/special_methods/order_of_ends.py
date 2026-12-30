"""In which order the variables of a function let go."""


class A:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("  gone", self.name)


def plain(p: A, q: A) -> None:
    a = A("a")
    b = A("b")
    c = A("c")
    print("plain", p.name, q.name, a.name, b.name, c.name)


def assigned_again(p: A) -> None:
    a = A("a")
    b = A("b")
    a = A("a2")
    print("again", p.name, a.name, b.name)


def with_result(p: A) -> A:
    a = A("a")
    b = A("b")
    c = A("c")
    print("result", p.name, a.name, c.name)
    return b


def tuples() -> None:
    a = (A("t0"), A("t1"))
    b = [A("l0"), A("l1")]
    c = {"x": A("d0"), "y": A("d1")}
    print("tuples", len(a), len(b), len(c))


def fails(p: A) -> None:
    a = A("a")
    b = A("b")
    print("fails", p.name, a.name, b.name)
    raise ValueError("no")


def outer(p: A) -> None:
    a = A("outer a")
    b = A("outer b")
    print("outer", a.name, b.name)
    fails(p)


def loops() -> None:
    for i in range(3):
        a = A(f"a{i}")
        b = A(f"b{i}")
        print("loop", a.name, b.name)


def main() -> None:
    plain(A("p"), A("q"))
    print("-")
    assigned_again(A("p"))
    print("-")
    r = with_result(A("p"))
    print("-", r.name)
    tuples()
    print("-")
    try:
        outer(A("p"))
    except ValueError as e:
        print("caught", e)
    print("-")
    loops()
    print("end")


main()
