"""Every assertion that `unittest` has, passing and failing."""

from __future__ import annotations

import sys
import unittest
from dataclasses import dataclass
from unittest import TestCase, main


@dataclass
class Point:
    x: int
    y: float


class Base(unittest.TestCase):
    def setUp(self) -> None:
        self.log: list[str] = ["base"]

    def test_from_base(self) -> None:
        """
        A test of the base.

        More about it."""
        self.assertIn("base", self.log)

    def tearDown(self) -> None:
        print("tear down", self.log)


class Derived(Base):
    maxDiff = None

    @classmethod
    def setUpClass(cls) -> None:
        print("class starts")

    @classmethod
    def tearDownClass(cls) -> None:
        print("class ends")

    def setUp(self) -> None:
        super().setUp()
        self.log.append("derived")
        self.addCleanup(print, "clean")
        self.addCleanup(self.note)

    def note(self) -> None:
        print("noted", len(self.log))

    def test_log(self) -> None:
        self.assertEqual(self.log, ["base", "derived"])


class Compared(TestCase):
    def test_almost(self) -> None:
        self.assertAlmostEqual(0.1 + 0.2, 0.3)
        self.assertAlmostEqual(1.0, 1.001, places=2)
        self.assertAlmostEqual(1, 1.001, delta=0.01)
        self.assertAlmostEqual(1.0, 1.1)

    def test_almost_delta(self) -> None:
        self.assertAlmostEqual(1.0, 1.5, delta=0.25, msg="far")

    def test_not_almost(self) -> None:
        self.assertNotAlmostEqual(1.0, 1.1)
        self.assertNotAlmostEqual(1.0, 1.00000001)

    def test_dict(self) -> None:
        self.assertEqual({"a": 1, "b": [1, 2]}, {"a": 1, "b": [1, 3]})

    def test_dict_longer(self) -> None:
        self.assertDictEqual({str(i) * 5: i for i in range(12)}, {str(i) * 5: i * (i != 7) for i in range(12)})

    def test_set(self) -> None:
        self.assertEqual({1, 2, 3}, {3, 4})

    def test_set_equal(self) -> None:
        self.assertSetEqual({"a"}, {"a", "b"}, "sets")

    def test_tuple(self) -> None:
        self.assertEqual((1, "a", 2.5), (1, "b", 2.5))

    def test_tuple_equal(self) -> None:
        self.assertTupleEqual((1, 2, 3), (1, 2))

    def test_list_equal(self) -> None:
        self.assertListEqual([1, 2, 3], [1, 5, 3])

    def test_long_list(self) -> None:
        self.assertEqual(list(range(100)), [i if i != 50 else -1 for i in range(100)])

    def test_kinds(self) -> None:
        self.assertEqual(1, 1.5)

    def test_objects(self) -> None:
        self.assertEqual(Point(1, 2.0), Point(1, 3.0))

    def test_none(self) -> None:
        value: int | None = 3 if len(sys.argv) < 100 else None
        self.assertIsNotNone(value)
        self.assertIsNone(value, "it is there")

    def test_not_none(self) -> None:
        value: str | None = "a" if len(sys.argv) > 100 else None
        self.assertIsNotNone(value)

    def test_optional_text(self) -> None:
        value: str | None = "abc" if len(sys.argv) < 100 else None
        self.assertEqual(value, "abd")

    def test_bool(self) -> None:
        self.assertEqual(len(sys.argv) > 100, True)

    def test_is(self) -> None:
        a, b = [1], [1]
        self.assertIs(a, a)
        self.assertIsNot(a, b)
        self.assertIs(a, b)

    def test_is_not(self) -> None:
        a = [1]
        self.assertIsNot(a, a)

    def test_not_equal(self) -> None:
        self.assertNotEqual(1, 2)
        self.assertNotEqual("a", "a")

    def test_in(self) -> None:
        self.assertIn(3, [1, 2])

    def test_not_in(self) -> None:
        self.assertNotIn("a", {"a": 1})

    def test_less(self) -> None:
        self.assertLess(1, 2)
        self.assertLessEqual(2, 2)
        self.assertGreater(3, 2.5)
        self.assertGreaterEqual(3, 3)
        self.assertLess(2, 1)

    def test_less_equal(self) -> None:
        self.assertLessEqual("b", "a")

    def test_greater(self) -> None:
        self.assertGreater(1, 1)

    def test_greater_equal(self) -> None:
        self.assertGreaterEqual(1, 2, "too small")

    def test_count(self) -> None:
        self.assertCountEqual([1, 2, 2], [2, 1, 2])
        self.assertCountEqual([1, 2, 2, 5], [2, 1, 3])

    def test_sequence(self) -> None:
        self.assertSequenceEqual([1, 2], (1, 2))
        self.assertSequenceEqual([1, 2], (1, 2, 3))

    def test_regex(self) -> None:
        self.assertRegex("hello", "l+")
        self.assertNotRegex("hello", "x")
        self.assertRegex("hello", "x+")

    def test_not_regex(self) -> None:
        self.assertNotRegex("hello", "l+")

    def test_starts(self) -> None:
        self.assertStartsWith("hello", "he")
        self.assertEndsWith("hello", "x")

    def test_raises_regex(self) -> None:
        with self.assertRaisesRegex(ValueError, "invalid .* int"):
            int("x")
        with self.assertRaisesRegex(ValueError, "something"):
            pass

    def test_raises_other_text(self) -> None:
        with self.assertRaisesRegex(ValueError, "something"):
            int("x")

    def test_raises_other(self) -> None:
        with self.assertRaises(KeyError):
            int("x")

    def test_raises_message(self) -> None:
        with self.assertRaises(KeyError, msg="should be"):
            pass

    def test_raises_call(self) -> None:
        self.assertRaises(ValueError, int, "x")
        self.assertRaises(ZeroDivisionError, lambda a, b: a // b, 1, 0)
        self.assertRaises(ValueError, int, "3")

    def test_fail(self) -> None:
        self.fail("on purpose")

    def test_fail_plain(self) -> None:
        self.fail()

    def test_assert(self) -> None:
        assert len(self.id_of()) == 0, "plain"

    def id_of(self) -> str:
        return "x"

    def test_multi(self) -> None:
        self.assertMultiLineEqual("a\nb\nc\n", "a\nB\nc\n")

    def test_long_text(self) -> None:
        self.assertEqual("x" * 200, "x" * 100 + "y" * 100)

    def test_sub(self) -> None:
        for name in ("a", "b"):
            with self.subTest("letters", name=name, more=[1]):
                self.assertEqual(name, "a")
        with self.subTest():
            raise KeyError("inner")
        with self.subTest("only text"):
            self.skipTest("later")


class Broken(TestCase):
    @classmethod
    def setUpClass(cls) -> None:
        raise ValueError("no class")

    def test_never(self) -> None:
        print("never")


class BrokenSetUp(TestCase):
    def setUp(self) -> None:
        self.x = int("no number")

    def test_never(self) -> None:
        """Says something."""
        print("never", self.x)


class BrokenTearDown(TestCase):
    def tearDown(self) -> None:
        raise OSError("tear down")

    def test_fine(self) -> None:
        pass

    def test_not_fine(self) -> None:
        self.fail("both")


if __name__ == "__main__":
    main()
