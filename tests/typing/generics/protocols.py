"""A protocol without types gets them from the classes that are used for it."""

from typing import Protocol


class Store(Protocol):
    def get(self, key): ...
    def put(self, key, value): ...
    def close(self): ...


class Memory:
    def __init__(self):
        self.data = {}

    def get(self, key):
        return self.data.get(key, 0)

    def put(self, key, value):
        self.data[key] = value

    def close(self):
        self.data.clear()


class Loud:
    def __init__(self, inner):
        self.inner = inner

    def get(self, key):
        print("get", key)
        return self.inner.get(key)

    def put(self, key, value):
        print("put", key, value)
        self.inner.put(key, value)

    def close(self):
        print("close")
        self.inner.close()


def use(store: Store):
    store.put("a", 1)
    store.put("b", store.get("a") + 1)
    print(store.get("b"))
    store.close()


use(Memory())
use(Loud(Memory()))
