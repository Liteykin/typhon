"""Uses a class of another file that reaches a class inside of it through `self`."""

from one import Named, Other

print(Named().label(), Other().label(), Named().shadowed())
