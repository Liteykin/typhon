import functools


def logged(func):
    @functools.wraps(func)
    def wrapper(*args, **kwargs):
        print("->", func.__name__)
        return func(*args, **kwargs)

    return wrapper
