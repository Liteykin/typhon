import sys


class A:
    def __init__(self) -> None:
        self.x = 1

    def __getattr__(self, name):
        return len(name)

    def __setattr__(self, name, value):
        print(name, value)
        super().__setattr__(name, value)

    def __delattr__(self, name):
        object.__delattr__(self, name)


class P:
    def __init__(self, inner):
        self._inner = inner

    def __getattr__(self, name):
        return getattr(self._inner, name)


a = A()
a.x = 5
print(a.x, a.foo)
p = P(a)
print(p.x, p.foo)
