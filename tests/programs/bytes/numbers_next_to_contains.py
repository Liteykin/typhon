"""Numbers from bytes in a program with an exception and a `__contains__` of its own."""


class WrongSize(ValueError):
    pass


def number(data: bytes) -> int:
    if len(data) > 4:
        raise WrongSize(data.hex())
    return int.from_bytes(data, "big")


class Network:
    def __init__(self, first: int, size: int) -> None:
        self.first = first
        self.size = size

    def __contains__(self, address: bytes) -> bool:
        return self.first <= number(address) < self.first + self.size


network = Network(0x0A000000, 256)
print(b"\n\0\0\5" in network, b"\n\0\1\5" in network, network.first.to_bytes(4, "little"))
try:
    print(b"12345" in network)
except WrongSize as error:
    print(error)
