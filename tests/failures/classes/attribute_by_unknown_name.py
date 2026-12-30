"""`getattr` with a name from the run time that nothing has."""

import sys


class Settings:
    def __init__(self) -> None:
        self.width = 80
        self.title = "none"


settings = Settings()
for name in ["width", "title", "zzz" * len(sys.argv)]:
    print(name, getattr(settings, name))
