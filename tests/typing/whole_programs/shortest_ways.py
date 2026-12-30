"""Shortest ways, components and a topological order."""


class Graph:
    def __init__(self, directed=False):
        self.directed = directed
        self.edges = {}

    def add(self, a, b, weight=1):
        self.edges.setdefault(a, {})[b] = weight
        self.edges.setdefault(b, {})
        if not self.directed:
            self.edges[b][a] = weight

    def nodes(self):
        return sorted(self.edges)

    def neighbours(self, node):
        return self.edges[node].items()


def dijkstra(graph, start):
    distances = {start: 0}
    previous = {}
    todo = [start]
    done = set()
    while todo:
        todo.sort(key=lambda n: distances[n])
        node = todo.pop(0)
        if node in done:
            continue
        done.add(node)
        for other, weight in graph.neighbours(node):
            distance = distances[node] + weight
            if other not in distances or distance < distances[other]:
                distances[other] = distance
                previous[other] = node
                todo.append(other)
    return distances, previous


def path(previous, end):
    result = [end]
    while end in previous:
        end = previous[end]
        result.append(end)
    return result[::-1]


def components(graph):
    seen = set()
    found = []

    def visit(node, group):
        if node in seen:
            return
        seen.add(node)
        group.append(node)
        for other, _ in graph.neighbours(node):
            visit(other, group)

    for node in graph.nodes():
        if node not in seen:
            group = []
            visit(node, group)
            found.append(group)
    return found


def order(graph):
    result, state = [], {}

    def visit(node):
        if state.get(node) == "done":
            return True
        if state.get(node) == "open":
            return False
        state[node] = "open"
        for other, _ in graph.neighbours(node):
            if not visit(other):
                return False
        state[node] = "done"
        result.append(node)
        return True

    for node in graph.nodes():
        if not visit(node):
            return None
    return result[::-1]


g = Graph()
for a, b, w in [("a", "b", 7), ("a", "c", 9), ("a", "f", 14), ("b", "c", 10), ("c", "f", 2), ("x", "y", 1)]:
    g.add(a, b, w)
distances, previous = dijkstra(g, "a")
print(distances, path(previous, "f"))
print(components(g))
d = Graph(directed=True)
for a, b in [("shirt", "tie"), ("tie", "jacket"), ("trousers", "shoes"), ("trousers", "belt"), ("belt", "jacket")]:
    d.add(a, b)
print(order(d))
d.add("jacket", "shirt")
print(order(d))
