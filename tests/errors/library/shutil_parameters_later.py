"""A parameter of `shutil` that isn't there yet, and the one to use instead."""
import shutil


def show(function: object, path: str, error: object) -> None:
    print(path)


shutil.rmtree("folder", onerror=show)
