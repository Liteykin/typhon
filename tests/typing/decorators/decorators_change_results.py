"""Decorators whose wrapper can also return `None`, or always does."""

import functools
import time
from typing import Any


def call_logged(func, *args, **kwargs):
    print("calling")
    return func(*args, **kwargs)


def silent(func):
    def wrapper(*args, **kwargs):
        try:
            return func(*args, **kwargs)
        except ValueError as error:
            print("error", error)
            return None

    return wrapper


def quiet(func):
    @functools.wraps(func)
    def inner(*args: Any, **kwargs: Any) -> Any:
        func(*args, **kwargs)

    return inner


def unused(func):
    def wrapper(*args, **kwargs):
        print("never")
        return func(*args, **kwargs)

    return wrapper


@silent
def parse(text, base=10):
    return int(text, base)


@quiet
def show(name, mark="!"):
    print(name + mark)


class Account:
    def __init__(self, name):
        self.name = name
        self.total = 0

    @silent
    def pay(self, amount, note=""):
        if amount > 100:
            raise ValueError("too much " + note)
        self.total += amount
        return self.total

    @quiet
    def print_all(self):
        print(self.name, self.total)


account = Account("a")
print(account.pay(5), account.pay(200, note="rent"))
account.print_all()
print(parse("12"), parse("x"), parse("ff", base=16))
show("a")
show("b", mark="?")
print(call_logged(parse, "7"))
