"""Classes that say that they have no hash."""




class A:
    def __eq__(self, other: object) -> bool:
        return True
    __hash__ = None


class B(A):
    __hash__ = None


print(A() == B())
