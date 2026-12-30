"""An `__exit__` with one name for all three, which does more than pass them on."""


class Whole:
    def __enter__(self) -> None:
        pass

    def __exit__(self, *args: object) -> None:
        print(args)
