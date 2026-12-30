"""Test cases with mixins that have a `setUp` of their own."""

import sys
import unittest


class Logged:
    log: list[str]

    def setUp(self) -> None:
        self.log = ["logged"]
        super().setUp()
        self.log.append("after")

    def tearDown(self) -> None:
        print("down", self.log, file=sys.stderr)
        super().tearDown()

    def test_logged(self) -> None:
        """The log has something."""
        assert len(self.log) > 1


class Numbers(unittest.TestCase):
    def setUp(self) -> None:
        self.numbers = [1, 2, 3]

    @classmethod
    def setUpClass(cls) -> None:
        print("class", cls.__name__, file=sys.stderr)

    def total(self) -> int:
        return sum(self.numbers)

    def test_total(self) -> None:
        self.assertEqual(self.total(), 6)


class Both(Logged, Numbers):
    def setUp(self) -> None:
        super().setUp()
        self.name = "both"

    def test_both(self) -> None:
        self.assertEqual(self.log, ["logged", "after"])
        self.assertEqual(self.name, "both")

    def test_total(self) -> None:
        """Replaced."""
        super().test_total()
        self.assertTrue(self.total() == 7, "not seven")


class Error(Logged, unittest.TestCase):
    def test_error(self) -> None:
        raise KeyError(self.log[0])


class Plain(Logged):
    pass


if __name__ == "__main__":
    unittest.main()
