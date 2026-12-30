"""Types that come from `__name__`, `__doc__` and `__class__`."""


class Animal:
    """An animal."""

    def __init__(self, name):
        self.name = name

    def about(self):
        return self.__class__.__name__

    def text(self):
        return self.__doc__

    def again(self):
        return self.__class__(self.name)

    def kind(self):
        return __class__.__qualname__


class Plain:
    def text(self):
        return self.__doc__


def name_of(thing):
    return type(thing).__qualname__


def called(f):
    return f.__name__


def logged(f):
    def wrapper(n):
        return f(n)

    wrapper.__name__ = f.__name__
    wrapper.__doc__ = f.__doc__
    return wrapper


@logged
def double(n):
    """Doubles."""
    return n * 2


animal = Animal("a")
print(animal.about(), animal.text(), animal.again().name, animal.kind(), Plain().text())
print(name_of(animal), called(name_of), double(4), double.__name__, double.__doc__)
