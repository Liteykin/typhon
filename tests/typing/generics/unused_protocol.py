"""A protocol that no class is used for."""

from typing import Protocol


class Greeter(Protocol):
    def greet(self, name): ...


class Named(Protocol):
    name: str


class User:
    def __init__(self, name):
        self.name = name


def hello(thing: Named):
    return "hello " + thing.name


print(hello(User("Ada")))
