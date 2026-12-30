# Later: main
# Text for mail, in which all but the plainest bytes are written as `=` and two digits.
from binascii import a2b_qp, b2a_qp
from io import BufferedIOBase

def encodestring(s: bytes | bytearray, quotetabs: bool = False, header: bool = False) -> bytes:
    return b2a_qp(s, quotetabs=quotetabs, header=header)

def decodestring(s: bytes | bytearray | str, header: bool = False) -> bytes:
    return a2b_qp(s, header=header)

def encode(input: BufferedIOBase, output: BufferedIOBase, quotetabs: bool, header: bool = False) -> None:
    output.write(b2a_qp(input.read(), quotetabs=quotetabs, header=header))

def decode(input: BufferedIOBase, output: BufferedIOBase, header: bool = False) -> None:
    output.write(a2b_qp(input.read(), header=header))
