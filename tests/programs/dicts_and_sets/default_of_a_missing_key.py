"""`setdefault` without a value, and `update` in all of its forms."""

ages: dict[str, int | None] = {"a": 1}
print(ages.setdefault("b"), ages.setdefault("a"), ages)
ages.update([("c", 3)])
ages.update({"d": None})
ages |= {"e": 5}
print(ages, ages.get("f"), ages.pop("a"), ages.pop("z", None))
