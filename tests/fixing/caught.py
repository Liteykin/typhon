"""Who catches what `None` raises doesn't want an `assert` there."""


class Shelf:
    def __init__(self):
        self.top = None

    def put(self, name):
        self.top = name

    def take(self):
        found = self.top.upper()
        self.top = None
        return found


shelf = Shelf()
shelf.put("cup")
try:
    print(shelf.take())
    print(shelf.take())
except AttributeError as error:
    print("empty:", error)
print(shelf.top == None)
