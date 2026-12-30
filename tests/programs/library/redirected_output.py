"""`sys.stdout` with another file, for the program and for the library."""

import calendar, io, sys


def quiet() -> str:
    old = sys.stdout
    new = io.StringIO()
    sys.stdout = new
    print("quiet", 1, sep="-")
    calendar.prmonth(2024, 2)
    sys.stdout = old
    return new.getvalue()


print(repr(quiet()))


class Tee(io.StringIO):
    def write(self, text: str) -> int:
        sys.__stdout__.write(f"[{text}]")
        return super().write(text)


sys.stdout = Tee()
print("tee", 2)
sys.stdout = sys.__stdout__
print("end")
