"""A tuple, a balance and a best value that start with a whole number and get a float."""


def area(shape):
    kind, size = shape
    if kind == "circle":
        return 3.14 * size ** 2
    return size * size


shapes = [("circle", 1), ("square", 2.5), ("circle", 2)]
print([area(s) for s in shapes])
best = 0
for s in shapes:
    if area(s) > best:
        best = area(s)
print(best)


class Account:
    def __init__(self, owner, balance=0):
        self.owner = owner
        self.balance = balance

    def deposit(self, amount):
        self.balance += amount
        return self.balance


a = Account("ann")
a.deposit(10)
a.deposit(2.5)
print(a.balance)
b = Account("bob", 100)
print(b.deposit(1), b.balance)


def mean(xs):
    return sum(xs) / len(xs)


print(mean([1, 2, 3.5]), mean([1, 2]))
