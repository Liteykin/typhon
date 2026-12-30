"""Finds the best ways across a map with hills, forests, lakes and roads, once with Dijkstra and once with A*."""

import heapq
from collections.abc import Callable
from dataclasses import dataclass


@dataclass(frozen=True)
class Terrain:
    sign: str
    cost: int


ROAD, MEADOW, FOREST, HILL = Terrain("=", 1), Terrain(".", 2), Terrain("f", 5), Terrain("^", 9)
LAKE = Terrain("~", 0)


class Random:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def below(self, limit: int) -> int:
        self.state = (self.state * 1_103_515_245 + 12_345) % 2**31
        return (self.state >> 8) % limit


@dataclass
class Route:
    cost: int
    places: list[int]
    visited: int


class Map:
    """Places are numbered row by row. A lake can't be crossed."""

    def __init__(self, width: int, height: int, random: Random) -> None:
        self.width = width
        self.height = height
        self.terrain = [MEADOW] * (width * height)
        for terrain, count, size in ((FOREST, 60, 30), (HILL, 50, 22), (LAKE, 45, 25)):
            for _ in range(count):
                self.add_patch(terrain, random.below(width), random.below(height), random.below(size) + 4)
        for _ in range(6):
            self.add_road(random.below(height), random)

    def add_patch(self, terrain: Terrain, x: int, y: int, radius: int) -> None:
        for row in range(max(y - radius, 0), min(y + radius + 1, self.height)):
            for column in range(max(x - radius, 0), min(x + radius + 1, self.width)):
                if (column - x) ** 2 + 2 * (row - y) ** 2 <= radius * radius:
                    self.terrain[row * self.width + column] = terrain

    def add_road(self, row: int, random: Random) -> None:
        """A road from the west to the east, which only a bridge or a tunnel takes through lakes and hills."""
        for column in range(self.width):
            self.terrain[row * self.width + column] = ROAD
            turn = random.below(7) - 3
            if abs(turn) == 3 and 0 <= row + turn // 3 < self.height:
                row += turn // 3
                self.terrain[row * self.width + column] = ROAD

    def neighbours(self, place: int) -> list[int]:
        row, column = divmod(place, self.width)
        around: list[int] = []
        if row > 0:
            around.append(place - self.width)
        if column > 0:
            around.append(place - 1)
        if column + 1 < self.width:
            around.append(place + 1)
        if row + 1 < self.height:
            around.append(place + self.width)
        return [other for other in around if self.terrain[other] is not LAKE]

    def distance(self, place: int, other: int) -> int:
        row, column = divmod(place, self.width)
        other_row, other_column = divmod(other, self.width)
        return abs(row - other_row) + abs(column - other_column)

    def find(self, start: int, goal: int, estimate: Callable[[int], int]) -> Route | None:
        """The cheapest way, where `estimate` says how much the rest costs at least."""
        costs: list[int | None] = [None] * len(self.terrain)
        origins = [start] * len(self.terrain)
        done = [False] * len(self.terrain)
        costs[start] = 0
        visited = 0
        waiting = [(estimate(start), 0, start)]
        while waiting:
            _, cost, place = heapq.heappop(waiting)
            if done[place]:
                continue
            done[place] = True
            visited += 1
            if place == goal:
                return Route(cost, trace(origins, place), visited)
            for other in self.neighbours(place):
                total = cost + self.terrain[other].cost
                known = costs[other]
                if known is None or total < known:
                    costs[other] = total
                    origins[other] = place
                    heapq.heappush(waiting, (total + estimate(other), total, other))
        return None

    def draw(self, route: Route, block_width: int, block_height: int) -> str:
        """The map with one sign for each block of places, and with the route in it."""
        blocks = {(place // self.width // block_height, place % self.width // block_width) for place in route.places}
        lines: list[str] = []
        for row in range(self.height // block_height):
            start = (row * block_height + block_height // 2) * self.width + block_width // 2
            signs = [self.terrain[start + i * block_width].sign for i in range(self.width // block_width)]
            lines.append("".join(["*" if (row, i) in blocks else sign for i, sign in enumerate(signs)]))
        return "\n".join(lines)


def trace(origins: list[int], place: int) -> list[int]:
    places = [place]
    while origins[place] != place:
        place = origins[place]
        places.append(place)
    return places[::-1]


def main() -> None:
    random = Random(12)
    land = Map(420, 180, random)
    longest: Route | None = None
    routes, unreachable, cost, plain, guided = 0, 0, 0, 0, 0
    while routes < 80:
        start, goal = random.below(len(land.terrain)), random.below(len(land.terrain))
        if land.terrain[start] is LAKE or land.terrain[goal] is LAKE:
            continue
        slow = land.find(start, goal, lambda place: 0)
        fast = land.find(start, goal, lambda place: land.distance(place, goal))
        if slow is None or fast is None:
            unreachable += 1
            continue
        if slow.cost != fast.cost:
            raise RuntimeError(f"{slow.cost} and {fast.cost} from {start} to {goal}")
        routes += 1
        cost += fast.cost
        plain += slow.visited
        guided += fast.visited
        if longest is None or fast.cost > longest.cost:
            longest = fast
    print(f"{routes} routes for {cost}, {unreachable} impossible, {plain} places visited or {guided} with A*")
    if longest is not None:
        print(f"the longest has {len(longest.places)} places and costs {longest.cost}")
        print(land.draw(longest, 6, 9))


main()
