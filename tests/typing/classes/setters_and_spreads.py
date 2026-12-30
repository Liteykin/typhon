"""A property with a setter, and calls with `*` and `**`."""


class Tank:
    def __init__(self, size):
        self.size = size
        self._level = 0.0

    @property
    def level(self):
        return self._level

    @level.setter
    def level(self, value):
        if value < 0 or value > self.size:
            raise ValueError("no room")
        self._level = value

    @property
    def free(self):
        return self.size - self._level


def fill(tank, by):
    tank.level += by
    return tank.free


tank = Tank(10.0)
tank.level = 2.5
print(tank.level, fill(tank, 3.0))
try:
    tank.level = 50.0
except ValueError as error:
    print(error)


def area(width, height):
    return width * height


def total(*numbers):
    return sum(numbers)


def largest(numbers):
    return max(*numbers)


def forward(*args):
    return total(*args)


size = [3, 4]
print(area(*size), total(*size), total(1, *size), largest(size), forward(1, 2, 3))
both = (5, 6)
print(area(*both), max(*size, 9), min(*size))
