"""The text in a method is never closed, and neither are the classes around it."""


class Outer:
    class Inner:
        def show(self) -> None:
            print("open
