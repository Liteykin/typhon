"""What the module still has goes away level by level."""


class T:
    def __init__(self, name: str, *parts: "T") -> None:
        self.name = name
        self.parts = list(parts)

    def __del__(self) -> None:
        print("del", self.name)


z = T("z")
late = T("late")
b = T("b", T("b1", T("b11")), T("b2"))
a = T("a", b, T("a1"))
z = T("z new")
xs = [T("x1", T("x11")), T("x2")]
d = {"k": T("d1"), "l": T("d2", a)}
_u = T("under")
