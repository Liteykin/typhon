"""`object.__new__` in a class with only one object, and on its own."""


class Single:
    kept: "Single | None" = None

    def __new__(cls) -> "Single":
        if cls.kept is None:
            cls.kept = object.__new__(cls)
        return cls.kept


print(Single() is Single())
a = object()
b = object.__new__(object)
print(a is b, type(b).__name__)
