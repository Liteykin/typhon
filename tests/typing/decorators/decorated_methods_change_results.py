"""Two decorators on one method, of which one puts the result into a list."""


def listed(func):
    def wrapper(*args, **kwargs):
        return [func(*args, **kwargs)]

    return wrapper


def traced(func):
    def wrapper(*args, **kwargs):
        return func(*args, **kwargs)

    return wrapper


class Shape:
    @traced
    def area(self):
        return 1.5

    @traced
    @listed
    def scaled(self, by=2.0):
        return self.area() * by


print(Shape().scaled(), Shape().scaled(3.0))
