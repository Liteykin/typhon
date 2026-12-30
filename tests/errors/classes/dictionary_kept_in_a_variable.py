"""The dictionary of an object has a type of its own once it is kept."""


class Point:
    def __init__(self) -> None:
        self.x = 1


def change(kept: dict[str, int]) -> None:
    kept["x"] = 9


point = Point()
kept = vars(point)
kept.update({"x": 5})
kept.clear()
kept["x"] = 5
change(point.__dict__)
