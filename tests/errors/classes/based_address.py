"""The address of an object that stands for a list."""

class Stack(list[int]):
    pass


s = Stack([1])
t: list[int] = s
u = s
print(s is t, s is u, t is s, s is not t, id(s) == id(t))
