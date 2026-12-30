"""Mistakes that Python finds once the line runs. A union never makes them go away."""


class Dog:
    def __init__(self, name):
        self.name = name

    def speak(self):
        return self.name + " says wuff"


class Stone:
    def __init__(self, weight):
        self.weight = weight


def total(prices):
    result = 0
    for price in prices:
        result += price
    return result


def is_big(value, limit):
    return value > limit


def talk(things):
    return [thing.speak() for thing in things]


def line(words):
    return ", ".join(words)


print(total([1, 2]), is_big(3, 2), talk([Dog("rex")]), line(["a", "b"]))
try:
    print(total([1, "2"]))
except TypeError:
    print("no total")
try:
    print(is_big("3", 2))
except TypeError:
    print("nobody knows")
try:
    print(talk([Dog("rex"), Stone(3)]))
except AttributeError:
    print("it is quiet")
try:
    print(line(["a", 1]))
except TypeError:
    print("no line")
