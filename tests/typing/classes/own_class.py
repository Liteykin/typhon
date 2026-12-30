"""Methods that return `type(self)(...)` or `cls(...)`, which means `Self`."""


class Node:
    count = 0

    def __init__(self, value):
        self.value = value
        self.next = None

    def clone(self):
        new = type(self)(self.value)
        new.next = self.next
        return new

    @classmethod
    def of(cls, text):
        made = cls(text.strip())
        made.value += "!"
        return made

    def find(self, value):
        if self.value == value:
            return self
        return None

    def bigger(self, other):
        return self if self.value > other.value else other

    def link(self, other):
        self.next = other
        return other


class Special(Node):
    def shout(self):
        return self.value.upper()

    def clone(self):
        new = super().clone()
        new.value += "'"
        return new


print(Special(" a").clone().shout(), Special.of(" b ").shout(), Node.of("c").value)
found = Special("x").find("x")
if found:
    print(found.shout())
print(Node("a").bigger(Node("b")).value, Node("a").link(Node("c")).value)
print(Special("s").clone().clone().shout())
