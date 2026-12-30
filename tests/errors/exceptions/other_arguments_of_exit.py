"""`__exit__` called by hand takes the parts of one exception."""


class Door:
    def __enter__(self) -> int:
        return 1

    def __exit__(self, kind, error, trace) -> None:
        pass


def close() -> None:
    door, wrong, other = Door(), ValueError("a"), KeyError("b")
    door.__exit__(type(wrong), wrong, wrong.__cause__)
    door.__exit__(type(other), wrong, wrong.__traceback__)


close()
