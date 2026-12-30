"""A dictionary with its own `items` isn't written as JSON."""

import json


class Table(dict[str, int]):
    def items(self) -> list[tuple[str, int]]:
        return []


print(json.dumps(Table()))
