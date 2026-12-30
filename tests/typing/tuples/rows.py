"""`*args` and tuples that grow, also as keys of a cache."""

import sys


def add(*xs):
    total = 0
    for x in xs:
        total += x
    return total


def keep(*xs):
    return xs


class Node:
    def __init__(self, name, children=()):
        self.name = name
        self.children = children
        self.log = ()

    def walk(self):
        self.log += (self.name,)
        out = (self.name,)
        for c in self.children:
            out = out + c.walk()
        return out


def key(kind, *args):
    return (kind,) + args


def pick(n):
    if n == 0:
        return ()
    if n == 1:
        return (1,)
    return (1, 2)


cache = {}


def memo(*args):
    if args not in cache:
        cache[args] = sum(args)
    return cache[args]


tree = Node("a", (Node("b"), Node("c", (Node("d"),))))
print(add(1, 2), keep(1, 2), keep(), tree.walk(), tree.log, key("x", "y"), pick(0), pick(2), memo(1, 2), cache)
words = tuple("a b c".split())
print(words, words[1:], len(words))
print(tuple(x * 2 for x in range(3)))
