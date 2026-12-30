"""Tests that another file imports."""

import unittest


class Square:
    def __init__(self, side: int) -> None:
        self.side = side

    def area(self) -> int:
        return self.side * self.side


class ShapeCase(unittest.TestCase):
    """What several tests need."""

    def setUp(self) -> None:
        self.square = Square(3)

    def check(self, area: int) -> None:
        self.assertEqual(self.square.area(), area)


class TestSquare(ShapeCase):
    def test_area(self) -> None:
        self.check(9)

    def test_wrong(self) -> None:
        self.check(8)
