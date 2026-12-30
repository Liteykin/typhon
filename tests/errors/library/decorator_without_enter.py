from contextlib import ContextDecorator


class Track(ContextDecorator):
    def leave(self) -> None:
        print("left")


@Track()
def work() -> None:
    print("work")


work()
