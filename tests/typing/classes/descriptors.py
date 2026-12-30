"""Untyped descriptors."""

import sys


class Checked:
    def __init__(self, least):
        self.least = least

    def __set_name__(self, owner, name):
        self.name = name

    def __get__(self, obj, owner=None):
        if obj is None:
            return self
        return obj.__dict__[self.name]

    def __set__(self, obj, value):
        if value < self.least:
            raise ValueError(self.name)
        obj.__dict__[self.name] = value


class Thing:
    size = Checked(1)
    price = Checked(0)

    def __init__(self, size, price):
        self.size = size
        self.price = price

    def total(self):
        return self.size * self.price


thing = Thing(3, len(sys.argv))
print(thing.size, thing.total())
thing.size += 1
print(thing.size, Thing.size.least)
