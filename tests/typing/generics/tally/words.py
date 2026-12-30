from collections import defaultdict
from boxes import Stack


def by_length(words):
    groups = defaultdict(list)
    for word in words:
        groups[len(word)].append(word)
    return groups


def stacked(words):
    stack = Stack[str]()
    for word in words:
        stack.push(word)
    return stack
