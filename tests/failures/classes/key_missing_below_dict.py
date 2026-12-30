"""A key that isn't there, in a class below `dict`."""


class Settings(dict[str, int]):
    def need(self, name: str) -> int:
        return self[name]


s = Settings(width=3)
print(s.need("width"))
print(s.need("height"))
