"""An attribute that nobody gave to an object, although it could have any."""

import sys


class Settings:
    def __init__(self, **values: int) -> None:
        for name, value in values.items():
            setattr(self, name, value)


settings = Settings(width=len(sys.argv))
print(settings.width)
print(settings.zzz)
