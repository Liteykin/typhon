"""Everything that a `Counter` can do."""

from collections import Counter


class Word:
    def __init__(self, text: str) -> None:
        self.text = text

    def __repr__(self) -> str:
        return f"Word({self.text!r})"

    def __eq__(self, other: object) -> bool:
        return isinstance(other, Word) and self.text == other.text

    def __hash__(self) -> int:
        return hash(self.text)


letters = Counter("abracadabra")
print(letters, len(letters), letters.total())
print(letters.most_common(), letters.most_common(2), letters.most_common(0), letters.most_common(-3))
print(letters["a"], letters["z"], "z" in letters, "a" in letters, len(letters))
letters["z"] += 3
letters["a"] -= 1
print(letters)
del letters["z"]
del letters["nothing"]
for letter in letters:
    print(letter, end=" ")
print()
for letter, count in letters.items():
    print(letter, count, end="; ")
print()
print(list(letters.keys()), list(letters.values()), sorted(letters.items()))
print(sorted(letters.items(), key=lambda pair: (-pair[1], pair[0])))
print(list(letters.elements()), sorted(letters.elements()))

numbers = Counter([1, 1, 2, 3, 3, 3])
print(numbers, numbers.get(1), numbers.get(9), numbers.get(9, -1), numbers.get(1, -1))
numbers.update([1, 5])
numbers.update({2: 10, 7: -1})
numbers.update(Counter([5, 5]))
print(numbers)
numbers.subtract([1, 1, 1, 1])
numbers.subtract({3: 1})
numbers.subtract(Counter([2]))
print(numbers, dict(numbers), numbers.total())
print(+numbers, -numbers)

a, b = Counter(a=3, b=1), Counter({"a": 1, "b": 2})
print(a + b, a - b, a & b, a | b, a ^ b)
a += b
print(a)
a -= Counter("aaaaa")
print(a)
a |= Counter("ccc")
print(a)
a &= Counter("bcc")
print(a)
a ^= Counter("bbbd")
print(a)
print(Counter("ab") == Counter("ba"), Counter("ab") != Counter("abb"), Counter("ab") <= Counter("abb"))
print(Counter("ab") < Counter("ab"), Counter("abb") > Counter("ab"), Counter("a") >= Counter("ab"))
print(Counter({"a": 0}) == Counter[str](), Counter({"a": 0}), bool(Counter[str]()), bool(Counter({"a": 0})))

empty: Counter[str] = Counter()
print(empty, empty.most_common(), empty.total(), list(empty.elements()))
empty["x"] = 2
other = empty.copy()
other["x"] += 1
print(empty, other, other.pop("x"), other.pop("x", 7), other.setdefault("y", 4), other)
print(other.popitem(), other)
try:
    other.popitem()
except KeyError as error:
    print("KeyError", error)
try:
    other.pop("q")
except KeyError as error:
    print("KeyError", error)
other.clear()
words = Counter([Word("a"), Word("b"), Word("a")])
print(words, words[Word("a")], words.most_common(1))
pairs = Counter((x % 2, x % 3) for x in range(10))
print(pairs, pairs[0, 0], pairs[(1, 1)])
text = "the quick brown fox jumps over the lazy dog the end"
for word, count in Counter(text.split()).most_common(3):
    print(f"{word:>8} {count}")
print(max(letters, key=lambda x: letters[x]), max(letters.values()), sum(letters.values()))
print([word for word, count in Counter(text.split()).items() if count > 1])
print(Counter(len(word) for word in text.split()))
print(list(reversed(Counter("abc"))))
