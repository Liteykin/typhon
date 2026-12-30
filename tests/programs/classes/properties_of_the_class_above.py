"""`super().size` asks for the property of the class above."""


class Base:
    @property
    def size(self) -> int:
        return 1

    @property
    def shown(self) -> None:
        print("shown")


class Child(Base):
    @property
    def size(self) -> int:
        return super().size + 1

    def show(self) -> None:
        print(super().size, super().shown)


Child().show()
print(Child().size)
