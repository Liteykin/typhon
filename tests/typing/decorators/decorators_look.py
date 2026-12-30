"""A decorator that prints the arguments it passes on."""


def seen(func):
    def wrapper(*args, **kwargs):
        print(func.__name__, args)
        return func(*args, **kwargs)

    return wrapper


@seen
def area(w, h):
    return w * h


@seen
def title(text):
    return text.title()


print(area(2, 3), area(2, h=4), title("abc"))
