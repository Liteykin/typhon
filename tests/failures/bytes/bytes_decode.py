"""`decode("ascii")` of a byte beyond ASCII."""


class Reader:
    def __init__(self, data: bytes) -> None:
        self.data = data

    def text(self, codec: str) -> str:
        return self.data.decode(codec)


def read(reader: Reader) -> str:
    return reader.text("ascii")


codes = [104, 233]
print(read(Reader(bytes(codes))))
