"""An event bus: callbacks kept in lists, closures over counters, decorators."""


class EventBus:
    def __init__(self):
        self.handlers = {}
        self.history = []

    def on(self, name, handler):
        self.handlers.setdefault(name, []).append(handler)
        return handler

    def emit(self, name, value):
        self.history.append((name, value))
        results = []
        for handler in self.handlers.get(name, []):
            results.append(handler(value))
        return results


def make_counter(start=0):
    count = start

    def increment(by=1):
        nonlocal count
        count += by
        return count

    return increment


def logged(function):
    def wrapper(value):
        print(f"calling with {value}")
        result = function(value)
        print(f"got {result}")
        return result

    return wrapper


def compose(*functions):
    def run(value):
        for function in functions:
            value = function(value)
        return value

    return run


@logged
def double(value):
    return value * 2


def square(value):
    return value * value


def apply_twice(function, value):
    return function(function(value))


bus = EventBus()
total = make_counter(10)
bus.on("number", double)
bus.on("number", square)
bus.on("number", lambda n: total(n))
print(bus.emit("number", 5), bus.emit("number", 7), bus.emit("other", 1))
print(total(), total(5))
print(compose(square, double, lambda v: v + 1)(3))
print(apply_twice(square, 3), apply_twice(lambda s: s + "!", "hey"))
print(bus.history)
