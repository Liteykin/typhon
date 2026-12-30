"""Attributes that start as an empty object of the library, where only their own types are missing."""

import queue
from collections import Counter, OrderedDict, defaultdict, deque
from weakref import WeakValueDictionary


class Words:
    def __init__(self) -> None:
        self.counts = defaultdict(int)
        self.weights = defaultdict(float)
        self.zeros = defaultdict(lambda: 0)
        self.places = defaultdict(list)
        self.lengths = defaultdict(set)
        self.pairs = defaultdict(lambda: defaultdict(int))
        self.letters = Counter()
        self.last = deque(maxlen=2)
        self.first = OrderedDict()
        self.seen = set()
        self.jobs = queue.Queue()
        self.later = queue.PriorityQueue()

    def add(self, word: str, place: int) -> None:
        self.counts[word] += 1
        self.weights[word] += 0.5
        self.zeros[place] += 2
        self.places[word].append(place)
        self.lengths[len(word)].add(word)
        self.pairs[word[0]][word[-1]] += 1
        self.letters.update(word)
        self.last.appendleft(word)
        self.first.setdefault(word, place)
        self.seen.add(place)
        self.jobs.put(word)
        self.later.put((-place, word))


words = Words()
for number, word in enumerate(["one", "two", "one", "three"]):
    words.add(word, number)
print(sorted(words.counts.items()), sorted(words.weights.items()), sorted(words.zeros.items()))
print(sorted(words.places.items()), sorted(words.lengths[3]), words.pairs["o"]["e"])
print(words.letters.most_common(2), words.last, words.first, sorted(words.seen))
print(words.jobs.get(), words.jobs.qsize(), words.later.get())


class Counts:
    def __init__(self) -> None:
        self.start()

    def start(self) -> None:
        self.all = defaultdict(int)


class Below(Counts):
    def add(self, word: str) -> int:
        self.all[word] += 1
        return self.all[word]


below = Below()
print(below.add("a"), below.add("a"))
below.start()
print(below.add("a"), below.all["b"])


class Line:
    def __init__(self, first: str) -> None:
        self.waiting = deque()
        self.waiting.append(first)
        self.done = deque()

    def next(self) -> str:
        return self.waiting.popleft()


line = Line("a")
line.done.append(3)
print(line.next(), len(line.waiting), line.done[0] + 1)


def longest(counts: defaultdict[str, int]) -> str:
    return max(counts, key=len)


class Passed:
    def __init__(self) -> None:
        self.counts = defaultdict(int)
        self.names = deque()

    def longest(self) -> str:
        return longest(self.counts)

    def all(self) -> deque[str]:
        return self.names


passed = Passed()
passed.counts["ab"] = passed.counts["a"] + 1
passed.all().append("c")
print(passed.longest(), passed.all())


class Leaf:
    def __init__(self, name: str) -> None:
        self.name = name


class Tree:
    leaves = OrderedDict()

    def __init__(self) -> None:
        self.known = WeakValueDictionary()

    def add(self, leaf: Leaf) -> None:
        self.known[leaf.name] = leaf
        self.leaves[leaf.name] = len(self.known)


leaf = Leaf("oak")
tree = Tree()
tree.add(leaf)
print(tree.known["oak"].name, Tree.leaves)
JOBS = queue.LifoQueue()
JOBS.put(1.5)
print(JOBS.get() * 2)


class Swapped[V, K](defaultdict[V, K]):
    pass


class Turned[V, K](defaultdict[K, V]):
    pass


class Table[K, V]:
    def __init__(self) -> None:
        self.all: dict[K, V] = {}

    def __getitem__(self, key: K) -> V:
        return self.all[key]

    def __setitem__(self, key: K, value: V) -> None:
        self.all[key] = value


class SwappedTable[V, K](Table[V, K]):
    pass


class Swaps:
    def __init__(self) -> None:
        self.counts = Swapped(int)
        self.groups = Swapped(list)
        self.turned = Turned(int)
        self.table = SwappedTable()

    def add(self, word: str) -> None:
        self.counts[word] += 1
        self.groups[word].append(len(word))
        self.turned[word] += 2
        self.table[word] = 1.5


swaps = Swaps()
for word in ["a", "ab", "a"]:
    swaps.add(word)
print(swaps.counts["a"] + 1, swaps.groups["a"], swaps.turned["ab"], swaps.table["a"] * 2)
