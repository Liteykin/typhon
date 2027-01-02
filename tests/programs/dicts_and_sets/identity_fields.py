"""Equal keys require the same object in their identity field, even when other fields match."""

from dataclasses import dataclass


class Label:
    def __init__(self, value: int):
        self.value = value


@dataclass(frozen=True)
class Key:
    label: Label
    index: int
    title: str


labels = [Label(i % 2) for i in range(32)]
table = {Key(label, i % 2, "text"): i for i, label in enumerate(labels)}
print(len(table), sum(table[Key(label, i % 2, "text")] for i, label in enumerate(labels)))
print(Key(Label(0), 0, "text") in table, Key(labels[0], 0, "text") in table)
