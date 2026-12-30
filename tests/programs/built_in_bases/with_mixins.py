"""Mixins before and after a built-in type."""


class LogMixin:
    def log(self, what: str) -> None:
        print("log", what, type(self).__name__)


class L(LogMixin, dict[str, int]):
    def put(self, key: str, value: int) -> None:
        self.log(key)
        self[key] = value


class M(dict[str, int], LogMixin):
    pass


x = L()
x.put("a", 1)
print(x, len(x))
m = M(b=2)
m.log("m")
print(m)
