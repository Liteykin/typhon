"""`dict.fromkeys` with numbers and without values."""

import sys


def colors(graph, start):
    color = dict.fromkeys(graph, 0)
    color[start] = 1
    return color


def distances(graph, far):
    return dict.fromkeys(graph, far)


def unique(words):
    return list(dict.fromkeys(words))


graph = {"a": ["b"], "b": []}
print(colors(graph, "a"), distances(graph, float("inf")), unique(sys.argv[1:] + ["x", "x"]))
