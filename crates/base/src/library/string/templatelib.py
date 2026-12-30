from typing import Any, Iterator, Literal, final

@final
class Interpolation:
    __match_args__ = ("value", "expression", "conversion", "format_spec")

    def __init__(self, value: Any, expression: str = "", conversion: Literal["a", "r", "s"] | None = None,
                 format_spec: str = "") -> None:
        if conversion not in ("a", "r", "s", None):
            raise ValueError("Interpolation() argument 'conversion' must be one of 's', 'a' or 'r'")
        self._value: Any = value
        self._expression = expression
        self._conversion: Literal["a", "r", "s"] | None = conversion
        self._format_spec = format_spec

    @property
    def value(self) -> Any:
        return self._value

    @property
    def expression(self) -> str:
        return self._expression

    @property
    def conversion(self) -> Literal["a", "r", "s"] | None:
        return self._conversion

    @property
    def format_spec(self) -> str:
        return self._format_spec

    def __repr__(self) -> str:
        return f"Interpolation({self._value!r}, {self._expression!r}, {self._conversion!r}, {self._format_spec!r})"

@final
class Template:
    def __init__(self, *args: str | Interpolation) -> None:
        strings: list[str] = []
        interpolations: list[Interpolation] = []
        text = ""
        for arg in args:
            if isinstance(arg, str):
                text += arg
            else:
                strings.append(text)
                interpolations.append(arg)
                text = ""
        strings.append(text)
        self._strings = tuple(strings)
        self._interpolations = tuple(interpolations)

    @property
    def strings(self) -> tuple[str, ...]:
        return self._strings

    @property
    def interpolations(self) -> tuple[Interpolation, ...]:
        return self._interpolations

    @property
    def values(self) -> tuple[Any, ...]:
        return tuple([part.value for part in self._interpolations])

    def __iter__(self) -> Iterator[str | Interpolation]:
        for place, text in enumerate(self._strings):
            if text:
                yield text
            if place < len(self._interpolations):
                yield self._interpolations[place]

    def __add__(self, other: Template, /) -> Template:
        parts: list[str | Interpolation] = [*self, *other]
        return Template(*parts)

    def __repr__(self) -> str:
        return f"Template(strings={self._strings!r}, interpolations={self._interpolations!r})"

def convert[T](obj: T, /, conversion: Literal["a", "r", "s"] | None) -> T | str:
    match conversion:
        case "s":
            return str(obj)
        case "r":
            return repr(obj)
        case "a":
            return ascii(obj)
        case None:
            return obj
        case _:
            raise ValueError(f"invalid conversion specifier: {conversion}")
