"""Equal parts in different objects must give the same keys, including short bytes with zeroes."""

from dataclasses import dataclass


@dataclass(frozen=True)
class Key:
    number: int
    flag: bool
    pair: tuple[str, float]


places = {Key(i, i % 2 == 0, (str(i), i / 2)): i for i in range(80)}
print(sum(places[Key(i, i % 2 == 0, (str(i), i * 0.5))] for i in range(80)))
print(Key(0, True, ("0", -0.0)) in places, Key(0, False, ("0", 0.0)) in places)
parts = [b"a\0bcdefghij"[:i] for i in range(12)]
table = {part: i for i, part in enumerate(parts)}
print([table[(part + b"!")[:-1]] for part in parts])
print([part + b"\0" in table for part in parts])

# A large value in the same table does not change how its keys are compared.
texts = {str(i): 2**80 + i for i in range(10)}
blobs = {part: 2**80 + i for i, part in enumerate(parts)}
print(texts.pop("4"), texts.get("4"), blobs.pop(b"a\0"), blobs.get(b"a\0"))
