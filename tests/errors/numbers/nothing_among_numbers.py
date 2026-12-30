"""`None` and texts aren't numbers."""


def best(ages: dict[str, int], name: str | None) -> None:
    for other in ages.keys():
        print(max(other, name))
    print(max(1, name), min(None, 5))
    print(abs(name), round(name), sum(name))
    print(abs(None), round(None), sum([None]))
