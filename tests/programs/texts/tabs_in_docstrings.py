"""Docstrings whose lines start with tabs, and a class that says that it has none."""


def show() -> None:
	"""Text.

	With	tabs.
	  And	more	tabs.
	"""


class Block:
	"""One.

    	Two	three.
	"""


class Silent:
    __doc__: str | None = None


print(show.__doc__)
print(Block.__doc__)
print(Silent.__doc__)
