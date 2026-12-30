"""Empty deques, counters and dictionaries that a method puts into lists and dictionaries."""

from collections import Counter, defaultdict, deque


class Scheduler:
    def __init__(self, levels):
        self.levels = [deque() for _ in range(levels)]
        self.by_owner = {}

    def add(self, level, job):
        self.levels[level].append(job)
        self.by_owner.setdefault(job[0], deque()).append(job)

    def take(self):
        for queue in self.levels:
            if queue:
                return queue.popleft()
        return None


def letters(words):
    result = []
    for word in words:
        count = Counter()
        for letter in word:
            count[letter] += 1
        result.append(count)
    return result


def windows(names):
    table = {}
    for name in names:
        table[name] = deque(maxlen=2)
    for name in names:
        for value in range(4):
            table[name].append(value)
    return table


def routes(pairs, n):
    graph = [defaultdict(int) for _ in range(n)]
    for one, other, cost in pairs:
        graph[one][other] += cost
    return graph


def totals(graph):
    return [sum(row.values()) for row in graph]


def both(n):
    fast, slow = deque(), [deque() for _ in range(n)]
    fast.append("a")
    slow[0].append(2)
    for i, queue in enumerate(slow):
        queue.append(i)
    return fast, slow


jobs = Scheduler(2)
jobs.add(1, ("ann", 3))
jobs.add(0, ("bob", 1))
print(jobs.take(), jobs.take(), jobs.take(), len(jobs.by_owner["ann"]))
print([sorted(count.items()) for count in letters(["abca", "bb"])])
print({name: list(values) for name, values in windows(["x", "y"]).items()})
print(totals(routes([(0, 1, 5), (1, 0, 2), (0, 1, 1)], 2)))
print(both(2))
