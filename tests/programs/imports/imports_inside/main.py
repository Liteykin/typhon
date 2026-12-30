"""Files that are imported in the main part, and by functions."""
import sys

import config


def work(size: int) -> None:
    if size > 1:
        from shapes import Point, area

        print(Point(size), area(2.0))
    else:
        import shapes

        print(shapes.SIZE, shapes.Pair(1), shapes.NAMES, shapes.Plain().grow(), shapes.LOW, shapes.SAME)


def show() -> None:
    from report import render

    print(render(), config.SIZE)


print("before")
if __name__ == "__main__":
    import noisy
    from noisy import Thing, grow

    class Own(Thing):
        def show(self) -> str:
            return f"own {self.size}"

    def colors() -> None:
        from colors import Color, Level

        print([color.show() for color in Color], Color.BLUE.value, list(Level), Level(2), Color["RED"])

    thing = Own(len(sys.argv))
    print(thing.show(), noisy.count, grow(2), noisy.count)
    for i in range(2):
        import noisy

        print(i, noisy.count)
    for size in (1, 2, 1):
        work(size)
    show()
    colors()
else:
    print("never")
