"""Tests that pass and tests that don't, with `setUp`."""

import unittest


def area(width: int, height: int) -> int:
    if width < 0:
        raise ValueError("negative width")
    return width * height


class TestArea(unittest.TestCase):
    def setUp(self) -> None:
        self.sizes = [(1, 2), (3, 4)]
        self.name = "area"

    def test_small(self) -> None:
        """Small ones work."""
        self.assertEqual(area(1, 2), 2)

    def test_wrong(self) -> None:
        self.assertEqual(area(3, 4), 13)

    def test_list(self) -> None:
        self.assertEqual([area(a, b) for a, b in self.sizes], [2, 12, 5])

    def test_text(self) -> None:
        self.assertEqual(self.name + "\nmore", "aera\nmore", "names")

    def test_raises(self) -> None:
        with self.assertRaises(ValueError) as caught:
            area(-1, 2)
        self.assertEqual(str(caught.exception), "negative width")
        self.assertRaises(ValueError, area, -1, 3)

    def test_not_raised(self) -> None:
        with self.assertRaises(ValueError):
            area(1, 2)

    def test_error(self) -> None:
        area(-5, 1)

    def test_truth(self) -> None:
        self.assertTrue(area(1, 1) == 1)
        self.assertFalse(area(1, 1) == 1, "should not be")

    def test_skipped(self) -> None:
        self.skipTest("no time")

    def test_parts(self) -> None:
        for i in range(4):
            with self.subTest(i=i):
                self.assertEqual(i % 2, 0)


if __name__ == "__main__":
    unittest.main()
