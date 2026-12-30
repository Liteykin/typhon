"""`except*` with an exception that belongs to a module."""

import json


def read(texts: list[str]) -> list[int]:
    found: list[int] = []
    errors: list[Exception] = []
    for text in texts:
        try:
            found.append(int(json.loads(text)))
        except (ValueError, TypeError) as error:
            errors.append(error)
    if errors:
        raise ExceptionGroup("some can't be read", errors)
    return found


for texts in [["1", "2"], ["{", "null"], ["1", "}"]]:
    try:
        print(read(texts))
    except* json.JSONDecodeError as group:
        print("no JSON:", len(group.exceptions))
    except* TypeError as group:
        print("no number:", len(group.exceptions))
