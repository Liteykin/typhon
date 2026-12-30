import sys
from graphlib import CycleError, TopologicalSorter
from random import Random

numbers = Random(int(sys.argv[1]))

for _ in range(1500):
    size = numbers.randrange(1, 9)
    graph = {
        numbers.randrange(size): [numbers.randrange(size) for _ in range(numbers.randrange(3))]
        for _ in range(numbers.randrange(size))
    }
    sorter = TopologicalSorter(graph)
    try:
        sorter.prepare()
        while sorter:
            ready = sorter.get_ready()
            print(ready, end=" ")
            waiting = list(ready)
            numbers.shuffle(waiting)
            for node in waiting:
                sorter.done(node)
        print()
    except CycleError as error:
        print(graph, error)
