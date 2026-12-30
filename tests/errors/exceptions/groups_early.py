"""What stops the compiler before it looks at types."""


class Listed(ExceptionGroup):
    def __init__(self, *parts: object) -> None:
        super().__init__("a", [ValueError(1)])


try:
    print(Listed("a", [ValueError(1)]))
except* BaseExceptionGroup:
    print("never")
