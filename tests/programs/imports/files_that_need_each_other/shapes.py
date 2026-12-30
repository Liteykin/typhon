import tools

UNIT = 7
print("shapes run")


class Shape:
    def __init__(self, size: int) -> None:
        self.size = size

    def bigger(self) -> "Shape":
        return tools.make(self.size * 2)
