"""A list with more methods."""


class Stack(list[int]):
    def push(self, n: int) -> None:
        self.append(n)

    def top(self) -> int:
        return self[-1]

    def total(self) -> int:
        found = 0
        for n in self:
            found += n
        return found


s = Stack()
s.push(3)
s.append(4)
print(len(s), s.top(), s.total(), s)
