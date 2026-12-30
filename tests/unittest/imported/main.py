"""Tests from another file, one class for several others, and what nobody imports."""

import sys
import unittest

from more.shapes import ShapeCase, Square, TestSquare as TestOther


class TestBig(ShapeCase):
    def setUp(self) -> None:
        super().setUp()
        self.big = Square(self.square.side * 10)

    def test_area(self) -> None:
        """It is a hundred times as big."""
        self.assertEqual(self.big.area(), 100 * self.square.area())
        self.assertIsNot(self.big, self.square)

    def test_last(self) -> None:
        self.assertGreater(self.square.area(), self.big.area(), f"side {self.big.side}")


print(len(sys.argv) > 0, TestOther.__name__)
result = unittest.main(exit=False, verbosity=1).result
print(result.testsRun, len(result.failures), len(result.errors), result.wasSuccessful())
