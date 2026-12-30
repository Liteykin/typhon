"""Views of the bytes in a `BytesIO`, which may change its size once they are gone."""

import bz2
import io
import os
import tempfile

data = io.BytesIO(b"abcdef")
print(data.getbuffer().nbytes, bytes(data.getbuffer()[2:4]))
data.write(b"AB")
with data.getbuffer() as view:
    view[2] = 67
    print(bytes(view), data.read(2), data.tell())
data.truncate(3)
data.write(b"more")
print(data.getvalue())
other = data.getbuffer()
print(other.tolist())
other.release()
data.write(b"!")
print(data.getvalue(), len(data.getbuffer()))
data.close()
print(data.closed)


def mode_of(file: io.TextIOWrapper) -> str:
    try:
        return file.mode
    except AttributeError as error:
        return str(error)


wrapped = io.TextIOWrapper(io.BytesIO(b"some\ntext\n"))
print(mode_of(wrapped), hasattr(wrapped, "mode"), getattr(wrapped, "mode", "none"), wrapped.read())
print(wrapped)
folder = tempfile.mkdtemp()
path = os.path.join(folder, "file")
with open(path, "w+", encoding="utf-8") as file:
    print(mode_of(file), hasattr(file, "mode"), repr(file).endswith("mode='w+' encoding='utf-8'>"))
    print(file.readable(), file.writable())
with bz2.open(path, "wt") as packed:
    print(hasattr(packed, "mode"))
os.remove(path)
os.rmdir(folder)
