"""Methods without types that replace one that can return something, and never do that."""


class Base:
    def ends(self, line: str) -> bool | None:
        return line == "end"

    def text(self) -> str | None:
        return "base"


class Quiet(Base):
    def ends(self, line):
        print("got", line)

    def text(self):
        pass


class Early(Base):
    def ends(self, line):
        if line == "end":
            return
        print("goes on")

    def text(self):
        return "early"


for value in (Base(), Quiet(), Early()):
    print(value.ends("end"), value.ends("x"), value.text())
