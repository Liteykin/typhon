def pack(format: str, value: int) -> str:
    return f"{value} as {format}"


class Struct:
    def __init__(self, format: str) -> None:
        self.size = len(format)
