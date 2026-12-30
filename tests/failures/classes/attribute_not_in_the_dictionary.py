"""The dictionary of an object has no value of its class."""

import sys


class Settings:
    width = 80


settings = Settings()
print(settings.width)
print(settings.__dict__["width"[: 4 + len(sys.argv)]])
