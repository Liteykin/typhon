from collections.abc import Callable


class Named:
    def __init__(self, name: str) -> None:
        self.name = name


Place = tuple[int, int]
type Grid = dict[Place, Named]
type Loader[T] = Callable[[str], list[T]]


def show(grid: Grid) -> str:
    return ", ".join(f"{place}: {named.name}" for place, named in grid.items())
