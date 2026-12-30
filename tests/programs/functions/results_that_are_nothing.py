"""The result of a function that returns nothing, wherever a value can stand."""


def nothing() -> None: ...


def show(one: tuple[int, ...] | int, other: list[int] | tuple[int, str] | None) -> None:
    print(type(one).__name__, type(other).__name__)


print(str(nothing()), repr(nothing()), f"{nothing()}", f"{nothing()!r:>6}", format(nothing()))
print([nothing(), nothing()], (nothing(), 1), {nothing(): 1}, {nothing()})
print(nothing() is None, hash(nothing()) == hash(None))
print(format(5), format("a"), format(2.5), format([1]))
show((1, 2), [1])
show(3, (1, "a"))
show((), None)
