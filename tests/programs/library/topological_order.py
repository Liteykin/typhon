from collections.abc import Callable
from graphlib import CycleError, TopologicalSorter


def attempt(act: Callable[[], object]) -> None:
    try:
        print("fine:", act())
    except CycleError as error:
        print("cycle:", error)
    except ValueError as error:
        print("no:", error)


print(list(TopologicalSorter({"D": ["B", "C"], "C": ["A"], "B": ["A"]}).static_order()))
print([*TopologicalSorter({3: {2}, 2: {1}, 5: set(), 1: {5}}).static_order()])

print([*TopologicalSorter({"b": ("a",), "c": ("b", "a")}).static_order()])
print([*TopologicalSorter({"b": frozenset({"a"}), "c": frozenset({"b"})}).static_order()])

tasks: TopologicalSorter[str] = TopologicalSorter()
tasks.add("test", "build", "install")
tasks.add("build", "fetch")
tasks.add("install")
tasks.add("deploy", "test", "test")
tasks.prepare()
rounds = 0
while tasks.is_active():
    ready = tasks.get_ready()
    print(rounds, ready, tasks.get_ready())
    tasks.done(*ready)
    rounds += 1
print(tasks.is_active(), bool(tasks))

numbers = TopologicalSorter({1: [2], 2: [3]})
attempt(lambda: numbers.get_ready())
attempt(lambda: numbers.is_active())
attempt(lambda: numbers.done(1))
attempt(lambda: numbers.prepare())
attempt(lambda: numbers.prepare())
attempt(lambda: numbers.add(4))
attempt(lambda: numbers.get_ready())
attempt(lambda: numbers.prepare())
attempt(lambda: numbers.done(9))
attempt(lambda: numbers.done(1))
attempt(lambda: numbers.done(3))
attempt(lambda: numbers.done(3))
attempt(lambda: numbers.get_ready())

for circle in ({1: [2], 2: [1]}, {1: [2], 2: [3], 3: [1]}, {1: [1]}, {1: [2, 5], 2: [3], 3: [4], 4: [2], 5: [1]}):
    sorter = TopologicalSorter(circle)
    attempt(lambda: list(sorter.static_order()))
    print(sorter.get_ready())

big = TopologicalSorter({n: [n // 2, n // 3] for n in range(2, 200)})
print(list(big.static_order()))
