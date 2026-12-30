"""Values of a dictionary that don't fit the parameters they are for."""


def show(name: str, count: int = 1, **more: str) -> None:
    print(name, count, more)


def give() -> dict[str, int]:
    return {"count": 5}


show("a", **give())
show(**{"name": 1})
show("a", **5)
show("a", **[1])
