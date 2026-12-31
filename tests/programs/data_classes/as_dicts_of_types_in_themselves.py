"""`asdict` and `astuple` of a data class with a type that contains itself."""

from dataclasses import asdict, astuple, dataclass

type Tree = int | list[Tree]
type Chain = tuple[int, Chain] | None
type Json = str | float | dict[str, Json] | list[Json]


@dataclass
class All:
    tree: Tree
    chain: Chain
    json: Json


one = All([1, [2, 3]], (1, (2, None)), {"a": [1.5, "b"], "c": {}})
print(asdict(one))
print(astuple(one))
