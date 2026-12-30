"""Classes with own methods for attributes, which get something that they don't take."""


class Log:
    def __setattr__(self, name: str, value: int) -> None:
        print(name, value)

    def __getattr__(self, name: str) -> int:
        return 1


class Gone:
    def __init__(self) -> None:
        self.x = 1
        del self.y
        self.go(1)

    def __getattr__(self, name: str) -> int:
        return len(name)

    def __delattr__(self, name: str) -> None:
        print("del", name)


log = Log()
log.x = "a"
log.x += 1
gone = Gone()
del gone.x
print(gone.x, gone.other)
