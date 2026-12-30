"""What an `OSError` knows."""

import errno
import os


def attempt(what: int) -> None:
    try:
        if what < 8:
            path = ["nope", "it's", "say \"it's\"", "a\nb\t\\\x01é\u200b", "", "/", "a\\nb", "\U0001f600\ue000"][what]
            print(open(path))
        elif what == 8:
            os.rename("a b", "b'c")
        elif what == 9:
            raise OSError("no")
        elif what == 10:
            raise OSError
        elif what == 11:
            raise TimeoutError("[Errno 5] x: 'y'")
        elif what == 12:
            raise OSError(5)
        elif what == 13:
            os.mkdir("a\nb/c'")
        elif what == 14:
            raise ConnectionError("a, 'b'")
    except OSError as error:
        print(what, error.errno, error.strerror, repr(error.filename), error, repr(error))
        if error.errno == errno.ENOENT:
            print("not there")


for what in range(15):
    attempt(what)


class Busy(OSError):
    pass


try:
    raise Busy("now")
except OSError as error:
    print(error.errno, error.filename, error)
try:
    os.listdir("nothing here")
except FileNotFoundError as error:
    print(error.filename, error.errno, error.strerror)
