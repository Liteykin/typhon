import types
from types import ModuleType


def is_function(value: object) -> bool:
    return isinstance(value, types.FunctionType)


print(is_function(print), types.new_class("Name"))
