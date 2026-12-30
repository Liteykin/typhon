"""Texts that are and aren't in small dictionaries and sets, whatever happened to those before."""

import string
import sys
from collections import Counter, defaultdict

ONE = len(sys.argv)
LETTERS = string.printable + "éßÿ🐍日\0"
ESCAPES = {"<": "&lt;", ">": "&gt;", "&": "&amp;", '"': "&quot;", "é": "&eacute;", "": "nothing"}


def found(table: dict[str, int]) -> str:
    return ascii("".join([char for char in LETTERS if char in table]))


def main() -> None:
    print("".join([ESCAPES.get(char, char) for char in "<a href=\"é\">b & c</a>"]), ESCAPES.get("a" * (ONE - 1)))
    table = {char: i for i, char in enumerate("ab🐍\0")}
    print(found(table), "" in table, "ab" in table, "a\0" in table)
    del table["a"]
    print(found(table), table.pop("b"), found(table), table.pop("b", -1))
    table |= {"x": 1, "y": 2}
    copy = dict(table)
    table.clear()
    print(found(table), found(copy), len(copy))
    table.update(copy)
    table["é"] = 5
    print(found(table), found(copy), found(copy | table), copy == table)
    words = {word * ONE for word in ("alpha", "beta", "a longer one than eight", "a longer")}
    print("alpha" in words, "a longe" in words, "a longer" in words, "a longer one" in words, "a longer one than eight" in words)
    words -= {"beta", "gamma"}
    print(sorted(words), "beta" in words, words & {"alpha", "beta"}, sorted(words | {"beta"}), sorted(words ^ {"alpha"}))
    words = {"new"}
    words.symmetric_difference_update({"new", "newer"})
    print(words, "new" in words, "newer" in words)
    counts = Counter("mississippi")
    print([counts[char] for char in "misp x"], sorted(counts.items()))
    groups: defaultdict[str, list[str]] = defaultdict(list)
    for word in "one two three four five six".split():
        groups[word[0]].append(word)
    print(dict(groups), "z" in groups, groups["z"], "z" in groups)
    maybe: dict[str | None, int] = {"a": 1}
    print(None in maybe, maybe.get(None), maybe.setdefault(None, 7), None in maybe, "a" in maybe, "b" in maybe)
    many = {str(i): i for i in range(200)}
    print(sum(1 for i in range(400) if str(i) in many), all(many[str(i)] == i for i in range(200)))
    print(sum(1 for char in LETTERS if char not in {"a", "b", "é"}), {(char, 1): 2 for char in "ab"}.get(("a", ONE)))


main()
