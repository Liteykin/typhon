"""What doesn't fit into a group of exceptions."""

both = ExceptionGroup("both", [ValueError(1), KeyboardInterrupt()])
text = ExceptionGroup("text", ["not an exception"])
message = ExceptionGroup("message")
number = ExceptionGroup(1, [ValueError()])
base = BaseExceptionGroup("base", [ValueError(1), SystemExit(2)])


def tell(group: ExceptionGroup[int]) -> None:
    for error in group.exceptions:
        print(error.errno)


try:
    print("fine")
except* (ValueError, int):
    print("never")
