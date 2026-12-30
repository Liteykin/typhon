"""A traceback leaves something out of a group that is too wide or too deep."""


def deep(level: int) -> ExceptionGroup:
    inside: Exception = deep(level - 1) if level else KeyError("end")
    return ExceptionGroup(f"level {level}", [inside])


wide = ExceptionGroup("wide", [ValueError(number) for number in range(18)])
raise ExceptionGroup("both", [wide, deep(12), ExceptionGroup("just too wide", [OSError() for _ in range(16)])])
