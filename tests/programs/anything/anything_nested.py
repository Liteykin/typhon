"""Reading and changing lists and dictionaries inside of each other without knowing their types."""

from typing import Any

x: Any = {"a": [1, 2, {"b": None}], "c": 1.5}
x["a"][2]["b"] = "deep"
x["a"].append(3)
x["a"][0] += 10
x["c"] *= 2
del x["a"][1]
print(x)
for key, value in x.items():
    print(key, value)
print([k for k in x], [v for v in x.values()], len(x["a"]))
if x["c"] > 2 and x["a"]:
    print("yes")
y = x["a"][1]["b"].upper()
print(y, y[0], y[-1:], x.get("zz"), x.get("c", 0))
x["a"].sort(key=str)
print(x["a"])
a, b, c = x["a"]
print(a, b, c)
print(str(x), repr(y), bool(x), int(x["c"]), float("2") + x["c"])
print(-x["c"], not x, abs(-x["c"]), round(x["c"], 1), x["c"] ** 2, x["c"] // 2)
match x:
    case {"a": [first, *rest]}:
        print("m", first, rest)
    case _:
        print("other")
