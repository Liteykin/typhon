"""`__radd__ = add` with a method that doesn't fit, and `@` for what doesn't know it."""


class A:
    def add(self, x: int, y: int) -> int:
        return x + y

    __radd__ = add
    __len__ = add


print(3 @ 4, [1] @ [2])
x = 3
x @= 2.5
print(A() @ A())
