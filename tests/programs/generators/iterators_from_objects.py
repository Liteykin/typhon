"""Iterators from `__getitem__`, `__call__` and properties, and `next` of what they give."""

import sys
from abc import ABC, abstractmethod
from collections.abc import Iterator
from dataclasses import dataclass


@dataclass
class Edge:
    to: int
    weight: int


class Lines:
    def __init__(self) -> None:
        self.rows: list[list[int]] = [[1, 2], [3], []]
        self.edges = [[Edge(1, 0), Edge(2, 1)], [Edge(0, 1)]]

    def __getitem__(self, at: int) -> Iterator[int]:
        return iter(self.rows[at])

    @property
    def first(self) -> Iterator[int]:
        return iter(self.rows[0])

    @property
    def others(self) -> Iterator[int]:
        for row in self.rows[1:]:
            yield from row
            yield -1

    def __call__(self, at: int, *more: int, times: int = 1) -> Iterator[int]:
        for _ in range(times):
            yield from self.rows[at]
        for other in more:
            yield other


class Graph:
    def __init__(self) -> None:
        self.edges = [[Edge(1, 0), Edge(2, 1)], [Edge(0, 1)], []]

    def __getitem__(self, at: int) -> Iterator[Edge]:
        return iter(self.edges[at])


class Table:
    def __init__(self, lines: Lines | None) -> None:
        self.lines = lines
        self.all = Lines()

    def total(self) -> int:
        found = 0
        for x in self.all[0]:
            found += x
        for x in self.all.first:
            found += x
        for x in self.all(1):
            found += x
        return found


def make(rows: int) -> Lines:
    print("make", rows)
    return Lines()


lines = Lines()
one = len(sys.argv) - 1
for x in lines[one]:
    print(x)
for x in lines.first:
    print(x)
for x in lines.others:
    print(x)
for x in lines(1):
    print(x)
for x in make(3)(one, 7, 8, times=2):
    print(x)
for x in make(4)[one + 1]:
    print(x)
for x in make(5).first:
    print(x)
print(list(lines[0]), sum(lines[0]), [x * 2 for x in lines.first], sorted(lines(0, 5, 0)), max(lines.others))
print(list(zip(lines[0], [5, 6])), list(enumerate(lines[1])), next(lines[0]), dict(zip(lines[0], list(lines.first))))
graph = Graph()
for edge in graph[0]:
    if edge.weight:
        continue
    for other in graph[edge.to]:
        print(edge, other)
print(Table(lines).total(), any(e.weight for e in graph[2]), {e.to for e in graph[0]})
try:
    for x in lines[9]:
        print(x)
except IndexError as e:
    print(e)
