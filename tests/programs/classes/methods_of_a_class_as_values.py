"""`A.method` means the one of `A`, for objects of classes below it too."""


class A:
    def show(self) -> str:
        return "A"

    def twice(self) -> str:
        return self.show() * 2


class C(A):
    def show(self) -> str:
        return "C"

    def twice(self) -> str:
        return ""


def ask(x: A) -> str:
    return A.twice(x)


print(ask(A()), ask(C()))
print(A.twice(C()))
both = [A(), C()]
print(list(map(A.twice, both)))
print([A.twice(x) for x in both])
f = A.twice
print(f(C()))
