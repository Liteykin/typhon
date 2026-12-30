# Later: DEBUG_COLLECTABLE DEBUG_LEAK DEBUG_SAVEALL DEBUG_STATS DEBUG_UNCOLLECTABLE callbacks get_count get_objects get_referents get_referrers get_stats is_finalized is_tracked set_debug
# Objects are freed as soon as nobody has them. Only cycles have to be looked for.
def Collect() -> None: ...
def RefuseLater(allowed: bool, text: str) -> None: ...

garbage: list[object] = []

_is_enabled = True
_threshold = (2000, 10, 10)

def enable() -> None:
    global _is_enabled
    _is_enabled = True

def disable() -> None:
    global _is_enabled
    _is_enabled = False

def isenabled() -> bool:
    return _is_enabled

def collect(generation: int = 2, _place: str = __place__) -> int:
    if not 0 <= generation <= 2:
        raise ValueError("invalid generation")
    RefuseLater(_place.split("\0")[3] != "1", "the number of objects that `gc.collect` finds is not supported yet")
    Collect()
    return 0

def freeze() -> None:
    pass

def unfreeze() -> None:
    pass

def get_freeze_count() -> int:
    return 0

def get_debug() -> int:
    return 0

def get_threshold() -> tuple[int, int, int]:
    return _threshold

def set_threshold(threshold0: int, threshold1: int | None = None, threshold2: int | None = None, /) -> None:
    global _threshold
    first, second, third = _threshold
    _threshold = (threshold0, second if threshold1 is None else threshold1, third if threshold2 is None else threshold2)
