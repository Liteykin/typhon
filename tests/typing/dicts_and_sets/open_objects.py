"""Objects of the library that don't say what is in them. What is done with them later does."""

from collections import Counter, OrderedDict, defaultdict, deque


def by_length(words):
    groups = defaultdict(list)
    for word in words:
        groups[len(word)].append(word)
    return groups


def pairs(rows):
    table = defaultdict(lambda: defaultdict(int))
    for a, b in rows:
        table[a][b] += 1
    return table


def letters(words):
    seen = Counter()
    for word in words:
        seen.update(word)
    return seen


def reached(graph, start):
    queue = deque()
    queue.append((start, 0))
    steps = {start: 0}
    while queue:
        node, count = queue.popleft()
        for other in graph[node]:
            if other not in steps:
                steps[other] = count + 1
                queue.append((other, count + 1))
    return steps


class Index:
    def __init__(self):
        self.places = defaultdict(set)
        self.weights = defaultdict(float)
        self.last = deque(maxlen=2)

    def add(self, word, place):
        self.places[word].add(place)
        self.weights[word] += 0.5
        self.last.append(word)

    def find(self, word):
        return sorted(self.places[word])


def either(is_first):
    first = defaultdict(int)
    second = defaultdict(int)
    chosen = first if is_first else second
    chosen["x"] += 1
    return first["x"], second["x"]


def maybe(is_there):
    queue = None
    if is_there:
        queue = deque([])
        queue.append(1)
    return queue


def add_to(groups, key):
    groups[key].append(key)


# Nothing says what this one has as its keys.
def never_used():
    return len(defaultdict(list))


print(sorted(by_length(["a", "bb", "cc"]).items()))
print(pairs([("a", 1), ("a", 1), ("b", 2)])["a"][1])
print(letters(["ab", "ba", "a"]).most_common(1))
print(reached({1: [2, 3], 2: [4], 3: [4], 4: []}, 1))
index = Index()
index.add("x", 3)
index.add("x", 1)
print(index.find("x"), index.weights["x"], index.last)
print(either(True), maybe(True), maybe(False))
shared = defaultdict(list)
add_to(shared, "k")
print(shared["k"])
ordered = OrderedDict()
ordered["b"] = 1
ordered["a"] = 2
print(list(ordered.items()))
print(never_used())
