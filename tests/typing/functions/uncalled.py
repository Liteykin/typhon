"""A module that nobody has used yet, so only its own code says what its functions take."""
import math

LIMIT = 100


class Node:
    def __init__(self, value, next=None):
        self.value = value
        self.next = next

    def last(self):
        node = self
        while node.next is not None:
            node = node.next
        return node


def length(node):
    count = 0
    while node is not None:
        count += 1
        node = node.next
    return count


def hypotenuse(a, b):
    return math.sqrt(a * a + b * b)


def clamp(x):
    if x > LIMIT:
        return LIMIT
    return x


def count_into(counts, key):
    counts[key] = counts.get(key, 0) + 1


def cached(cache, key):
    if key not in cache:
        cache[key] = len(key)
    return cache[key]


def slug(title):
    return "-".join(title.lower().split())


def shout(lines):
    for line in lines:
        print(line.upper())


def total(prices, tax):
    result = 0
    for price in prices:
        result += price * tax
    return result


def label(pair):
    name, number = pair
    return name.title() + str(number + 1)


def fail(message):
    raise ValueError(message)


def countdown(n):
    for i in range(n, 0, -1):
        print(chr(i + 64))


def save(path, lines):
    with open(path, "w") as file:
        for line in lines:
            file.write(line + "\n")


def through(name, prices):
    return slug(name) + str(total(prices, 2))


print("ready")
