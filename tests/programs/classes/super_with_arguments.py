"""`super(Class, self)` starts above that class, which can be any class of the line."""


class Base:
    names = {"base"}

    def show(self) -> str:
        return "base"


class Middle(Base):
    def show(self) -> str:
        return "middle " + super(Middle, self).show()


class Last(Middle):
    def show(self) -> str:
        return "last " + super(Last, self).show()

    def above(self) -> str:
        return super(Middle, self).show()

    @classmethod
    def all(cls) -> set[str]:
        return super(Last, cls).names


print(Last().show(), Last().above(), Last.all())
