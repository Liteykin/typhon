"""The loop writes numbers to objects and lists, and one of its divisions is by zero. The program
has printed what came before, and says which line it was, but nothing of what comes after.
"""


class Point:
    def __init__(self, x: float) -> None:
        self.x = x
        self.pull = 0.0


def attract(points: list[Point]) -> None:
    for i in range(len(points)):
        for j in range(i):
            far = points[i].x - points[j].x
            points[i].pull += (
                1.0 / far
            )
            points[j].pull -= far


def show(points: list[Point]) -> None:
    print(*(f"{p.pull:.3f}" for p in points))


points = [Point(1.0), Point(2.0), Point(4.0), Point(7.0), Point(9.0), Point(12.0)]
for step in range(5):
    print("step", step)
    attract(points)
    show(points)
    points[3].x -= 1.0
