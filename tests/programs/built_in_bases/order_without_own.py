"""The order of objects below built-in types that have none of their own."""


class Row(list[int]):
    def is_up_to(self, other: "Row") -> bool:
        return super().__le__(other) and not super().__ge__(other)


class Few(set[int]):
    def is_part(self, other: "Few") -> bool:
        return super().__le__(other) and super().__lt__(other) and not super().__gt__(other)


class Padded(set[int]):
    def __len__(self) -> int:
        return super().__len__() + 10


class Name(str):
    pass


class Count(int):
    pass


class Meters(float):
    pass


class Table(dict[str, int]):
    pass


rows = [Row([2]), Row([1, 5]), Row([1])]
print(sorted(rows), max(rows), min(rows), rows[2].is_up_to(rows[1]), rows[0].is_up_to(rows[1]), rows[0] <= rows[1])
few = [Few([1]), Few([1, 2]), Few([2])]
print(few[0] < few[1], few[0] > few[1], few[1] <= few[2], few[1] >= few[2], max(few), min(few), few[0].is_part(few[1]))
print(len(Padded([1, 2])), len(Padded()))
names, counts, meters = [Name("b"), Name("ab")], [Count(3), Count(2)], [Meters(3), Meters(2.5)]
print(sorted(names), max(names), min(names), sorted(counts), max(counts), min(counts), sorted(meters), max(meters), min(meters))
print((names[0], 1) < (names[1], 0), (counts[0], 1) < (counts[1], 0), [meters[0]] < meters)
print(Name("x") < "y", "x" < Name("y"), 1 < counts[0] < 3.5)
anything: list[object] = [Table(a=1), Table({"a": 1}, b=2), Table([("a", 1)], b=2), Table([("a", 1)]), few[0], rows[0]]
print(anything, [thing == anything[0] for thing in anything])
