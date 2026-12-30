"""What can't stand for several types after a `*`."""


class Row[*Ts]:
    def __init__(self, *values: *Ts) -> None:
        self.values = values


many: Row[int, *tuple[str, ...]] = Row(1, "a")
listed: Row[*list[int]] = Row(1)
clear: Row[*tuple[int, str]] = Row(1, "b")
missing: Row[*Missing] = Row(1)
