"""An attribute that a class shares with its objects, for a class that only the running program knows."""


class Shelf:
    names: list[str] = ["a"]


class Cold(Shelf):
    names = ["b"]


class Warm(Shelf):
    pass


def fill(kind: type[Shelf]) -> None:
    kind.names.append("x")
    print(kind.names)


def show(shelf: Cold | Warm) -> None:
    print(shelf.names)


for kind in (Shelf, Cold, Warm):
    fill(kind)
print(Shelf.names, Cold.names, Warm.names)
show(Cold())
show(Warm())
