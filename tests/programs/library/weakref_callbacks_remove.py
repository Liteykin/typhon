"""The callback of a weak reference takes the reference out of where it is."""

import weakref


class Sub:
    def __init__(self, n: int) -> None:
        self.n = n


class Bus:
    def __init__(self) -> None:
        self.subs: list[weakref.ref[Sub]] = []

    def add(self, sub: Sub) -> None:
        self.subs.append(weakref.ref(sub, self.drop))

    def drop(self, gone: weakref.ref[Sub]) -> None:
        self.subs.remove(gone)


def forget(gone: weakref.ref[Sub]) -> None:
    del by_reference[gone]


listed: list[weakref.ref[Sub]] = []
unique: set[weakref.ref[Sub]] = set()
by_reference: dict[weakref.ref[Sub], int] = {}
bus = Bus()
first, second = Sub(1), Sub(2)
for sub in (first, second):
    listed.append(weakref.ref(sub, listed.remove))
    unique.add(weakref.ref(sub, unique.discard))
    by_reference[weakref.ref(sub, forget)] = sub.n
    bus.add(sub)
del sub
print(len(listed), len(unique), by_reference[weakref.ref(first)], len(bus.subs), weakref.ref(second) in listed)
del first
print(len(listed), len(unique), list(by_reference.values()), len(bus.subs), weakref.ref(second) in unique)
del second
print(listed, unique, by_reference, bus.subs)
