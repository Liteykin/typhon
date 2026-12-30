"""`@` and `divmod` of values that don't have them."""


class Table:
    def __matmul__(self, other: "Table") -> int:
        return 5


print(Table() @ Table())
print(5 @ 6, "a" @ "b", Table() @ 5)
print(divmod("a", 5), divmod(5, "a"), divmod(5.5, 2))
