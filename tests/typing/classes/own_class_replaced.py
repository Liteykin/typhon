"""Methods with `Self` that a class below replaces, some of them by its own class."""


class Animal:
    def __init__(self, name):
        self.name = name

    def copy(self):
        raise NotImplementedError

    def me(self):
        return self


class Dog(Animal):
    def copy(self):
        return type(self)(self.name + "'")

    def bark(self):
        return self.name + " barks"


class Puppy(Dog):
    def play(self):
        return "plays"


print(Dog("rex").copy().bark(), Puppy("bo").copy().play(), Puppy("bo").me().copy().bark())
animals = [Dog("a"), Puppy("b")]
for animal in animals:
    print(animal.copy().name, animal.me().name)


class Builder:
    def __init__(self):
        self.parts = {}
        self.parent = None

    def set(self, key, value):
        self.parts[key] = value
        return self

    def child(self):
        new = self.__class__()
        new.parent = self
        return new

    def root(self):
        node = self
        while node.parent is not None:
            node = node.parent
        return node

    def either(self, other):
        return other or self

    def fresh(self):
        return Builder()

    @property
    def me(self):
        return self

    def __iter__(self):
        return iter(self.parts)

    def __eq__(self, other):
        return isinstance(other, Builder) and self.parts == other.parts


class Loud(Builder):
    def shout(self):
        print(self.parts)
        return self

    def set(self, key, value):
        print("set", key)
        return super().set(key, value)


Loud().set("a", 1).shout().child().set("b", 2).shout().me.shout()
print(Loud().child().root().parts, list(Loud().set("x", 3)))
print(Builder().set("q", 1).fresh().parts)
