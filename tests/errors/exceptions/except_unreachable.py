"""An `except` whose exceptions another one above it has already caught."""


class Missing(LookupError):
    pass


def find(names: dict[str, int], name: str) -> int:
    try:
        return names[name]
    except LookupError:
        return 0
    except KeyError:
        return 1


def read(text: str) -> int:
    try:
        return int(text)
    except (ValueError, Missing) as e:
        print(e)
    except (Missing, UnicodeError):
        print("missing")
    except KeyError:
        print("key")
    except KeyError:
        print("again")
    return 0


print(find({}, "a"), read("b"))
