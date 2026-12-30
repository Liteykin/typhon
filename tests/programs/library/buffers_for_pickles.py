"""`pickle.PickleBuffer`: bytes that somebody can send next to a pickle."""
from pickle import PickleBuffer

data = bytearray(b"some bytes")
buffer = PickleBuffer(data)
raw = buffer.raw()
raw[0] = ord("S")
print(bytes(raw), data, raw.format, raw.itemsize, raw.shape, raw.readonly, PickleBuffer(b"abc").raw().readonly)
numbers = memoryview(bytearray(range(16))).cast("i")
print(PickleBuffer(numbers).raw().shape, bytes(PickleBuffer(numbers[1:3]).raw()))
try:
    PickleBuffer(numbers[::2]).raw()
except BufferError as error:
    print(error)
raw.release()
buffer.release()
buffer.release()
data.append(33)
try:
    buffer.raw()
except ValueError as error:
    print(error, data)
