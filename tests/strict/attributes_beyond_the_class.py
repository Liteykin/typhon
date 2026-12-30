"""Nobody can prove that an object got a name which only the running program knows."""

import sys


class Settings:
    def __init__(self, **values: int) -> None:
        for name, value in values.items():
            setattr(self, name, value)


settings = Settings(width=len(sys.argv))
print(settings.width)
try:
    print(settings.height)
except AttributeError:
    print("none")
if hasattr(settings, "width"):
    print(settings.__dict__["width"])
