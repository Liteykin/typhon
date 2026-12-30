"""`stacklevel` in a method that a class below replaces."""

import warnings


class Base:
    def old(self) -> None:
        warnings.warn("old", DeprecationWarning, stacklevel=2)

    def new(self) -> None:
        print("new")


class Below(Base):
    def old(self) -> None:
        print("other")

    def new(self) -> None:
        warnings.warn("new", stacklevel=2)


Below().old()
Below().new()
