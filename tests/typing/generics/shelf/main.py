"""A generic stack in one file, used for texts and points by another."""

import stack
from shapes import Point
from stack import Stack, drain


def last(items):
    return items[-1]


words = Stack("words")
for word in "to be or not".split():
    words.push(word)
points = Stack("points")
points.push(Point(1, 2))
points.push(Point(3, 4))
numbers = stack.Stack("numbers")
numbers.push(2.5)
print(points.pop().x + numbers.pop())
print(drain(words), drain(points), stack.drain(numbers))
print(last([1, 2]) + 1, last(["a", "b"]).upper(), last([Point(0, 0)]))
