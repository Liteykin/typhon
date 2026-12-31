"""A text with a value in it is never closed, and neither are the classes around it."""


class Outer:
    class Inner:
        name = f"a{1}
