"""`a = b = None`, where each name gets values of another type later."""


class Slow:
    def __init__(self):
        self.a = self.b = None
        self.c = 1

    def fill(self):
        self.a = 1
        self.b = "x"


def test():
    slow = Slow()
    x = y = None
    if slow.c:
        x = 1
    if x:
        y = "a"
    first = second = []
    first.append(3)
    slow.fill()
    return x, y, second, slow.a, slow.b


print(test())
