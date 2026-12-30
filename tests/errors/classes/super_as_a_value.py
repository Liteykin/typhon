"""`super()` can't be kept, and `issubclass` and `isinstance` only work in calls."""


class Base:
    def size(self) -> int:
        return 1


class Other(Base):
    def size(self) -> int:
        above = super()
        return above.size() + 1


test = issubclass
other = isinstance
