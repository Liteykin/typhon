# Which words Python has for itself.
kwlist: list[str] = [
    "False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del",
    "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal",
    "not", "or", "pass", "raise", "return", "try", "while", "with", "yield",
]
softkwlist: list[str] = ["_", "case", "lazy", "match", "type"]
_hard: set[str] = set(kwlist)
_soft: set[str] = set(softkwlist)

def iskeyword(word: str, /) -> bool:
    return word in _hard

def issoftkeyword(word: str, /) -> bool:
    return word in _soft
