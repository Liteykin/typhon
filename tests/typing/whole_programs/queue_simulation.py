"""Customers in a shop that wait at several counters, with random numbers of its own."""


class Random:
    """A simple generator, so that every run is the same."""

    def __init__(self, seed):
        self.state = seed

    def next(self):
        self.state = (self.state * 1103515245 + 12345) % 2**31
        return self.state

    def between(self, low, high):
        return low + self.next() % (high - low + 1)

    def choice(self, items):
        return items[self.next() % len(items)]


class Customer:
    def __init__(self, number, arrival, items):
        self.number = number
        self.arrival = arrival
        self.items = items
        self.served = None

    def waited(self):
        return self.served - self.arrival


class Counter:
    def __init__(self, speed):
        self.speed = speed
        self.queue = []
        self.current = None
        self.left = 0

    def join(self, customer):
        self.queue.append(customer)

    def tick(self, now, done):
        if self.left > 0:
            self.left -= 1
            if self.left == 0:
                done(self.current)
                self.current = None
        if self.current is None and self.queue:
            self.current = self.queue.pop(0)
            self.current.served = now
            self.left = max(1, self.current.items // self.speed)

    def __len__(self):
        return len(self.queue) + (self.current is not None)


def simulate(minutes, speeds, seed=42):
    random = Random(seed)
    counters = [Counter(speed) for speed in speeds]
    finished = []
    number = 0
    for now in range(minutes):
        if random.between(1, 3) == 1:
            number += 1
            customer = Customer(number, now, random.between(1, 30))
            shortest = min(counters, key=len)
            shortest.join(customer)
        for counter in counters:
            counter.tick(now, finished.append)
    return finished, sum(len(c) for c in counters)


def report(finished):
    waits = [c.waited() for c in finished]
    return {"count": len(waits), "longest": max(waits), "total": sum(waits)}


finished, left = simulate(200, [2, 4])
print(report(finished), left)
print([c.number for c in finished][:12])
print(Random(1).choice(["a", "b", "c"]), Random(5).choice([10, 20, 30]))
