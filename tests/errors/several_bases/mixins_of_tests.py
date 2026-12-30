"""A mixin that uses what only the test has."""

import unittest


class Common:
    def test_it(self) -> None:
        self.assertEqual(self.make(), 4)


class TestA(Common, unittest.TestCase):
    def make(self) -> int:
        return 4


unittest.main()
