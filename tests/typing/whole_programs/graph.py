"""A graph with costs, searched by breadth and for the cheapest way."""


class Graph:
    def __init__(self):
        self.edges = {}

    def add(self, a, b, cost=1):
        self.edges.setdefault(a, []).append((b, cost))
        self.edges.setdefault(b, []).append((a, cost))

    def neighbours(self, node):
        return self.edges.get(node, [])

    def bfs(self, start):
        seen = {start}
        order = []
        queue = [start]
        while queue:
            node = queue.pop(0)
            order.append(node)
            for other, _ in self.neighbours(node):
                if other not in seen:
                    seen.add(other)
                    queue.append(other)
        return order

    def shortest(self, start, end):
        costs = {start: 0}
        previous = {}
        todo = [(0, start)]
        while todo:
            todo.sort()
            cost, node = todo.pop(0)
            if node == end:
                break
            for other, more in self.neighbours(node):
                new = cost + more
                if other not in costs or new < costs[other]:
                    costs[other] = new
                    previous[other] = node
                    todo.append((new, other))
        if end not in costs:
            return None, []
        path = [end]
        while path[-1] != start:
            path.append(previous[path[-1]])
        return costs[end], path[::-1]


g = Graph()
for line in """a b 7
a c 9
a f 14
b c 10
b d 15
c d 11
c f 2
d e 6
e f 9""".splitlines():
    a, b, cost = line.split()
    g.add(a, b, int(cost))
print(g.bfs("a"))
cost, path = g.shortest("a", "e")
print(cost, " -> ".join(path))
print(g.shortest("a", "z"))
