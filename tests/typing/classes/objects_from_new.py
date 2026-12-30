class Single(object):
    _it = None

    def __new__(cls, *args, **kwargs):
        if not cls._it:
            cls._it = super(Single, cls).__new__(cls)
            cls._it.count = 0
            cls._it.names = []
        return cls._it

    def add(self, name):
        self.count += 1
        self.names.append(name)


class Vec:
    def __new__(cls, x, y):
        obj = super().__new__(cls)
        obj.x = x
        obj.y = y
        return obj

    def __add__(self, other):
        return Vec(self.x + other.x, self.y + other.y)


a, b = Single(), Single()
a.add("x")
b.add("y")
print(a.count, b.names, a is b)
v = Vec(1, 2) + Vec(3, 4)
print(v.x, v.y)
