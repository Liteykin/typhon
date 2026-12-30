"""Objects of classes that say that they have no hash."""




class A:
    __hash__ = None


class B(A):
    pass


print(hash(A()), len({B(): 1}))
