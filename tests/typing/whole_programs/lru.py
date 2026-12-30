"""A cache made of entries that know the ones before and after them."""


class Entry:
    def __init__(self, key=None, value=None):
        self.key = key
        self.value = value
        self.prev = None
        self.next = None


class LRUCache:
    def __init__(self, capacity=3):
        self.capacity = capacity
        self.entries = {}
        self.head = Entry()
        self.tail = Entry()
        self.head.next = self.tail
        self.tail.prev = self.head
        self.hits = self.misses = 0

    def _remove(self, entry):
        entry.prev.next = entry.next
        entry.next.prev = entry.prev

    def _push(self, entry):
        entry.prev = self.head
        entry.next = self.head.next
        self.head.next.prev = entry
        self.head.next = entry

    def get(self, key, default=None):
        entry = self.entries.get(key)
        if entry is None:
            self.misses += 1
            return default
        self.hits += 1
        self._remove(entry)
        self._push(entry)
        return entry.value

    def put(self, key, value):
        if key in self.entries:
            self._remove(self.entries[key])
        elif len(self.entries) >= self.capacity:
            last = self.tail.prev
            self._remove(last)
            del self.entries[last.key]
        entry = Entry(key, value)
        self.entries[key] = entry
        self._push(entry)

    def __len__(self):
        return len(self.entries)


cache = LRUCache(2)
cache.put("a", 1)
cache.put("b", 2)
print(cache.get("a"))
cache.put("c", 3)
print(cache.get("b"), cache.get("c"), cache.get("x", 0), len(cache))
print("hits: %d, misses: %d" % (cache.hits, cache.misses))
