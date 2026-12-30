"""Methods that return an object of their own class or `None`."""


class Node:
    def __init__(self, name):
        self.name = name

    def maybe(self, yes):
        return self if yes else None

    def other(self, yes):
        if not yes:
            return None
        return type(self)(self.name)


class Leaf(Node):
    def shout(self):
        return self.name.upper()


found = Leaf("a").maybe(True)
print(found.shout() if found else "")
other = Leaf("b").other(True)
if other is not None:
    print(other.shout())
