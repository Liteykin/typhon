"""Everything that a `defaultdict` can do."""

from collections import defaultdict


def zero() -> int:
    print("zero")
    return 0


groups: defaultdict[str, list[int]] = defaultdict(list)
for number in range(10):
    groups["even" if number % 2 == 0 else "odd"].append(number)
print(groups, len(groups), groups["even"], "none" in groups)
print(groups["none"], groups)
for key, values in groups.items():
    print(key, sum(values))
print(sorted(groups), list(groups.keys()), list(groups.values()), dict(groups))

counts: defaultdict[str, int] = defaultdict(int)
for letter in "hello world":
    counts[letter] += 1
print(counts, counts.get("q"), counts.get("q", 3), counts.get("l"), counts.get("l", 0))
print(sorted(counts.items(), key=lambda pair: (-pair[1], pair[0])))
del counts["l"]
print(counts.pop("o"), counts.pop("o", 8), counts.setdefault("n", 5), counts.popitem())

unique: defaultdict[int, set[str]] = defaultdict(set)
unique[3].add("abc")
unique[3].add("abc")
unique[1].add("a")
print(unique)
nested: defaultdict[str, defaultdict[str, int]] = defaultdict(lambda: defaultdict(int))
nested["a"]["b"] += 2
nested["a"]["c"] += 1
nested["d"]["b"] -= 1
for key, inner in nested.items():
    print(key, inner, inner["b"])
tables: defaultdict[str, dict[str, int]] = defaultdict(dict)
tables["x"]["y"] = 1
print(tables)
halves: defaultdict[str, float] = defaultdict(float)
halves["a"] += 0.5
texts: defaultdict[int, str] = defaultdict(str)
texts[2] += "ab"
flags: defaultdict[int, bool] = defaultdict(bool)
print(halves, texts, flags[3], flags)
own: defaultdict[int, int] = defaultdict(zero)
own[1] += 2
own[1] += 2
print(own[1], own[2], dict(own))
fives = defaultdict(lambda: 5, {"a": 1})
print(fives["a"], fives["b"], dict(fives))
pairs = defaultdict(int, [("a", 1), ("b", 2)])
named = defaultdict(int, a=1, b=2)
print(pairs, named, pairs == named, pairs != named)
nothing: defaultdict[str, int] = defaultdict(None, {"a": 1})
print(nothing, nothing["a"])
try:
    print(nothing["b"])
except KeyError as error:
    print("KeyError", error)
copied = pairs.copy()
copied["c"] += 1
print(pairs, copied, pairs | copied, len(copied))
pairs |= copied
pairs.update({"z": 26})
pairs.update([("y", 25)])
print(pairs, list(reversed(pairs)))
pairs.clear()
print(pairs, bool(pairs), pairs.default_factory is None)
print(defaultdict[str, int](int), defaultdict[str, list[int]](list, {"a": [1]}))
try:
    for name in copied:
        copied[name + name]
except RuntimeError as error:
    print("RuntimeError", error)
