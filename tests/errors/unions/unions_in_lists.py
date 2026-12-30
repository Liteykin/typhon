"""The item that is wrong is marked, not the first one."""


def show(count: int) -> None:
    rows: list[str | bool | float | None] = [None, "a", count]
    print(rows)
    names: dict[str, str | None] = {"a": None, "b": count}
    print(names)


show(1)
