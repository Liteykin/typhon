"""Functions that take any arguments with names."""


def make_tag(name, *parts, **attributes):
    text = "".join(f' {key}="{value}"' for key, value in attributes.items())
    return f"<{name}{text}>{''.join(parts)}</{name}>"


def total(**amounts):
    return sum(amounts.values())


def options(verbose=False, **extra):
    if "depth" in extra:
        return extra["depth"]
    return 1 if verbose else 0


def passes(**rest):
    return total(**rest) * 2


class Record:
    def __init__(self, title, **fields):
        self.title = title
        self.fields = fields

    def lines(self):
        return [self.title] + [f"{key}: {value}" for key, value in sorted(self.fields.items())]


print(make_tag("a", "text", "more", href="x.html", rel="next"))
print(total(rent=700, food=250), passes(one=1, two=2))
print(options(), options(True), options(depth=4))
print("\n".join(Record("Person", name="Ada", city="London").lines()))
