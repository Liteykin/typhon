# Later: pickle constructor add_extension
# Functions and numbers that pickles use for classes. A program only has those that are built in.
def remove_extension(module: str, name: str, code: int) -> None:
    raise ValueError(f"key {(module, name)} is not registered with code {code}")

def clear_extension_cache() -> None:
    pass
