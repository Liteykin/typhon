"""A program of ordinary size that reads a file and prints a report."""

import sys
from dataclasses import dataclass


@dataclass
class Item:
    name: str
    price: float
    tags: list[str]


def load(path: str) -> list[Item]:
    items: list[Item] = []
    with open(path) as f:
        for line in f:
            parts = line.strip().split(",")
            items.append(Item(parts[0], float(parts[1]), parts[2:]))
    return items


def by_tag(items: list[Item]) -> dict[str, list[Item]]:
    found: dict[str, list[Item]] = {}
    for item in items:
        for tag in item.tags:
            if tag not in found:
                found[tag] = []
            found[tag].append(item)
    return found


def report(items: list[Item]) -> str:
    text = ""
    for tag, group in sorted(by_tag(items).items(), key=lambda pair: pair[0]):
        total = sum([item.price for item in group], 0.0)
        text += f"{tag}: {total:.2f}\n"
    return text


def main() -> None:
    if len(sys.argv) < 2:
        sys.exit("give me a file")
    print(report(load(sys.argv[1])))


main()
