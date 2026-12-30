"""`List`, `Dict`, `Text`, `Pattern` and the other old names in `typing`."""

from collections import defaultdict
from typing import Counter, DefaultDict, Deque, Dict, FrozenSet, List, Match, OrderedDict, Pattern, Text
import re

WORD: Pattern[str] = re.compile(r"\w+")


def first(text: Text) -> str:
    found: Match[str] | None = WORD.search(text)
    return found.group() if found else ""


def index(words: List[str]) -> DefaultDict[str, List[int]]:
    all: DefaultDict[str, List[int]] = defaultdict(list)
    for at, word in enumerate(words):
        all[word].append(at)
    return all


def last(items: Deque[int]) -> FrozenSet[int]:
    return frozenset(items)


queue: Deque[int] = Deque([1, 2, 3])
counts: Counter[str] = Counter("hello")
order: OrderedDict[str, int] = OrderedDict([("b", 1), ("a", 2)])
ages: Dict[str, int] = {"a": 1}
print(first("  hi there"), index("a b a".split()), last(queue), counts, order, ages, queue)
