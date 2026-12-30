"""A `with` over a variable leaves the variable alone, also if its objects have a `__del__`."""


class End:
    def __init__(self, name: str) -> None:
        self.name = name

    def __del__(self) -> None:
        print("  end of", self.name)


class Archive:
    def __init__(self, name: str) -> None:
        self.name = name
        self.file: End | None = End(name + " file")
        self.parts = [End(name + " part")]

    def __enter__(self) -> "Archive":
        return self

    def __exit__(self, *rest: object) -> None:
        print("close", self.name)
        self.file = None

    def add(self, name: str) -> None:
        self.parts.append(End(name))


def in_a_function(name: str) -> None:
    packed = Archive(name)
    with packed:
        packed.add("more")
        print(len(packed.parts))
    print("after", packed.name)


packed = Archive("module")
with packed:
    packed.add("more")
    print(len(packed.parts))
print("after", packed.name)
in_a_function("function")
print("end")
