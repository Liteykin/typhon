"""A cache that forgets what was used longest ago, and functions that remember their results."""


class LRU:
    """Keeps the results that were used last."""

    def __init__(self, size):
        self.size = size
        self.values = {}
        self.hits = self.misses = 0

    def get(self, key):
        if key not in self.values:
            self.misses += 1
            return None
        self.hits += 1
        value = self.values.pop(key)
        self.values[key] = value
        return value

    def put(self, key, value):
        self.values.pop(key, None)
        if len(self.values) >= self.size:
            oldest = next(iter(self.values))
            del self.values[oldest]
        self.values[key] = value


def memoize(function):
    cache = {}

    def wrapper(n):
        if n not in cache:
            cache[n] = function(n)
        return cache[n]

    return wrapper


@memoize
def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)


def cached(cache, compute):
    def lookup(key):
        value = cache.get(key)
        if value is None:
            value = compute(key)
            cache.put(key, value)
        return value

    return lookup


cache = LRU(2)
shout = cached(cache, lambda text: text.upper() + "!")
print([shout(word) for word in ["a", "b", "a", "c", "b", "a"]])
print(cache.hits, cache.misses, list(cache.values))
print(fib(80))
