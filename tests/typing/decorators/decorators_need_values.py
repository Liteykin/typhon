"""Decorators that compute with the result need to know its type."""


def rounded(fn):
    def inner(*args, **kwargs):
        return round(fn(*args, **kwargs), 2)

    return inner


def upper(fn):
    def inner(*args, **kwargs):
        return fn(*args, **kwargs).upper()

    return inner


def total(fn):
    def inner(*args, **kwargs):
        result = 0
        for value in fn(*args, **kwargs):
            result += value
        return result

    return inner


def doubled(times=2):
    def decorate(fn):
        def inner(*args, **kwargs):
            return fn(*args, **kwargs) * times

        return inner

    return decorate


def added(fn):
    def inner(*args, **kwargs):
        return fn(*args, **kwargs) + 1

    return inner


@rounded
def part(a, b=3):
    return a / b


@upper
def greet(name, greeting="hello"):
    return f"{greeting} {name}"


@total
def squares(n):
    return [i * i for i in range(n)]


@doubled()
def word(text):
    return text


@added
def one(x):
    return x


@added
def half(x):
    return x / 2


print(part(1), part(5, b=7), greet("bob"), greet("eve", greeting="hi"), squares(4), word("ab"), one(1), half(3))
