"""`with` for objects without `__enter__` or `__exit__`, or with wrong types there."""


class No:
    def __enter__(self) -> int:
        return 1


class Bad:
    def __enter__(self) -> int:
        return 1

    def __exit__(self, kind: type[BaseException] | None, error: Exception | None, trace: object) -> None:
        pass


with No() as n:
    print(n)
with [1] as m:
    print(m)
