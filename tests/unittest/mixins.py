"""Test cases that get tests and helpers from mixins."""

import unittest


class Checks:
    def assert_even(self, n: int) -> None:
        if n % 2:
            raise AssertionError(f"{n} is odd")

    def make(self) -> int:
        return 4


class CommonTests:
    size: int

    def test_size(self) -> None:
        assert self.size > 0

    def test_make(self) -> None:
        assert self.size + 1 > 1


class TestA(CommonTests, Checks, unittest.TestCase):
    def setUp(self) -> None:
        self.size = 3

    def test_own(self) -> None:
        self.assertEqual(self.make(), 4)
        self.assert_even(self.make())


class TestB(CommonTests, unittest.TestCase):
    size = 5

    def test_b(self) -> None:
        self.assertEqual(self.size, 5)


if __name__ == "__main__":
    unittest.main()
