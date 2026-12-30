"""`dict.fromkeys` with lists as keys, with a number, and with values of another type."""

from_lists = dict.fromkeys([[1], [2]], 0)
from_number = dict.fromkeys(5, 0)
from_other = {}.fromkeys(["a"], 1)
names = dict.fromkeys(["a"], len("ab"))
names["b"] = "c"
