"""A class that reaches the one inside of it through its objects."""


class Named:
    class Label:
        text = "label"

    class Failure(Exception):
        pass

    def label(self) -> str:
        try:
            raise self.Failure("no")
        except self.Failure as error:
            return f"{self.Label.text} {error!r}"

    def shadowed(self) -> list[str]:
        return [self.Label.text for _ in range(2)]


class Other(Named):
    def label(this) -> str:
        return this.Label.text.upper() + super().label()
