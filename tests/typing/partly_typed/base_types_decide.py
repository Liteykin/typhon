"""Methods without types get those of the method in the class above."""


class Rule:
    def apply(self, rest: list[int], taken: list[str] | None = None) -> tuple[bool, list[int], list[str]]:
        raise NotImplementedError

    def parts(self, *types: type[Rule]) -> list[Rule]:
        raise NotImplementedError

    def named(self, **types: int) -> int:
        return 1


class First(Rule):
    def apply(self, rest, taken=None):
        taken = [] if taken is None else taken
        if rest:
            return False, rest, taken
        return True, rest[1:], taken + ["x"]

    def parts(self, *types):
        return [self] if not types or type(self) in types else []

    def named(self, **types):
        return len(types)


class Every(Rule):
    def __init__(self, *rules):
        self.rules = list(rules)

    def apply(self, rest, taken=None):
        taken = [] if taken is None else taken
        for rule in self.rules:
            done, rest, taken = rule.apply(rest, taken)
        return True, rest, taken

    def parts(self, *types):
        return sum([rule.parts(*types) for rule in self.rules], [])


print(First().apply([1, 2]), Every(First(), First()).apply([1]))
print(len(Every(First(), First()).parts(First)), len(First().parts(Every)), First().named(a=1, b=2))
