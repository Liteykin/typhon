"""Modules that only a method needs, and a built-in function under another name."""

from builtins import len as size


class Report:
    def show(self) -> None:
        import json

        print(json.dumps({"ready": True}))


Report().show()

print(size("abc"))
