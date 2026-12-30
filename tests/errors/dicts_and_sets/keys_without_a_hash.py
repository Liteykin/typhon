"""Values that can't be keys because they, or something inside them, have no hash."""


class Changing:
    __hash__ = None


class Equal:
    def __eq__(self, other: object) -> bool:
        return True

    def __hash__(self) -> int:
        return 1


class Different(Equal):
    def __eq__(self, other: object) -> bool:
        return False


numbers: dict[int | list[int], int] = {}
nested = {(1, [2]): 1}
print({Changing(): 1}, {Equal()}, {Different()})
