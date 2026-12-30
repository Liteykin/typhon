"""Written long ago, when every class had to say `object`."""


class Memo(object):
    def __init__(self, make):
        self.make = make
        self.known = {}
        self.misses = 0

    def __getitem__(self, key):
        if key not in self.known:
            self.misses += 1
            self.known[key] = self.make(key)
        return self.known[key]


class Pipeline(object):
    def __init__(self, items):
        self.items = list(items)

    def keep(self, test):
        self.items = [item for item in self.items if test(item)]
        return self

    def largest(self, by):
        best = self.items[0]
        for item in self.items:
            if by(item) > by(best):
                best = item
        return best


def total(items, start):
    result = start
    for item in items:
        result += item
    return result


def length(text):
    return len(text)


squares = Memo(lambda n: n * n)
print(squares[4], squares[4], squares.misses)
lengths = Memo(length)
print(lengths["four"], lengths.misses)
numbers = Pipeline([5, 3, 8, 1]).keep(lambda n: n > 2)
print(numbers.items, numbers.largest(lambda n: -n))
words = Pipeline(["to", "be", "or", "not"]).keep(lambda word: "o" in word)
print(words.items, words.largest(len))
print(total([1, 2], 3), total((1.5, 2.5), 0.0), total(["a", "b"], ">"))
