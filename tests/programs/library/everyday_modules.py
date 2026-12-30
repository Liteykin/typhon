"""A small report that uses `re`, `json`, `functools`, `operator`, `statistics` and `textwrap`."""

import copy
import json
import operator
import re
import statistics
import textwrap
from dataclasses import dataclass
from functools import reduce

LOG = """2026-12-28 10:00:01 ERROR db: connection lost (code=17)
2026-12-28 10:00:05 INFO web: GET /index.html 200
2026-12-29 11:10:00 WARNING web: slow request /api/v1/users?id=5 took 1200ms
bad line
2026-12-30 00:00:00 ERROR web: "quoted \\"text\\"" failed"""

LINE = re.compile(r"^(?P<date>\d{4}-\d\d-\d\d) (?P<time>[\d:]+) (?P<level>[A-Z]+) (?P<who>\w+): (?P<text>.*)$", re.M)


@dataclass
class Entry:
    level: str
    who: str
    text: str


entries: list[Entry] = []
for m in LINE.finditer(LOG):
    entries.append(Entry(m["level"], m["who"], m.group("text")))
print(entries)
print(re.findall(r"(\w+)=(\d+)", LOG), re.findall(r"\d+ms", LOG))
print(re.sub(r"(\d+)ms", lambda m: str(int(m[1]) / 1000) + "s", LOG).splitlines()[2])
print(re.sub(r"(?P<a>\w+)@(\w+)\.com", r"\2 at \g<a>", "bob@example.com, eve@test.com", count=1))
print(re.split(r"[,;]\s*", "a, b;c,d"), re.split(r"(-)", "1-2-3"))
if match := re.match(r"(a+)(b)?", "aaac"):
    print(match.groups(), match.span(), match.group(2), match.end(1))
print(re.fullmatch(r"[^@]+@[^@]+", "me@home"), re.search(r"(?i)HELLO", "say hello"))
print(re.escape("a.b*c"), re.compile(r"\bfoo\b").sub("bar", "foo food foo"))


data = {"name": "Ada", "tags": ["x", "y"], "size": 3}
print(json.dumps(data))
print(json.dumps({"a": 1.0, "b": 2.5e300}, indent=2, sort_keys=True))
text = '{"items": [1, 2, 3], "more": [4]}'
loaded: dict[str, list[int]] = json.loads(text)
print(loaded["items"], sum(loaded["more"]))
try:
    broken: list[int] = json.loads("[1, 2,, 3]")
except json.JSONDecodeError as e:
    print(e)
print(json.dumps("é\u2028\n\"'"), json.dumps([True, False]), json.dumps("é", ensure_ascii=False))
people = [("Eve", 30), ("Bob", 25), ("Ann", 30)]
print(sorted(people, key=operator.itemgetter(1, 0)), reduce(operator.mul, [1, 2, 3, 4]))
print(sorted(entries, key=operator.attrgetter("who"))[0].who)
nested = [[1, 2], [3]]
deep, flat = copy.deepcopy(nested), copy.copy(nested)
nested[0].append(9)
print(deep, flat)
print(
    statistics.mean([1, 2, 3, 4]),
    statistics.median([3, 1, 2]),
    statistics.stdev([1.0, 2.0, 4.0]),
    statistics.mode("aab"),
)
print(textwrap.fill("The quick brown fox jumps over the lazy dog", 16))
print(textwrap.dedent("""
    a
      b
    c
""").strip())
print(textwrap.indent("x\ny\n", "> "), end="")
