import sys

print("noisy starts", __name__)
count = len(sys.argv)


class Thing:
    def __init__(self, size: int) -> None:
        self.size = size


def grow(by: int) -> int:
    global count
    count += by
    return count
