"""Special methods that return nothing give `None`, wherever their value goes."""


class Quiet:
    def __init__(self, length: int) -> None:
        self.length = length

    def __getitem__(self, index: int) -> None:
        if index >= self.length:
            raise IndexError(index)
        print("item", index)

    def __add__(self, other: int) -> None:
        print("add", other)

    def __radd__(self, other: int) -> None:
        print("added to", other)

    def __neg__(self) -> None:
        print("negative")

    def __call__(self) -> None:
        print("called")

    @property
    def size(self) -> None:
        print("size")


def show(value: int | None) -> str:
    return f"<{value}>"


def first(quiet: Quiet) -> int | None:
    return quiet[0]


quiet = Quiet(2)
print(quiet[1], quiet + 1, 2 + quiet, -quiet, quiet(), quiet.size)
print(show(quiet[0]), show(quiet + 1), show(-quiet), show(quiet()), show(quiet.size), first(quiet))
x: int | None = quiet[1]
y: int | None = quiet + 5
print(x, y, [quiet[0], None], quiet[0] is None)
print(list(quiet), [show(item) for item in quiet])
for item in quiet:
    print(item, show(item))
try:
    print(quiet[2])
except IndexError as error:
    print("no item", error)


class Louder(Quiet):
    @property
    def size(self) -> None:
        print("size of the one above:", super().size)


class Other:
    @property
    def size(self) -> None:
        print("another size")


def sized(thing: Quiet | Other) -> int | None:
    return thing.size


def any_size(thing: Quiet | Other) -> None:
    print("any", thing.size)


print(show(Louder(1).size), sized(Louder(1)), sized(Other()))
any_size(quiet)
any_size(Other())
