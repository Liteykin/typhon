"""`except*` with classes of modules, alone and among others."""

import json

try:
    raise ExceptionGroup("several", [json.JSONDecodeError("a", "b", 0), KeyError("k"), ValueError("v")])
except* json.JSONDecodeError as group:
    print(1, group.exceptions)
except* (json.JSONDecodeError, KeyError) as group:
    print(2, group.exceptions)
except* ValueError as group:
    print(3, group.exceptions)
