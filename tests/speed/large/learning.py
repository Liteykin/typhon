"""A small neural network that learns the shape of a ring, with values that know how they were computed."""

import math


class Value:
    """A number, and how much it changes with each of the values that it was made from."""

    def __init__(self, data: float, sources: tuple[tuple[Value, float], ...] = ()) -> None:
        self.data = data
        self.sources = sources
        self.slope = 0.0

    def __add__(self, other: Value) -> Value:
        return Value(self.data + other.data, ((self, 1.0), (other, 1.0)))

    def __sub__(self, other: Value) -> Value:
        return Value(self.data - other.data, ((self, 1.0), (other, -1.0)))

    def __mul__(self, other: Value) -> Value:
        return Value(self.data * other.data, ((self, other.data), (other, self.data)))

    def tanh(self) -> Value:
        result = math.tanh(self.data)
        return Value(result, ((self, 1.0 - result * result),))

    def spread(self) -> int:
        """Finds the slope of all values behind this one, which is how much each of them changes it."""
        order: list[Value] = []
        seen: set[Value] = set()

        def visit(value: Value) -> None:
            seen.add(value)
            for source, _ in value.sources:
                if source not in seen:
                    visit(source)
            order.append(value)

        visit(self)
        self.slope = 1.0
        for value in reversed(order):
            for source, slope in value.sources:
                source.slope += slope * value.slope
        return len(order)


class Random:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def between(self, low: float, high: float) -> float:
        self.state = (self.state * 1_103_515_245 + 12_345) % 2**31
        return low + (high - low) * self.state / 2**31


class Neuron:
    def __init__(self, inputs: int, random: Random) -> None:
        self.weights = [Value(random.between(-1.0, 1.0)) for _ in range(inputs)]
        self.bias = Value(random.between(-1.0, 1.0))

    def output(self, inputs: list[Value]) -> Value:
        total = self.bias
        for weight, value in zip(self.weights, inputs):
            total = total + weight * value
        return total.tanh()


class Network:
    def __init__(self, sizes: list[int], random: Random) -> None:
        self.layers = [[Neuron(inputs, random) for _ in range(size)] for inputs, size in zip(sizes, sizes[1:])]

    def output(self, x: float, y: float) -> Value:
        values = [Value(x), Value(y)]
        for layer in self.layers:
            values = [neuron.output(values) for neuron in layer]
        return values[0]

    def parameters(self) -> list[Value]:
        return [value for layer in self.layers for neuron in layer for value in [*neuron.weights, neuron.bias]]


def main() -> None:
    random = Random(3)
    points = [(random.between(-1.5, 1.5), random.between(-1.5, 1.5)) for _ in range(80)]
    samples = [(x, y, Value(1.0 if 0.4 < x * x + y * y < 1.4 else -1.0)) for x, y in points]
    network = Network([2, 10, 8, 1], random)
    parameters = network.parameters()
    print(f"{len(parameters)} parameters")
    for epoch in range(1, 201):
        loss = 0.0
        right = 0
        size = 0
        for x, y, wanted in samples:
            output = network.output(x, y)
            error = output - wanted
            square = error * error
            size += square.spread()
            for parameter in parameters:
                parameter.data -= 0.01 * parameter.slope
                parameter.slope = 0.0
            loss += square.data
            right += output.data * wanted.data > 0.0
        if epoch % 40 == 0:
            print(f"after {epoch}: {size} values, loss {loss:.6f}, {right} of {len(samples)} right")
    for row in range(-7, 8):
        print("".join(["#" if network.output(column / 10, row / 5).data > 0.0 else "." for column in range(-15, 16)]))


main()
