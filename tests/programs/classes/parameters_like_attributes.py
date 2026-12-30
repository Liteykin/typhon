"""Parameters with the same names as attributes of the class around them."""


class Plugin:
    registry: "dict[str, type[Plugin]]" = {}
    prefix: str = "?"

    @classmethod
    def begin(cls, *, name: str = "", prefix: str = "-") -> None:
        cls.registry[name or cls.__name__] = cls
        cls.prefix = prefix
        print("new", cls.__name__, cls.prefix)

    def show(self) -> str:
        return self.prefix + type(self).__name__


class A(Plugin):
    pass


A.begin()


class B(Plugin):
    pass


B.begin(name="bee", prefix="+")


class C(B):
    @classmethod
    def begin(cls, *, name: str = "", prefix: str = "-") -> None:
        super().begin(name=name, prefix=prefix)
        print("C", cls.__name__)


C.begin(name="c")
for name, kind in Plugin.registry.items():
    print(name, kind.__name__, kind().show(), kind.prefix)
print(Plugin.prefix, A.prefix, B.prefix, C.prefix)
