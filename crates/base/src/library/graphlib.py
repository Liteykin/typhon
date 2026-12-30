# An order in which everything comes after what it needs.
from typing import Iterable, Iterator, Mapping, final

class CycleError(ValueError):
    pass

# Stands for a node that `get_ready` gave out, and for one that is done.
_GIVEN = -1
_DONE = -2

class _Node[T]:
    def __init__(self, node: T) -> None:
        self.node = node
        self.missing = 0
        self.after: list[T] = []

@final
class TopologicalSorter[T]:
    def __init__(self, graph: Mapping[T, list[T]] | None = None) -> None:
        self._nodes: dict[T, _Node[T]] = {}
        self._ready: list[T] = []
        self._is_prepared = False
        self._given = 0
        self._finished = 0
        if graph is not None:
            for node, before in graph.items():
                self.add(node, *before)

    def _node(self, node: T) -> _Node[T]:
        if node not in self._nodes:
            self._nodes[node] = _Node(node)
        return self._nodes[node]

    def add(self, node: T, *predecessors: T) -> None:
        if self._is_prepared:
            raise ValueError("Nodes cannot be added after a call to prepare()")
        self._node(node).missing += len(predecessors)
        for before in predecessors:
            self._node(before).after.append(node)

    def prepare(self) -> None:
        if self._given > 0 or self._finished > 0:
            raise ValueError("cannot prepare() after starting sort")
        if not self._is_prepared:
            self._is_prepared = True
            self._ready = [node for node, about in self._nodes.items() if about.missing == 0]
        cycle = self._cycle()
        if cycle:
            raise CycleError("nodes are in a cycle", cycle)

    def _check(self) -> None:
        if not self._is_prepared:
            raise ValueError("prepare() must be called first")

    def get_ready(self) -> tuple[T, ...]:
        self._check()
        ready = tuple(self._ready)
        for node in ready:
            self._nodes[node].missing = _GIVEN
        self._ready.clear()
        self._given += len(ready)
        return ready

    def is_active(self) -> bool:
        self._check()
        return self._finished < self._given or bool(self._ready)

    def __bool__(self) -> bool:
        return self.is_active()

    def done(self, *nodes: T) -> None:
        self._check()
        for node in nodes:
            if node not in self._nodes:
                raise ValueError(f"node {node!r} was not added using add()")
            about = self._nodes[node]
            if about.missing != _GIVEN:
                if about.missing >= 0:
                    raise ValueError(f"node {node!r} was not passed out (still not ready)")
                raise ValueError(f"node {node!r} was already marked done")
            about.missing = _DONE
            for after in about.after:
                next = self._nodes[after]
                next.missing -= 1
                if next.missing == 0:
                    self._ready.append(after)
            self._finished += 1

    # The first path that comes back to a node on it, or nothing.
    def _cycle(self) -> list[T]:
        seen: set[T] = set()
        for start in self._nodes:
            if start in seen:
                continue
            seen.add(start)
            path = [start]
            places = {start: 0}
            # Which node after each one on the path comes next.
            turns = [0]
            while path:
                after = self._nodes[path[-1]].after
                turn = turns[-1]
                if turn == len(after):
                    del places[path.pop()]
                    turns.pop()
                    continue
                turns[-1] = turn + 1
                node = after[turn]
                if node in places:
                    return [*path[places[node]:], node]
                if node not in seen:
                    seen.add(node)
                    places[node] = len(path)
                    path.append(node)
                    turns.append(0)
        return []

    def static_order(self) -> Iterator[T]:
        self.prepare()
        while self.is_active():
            ready = self.get_ready()
            yield from ready
            self.done(*ready)

def TopologicalSorter[T](graph: Mapping[T, set[T]]) -> TopologicalSorter[T]:
    return TopologicalSorter({node: list(before) for node, before in graph.items()})

def TopologicalSorter[T](graph: Mapping[T, frozenset[T]]) -> TopologicalSorter[T]:
    return TopologicalSorter({node: list(before) for node, before in graph.items()})

def TopologicalSorter[T](graph: Mapping[T, tuple[T, ...]]) -> TopologicalSorter[T]:
    return TopologicalSorter({node: list(before) for node, before in graph.items()})
