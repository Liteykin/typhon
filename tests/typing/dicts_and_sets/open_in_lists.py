"""A list of empty deques, which get their type from what is put in later."""

from collections import deque, defaultdict, Counter


def spread(items, n):
    queues = [deque() for _ in range(n)]
    for i, item in enumerate(items):
        queues[i % n].append(item)
    return queues


class Rounds:
    def __init__(self, n):
        self.queues = [deque() for _ in range(n)]
        self.counts = {}

    def put(self, at, item):
        self.queues[at].append(item)
        if at not in self.counts:
            self.counts[at] = Counter()
        self.counts[at][item] += 1

    def total(self):
        return sum(len(queue) for queue in self.queues)


graph = [defaultdict(list) for _ in range(3)]
graph[0]["a"].append(1)
graph[1]["b"].append(2)
print(graph[0]["a"], graph[2]["c"])
rounds = Rounds(2)
rounds.put(0, "x")
rounds.put(1, "y")
rounds.put(1, "y")
print(rounds.total(), rounds.counts[1]["y"])
print([list(queue) for queue in spread("abcde", 2)])
by_name = {name: deque() for name in ("a", "b")}
by_name["a"].append(1.5)
print(len(by_name["a"]))
