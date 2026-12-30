"""Objects that several others have at the end of the program."""


class T:
    def __init__(self, name: str) -> None:
        self.name = name
        self.parts: list["T"] = []
        self.one: "T | None" = None

    def __del__(self) -> None:
        print("del", self.name)


second = T("second")
first = T("first")
inner1 = T("inner 1")
inner2 = T("inner 2")
inner3 = T("inner 3")
first.parts = [inner1, inner2]
first.one = inner3
second.one = inner2
inner1.one = second
del inner1, inner2, inner3
other = T("other")
