"""Types in classes below built-in ones."""


class Stack(list[int]):
    def push(self, item):
        self.append(item)

    def top(self):
        return self[-1]

    def pop_all(self):
        found = list(self)
        self.clear()
        return found


class Table(dict[str, float]):
    def __missing__(self, key):
        self[key] = 0.5
        return 0.5

    def add(self, key, value):
        self[key] += value

    def best(self):
        return max(self.items(), key=lambda pair: pair[1])


class Name(str):
    def initials(self, sep):
        return sep.join(word[0] for word in self.split())


def total(stack):
    return sum(stack) + stack.top()


s = Stack()
s.push(3)
s.push(4)
print(total(s), s.pop_all(), s)
t = Table()
t.add("a", 2.0)
t.add("b", 1.0)
print(t, t.best(), Name("Ada Lovelace").initials("."))
