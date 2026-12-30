"""Special methods that raise, wherever Python calls them."""

from collections.abc import Callable


class Bad:
    def __eq__(self, other: object) -> bool:
        raise KeyError("eq")

    def __hash__(self) -> int:
        raise KeyError("hash")

    def __iter__(self) -> "Bad":
        return self

    def __next__(self) -> int:
        raise KeyError("next")

    def __len__(self) -> int:
        raise KeyError("len")

    def __bool__(self) -> bool:
        raise KeyError("bool")

    def __contains__(self, x: object) -> bool:
        raise KeyError("in")

    def __getitem__(self, x: int) -> int:
        raise KeyError("item")

    def __str__(self) -> str:
        raise KeyError("str")

    def __del__(self) -> None: ...


b = Bad()


def tell(f: Callable[[], object]) -> None:
    try:
        print(f())
    except KeyError as e:
        print(e)


tell(lambda: b == 5)
tell(lambda: hash(b))
tell(lambda: len(b))
tell(lambda: bool(b))
tell(lambda: 5 in b)
tell(lambda: b[1])
tell(lambda: str(b))
tell(lambda: f"{b}")
tell(lambda: list(zip(b, [1])))
tell(lambda: list(zip([1], b)))
tell(lambda: {b: 1})
tell(lambda: [Bad()] == [b])
tell(lambda: [x for x in b])
xs = [1, 2, 3]
try:
    xs[1:2] = [x for x in b]
except KeyError as e:
    print(e, xs)
