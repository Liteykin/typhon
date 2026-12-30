"""Several pickles by one `Pickler`, which writes nothing twice, and one `Unpickler` that knows that."""
import io
import pickle
from dataclasses import dataclass
from pickle import Pickler, Unpickler, UnpicklingError


@dataclass
class Point:
    name: str
    place: tuple[int, int]


data = b"some bytes"
for protocol in (2, 3, 4, 5):
    file = io.BytesIO()
    pickler = Pickler(file, protocol)
    starts: list[int] = []
    for number in range(4):
        starts.append(file.tell())
        pickler.dump(Point(f"point {number}", (number, number * number)))
    pickler.dump({"name": data, "other": data})
    pickler.dump({"name": data, "third": b""})
    print(starts, len(file.getvalue()), file.getvalue()[starts[1]:starts[2]])
    file.seek(0)
    unpickler = Unpickler(file)
    for start in starts:
        point: Point = unpickler.load()
        print(point, file.tell(), end=" ")
    found: dict[str, bytes] = unpickler.load()
    print(found)
    found = unpickler.load()
    print(found)
    try:
        found = unpickler.load()
    except EOFError as error:
        print(error)

# The same object is only there once, until the memory is empty.
file = io.BytesIO()
pickler = Pickler(file)
values = [1, 2]
pickler.dump(values)
values.append(3)
pickler.dump(values)
pickler.dump([values, values])
print(file.getvalue())
size = file.tell()
pickler.clear_memo()
pickler.dump(values)
print(file.getvalue()[size:])
del pickler

# Without the pickles before it, one can't be read.
file = io.BytesIO()
pickler = Pickler(file, protocol=4)
pickler.dump(["a longer text", "another", "the last one"])
size = file.tell()
pickler.dump("the last one")
file.seek(size)
try:
    print(pickle.load(file))
except UnpicklingError as error:
    print(error)
file.seek(size)
fresh = Unpickler(file)
try:
    print(fresh.load())
except UnpicklingError as error:
    print(error)

# Each has its own memory, also when others go away before it.
files = [io.BytesIO() for _ in range(3)]
picklers = [Pickler(file) for file in files]
for word in ("first word", "second word", "first word"):
    for each in picklers:
        each.dump([word])
    picklers.append(Pickler(files[0]))
    del picklers[0]
print([len(file.getvalue()) for file in files])

for wrong in (6, 99):
    try:
        Pickler(file, wrong)
    except ValueError as error:
        print(error)
print(pickle.MARK, pickle.STOP, pickle.PROTO, pickle.MEMOIZE, pickle.TRUE, pickle.LONG_BINGET)
