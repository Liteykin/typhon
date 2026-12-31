"""`format` of a text that is an `Any`, such as one out of JSON, and `%` beside it."""

import json
from typing import Any

texts: dict[str, Any] = json.loads("""{
    "plain": "no place", "one": "hello {}", "two": "{} and {}", "numbered": "{1} before {0}, {1} again",
    "wide": "[{:>5}] [{:<5}] [{:^5}]", "number": "{:.2f} {:05d} {:,}", "named": "{name} is {age}",
    "mixed": "{} {name} {} {age:>4}", "percent": "%d of 5 {}", "only_percent": "100 % %s", "braces": "{{}} {}",
    "conversion": "{!r} {!s}", "part": "{0[1]} {row[name]}", "nested": "{:{}}"
}""")

print(texts["plain"].format(), texts["plain"].format("unused"))
print(texts["one"].format("Ada"))
print(texts["one"].format(["a", 1]), texts["one"].format({"a": None}), texts["one"].format((1, 2)))
print(texts["two"].format(1, 2.5))
print(texts["numbered"].format("a", "b"))
print(texts["wide"].format("a", "b", "c"))
print(texts["number"].format(3.14159, 42, 1234567))
print(texts["named"].format(name="Ada", age=36))
print(texts["mixed"].format(1, 2, name="Ada", age=36))
print(texts["percent"].format(4), texts["only_percent"].format(4))
print(texts["braces"].format("x"))
print(texts["conversion"].format("a", "b"))
print(texts["part"].format("xyz", row={"name": "Bob"}))
print(texts["nested"].format("a", ">3"))
print(texts["named"].format_map({"name": "Eve", "age": 5}))

for name, args in {"one": [], "two": [1], "named": [1], "mixed": [1, 2]}.items():
    try:
        match args:
            case []:
                print(texts[name].format())
            case [x]:
                print(texts[name].format(x))
            case [x, y]:
                print(texts[name].format(x, y))
    except IndexError as error:
        print("IndexError", error)
    except KeyError as error:
        print("KeyError", error)

# A value that is an `Any` too, and a text that a loop finds.
rows: list[dict[str, Any]] = json.loads("""[
    {"text": "{} costs {}", "what": "tea", "price": 2.5},
    {"text": "{}{}", "what": 1, "price": null}
]""")
for row in rows:
    print(row["text"].format(row["what"], row["price"]))

# `join` of such a text takes the texts of any list.
between: Any = json.loads('", "')
names: list[int | str] = ["a", "b"]
print(between.join(names), between.join(["c", "d"]), between.join(str(n) for n in range(3)))

# What `%` does stays the same.
print(texts["percent"] % 4, texts["only_percent"].replace("100 % ", "") % "x")
template: Any = "%s and %05.1f"
print(template % ("a", 2.25), "%s" % texts["one"])
try:
    print(texts["one"] % "Ada")
except TypeError as error:
    print("TypeError", error)
