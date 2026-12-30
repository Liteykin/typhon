"""Functions with `*args` and `**kwargs`, with and without a decorator."""


def logged(func):
    def wrapper(*args, **kwargs):
        print("call")
        return func(*args, **kwargs)

    return wrapper


@logged
def greet(name, *more, mark="!"):
    return name + ",".join(more) + mark


@logged
def add(a, *rest, **options):
    return a + sum(rest) + len(options)


print(greet("a", "b", "c"), greet("a", mark="?"), add(1, 2, 3, x=4))


def names(*parts, sep="-", **more):
    more["added"] = "yes"
    return sep.join(parts) + str(sorted(more.items()))


print(names("a", "b"), names("a", "b", sep="+", x="1", y="2"), names())
