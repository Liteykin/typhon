"""Reads the log of a web server, and collects what was asked for, how long it took and what went wrong."""

from collections import Counter, defaultdict
from dataclasses import dataclass, field

STATUS_NAMES = {2: "fine", 3: "moved", 4: "refused", 5: "failed"}
PAUSE = 30 * 60


@dataclass(slots=True)
class Entry:
    time: int
    client: str
    method: str
    path: str
    query: dict[str, str]
    status: int
    size: int
    duration: float
    browser: str


@dataclass
class Route:
    """All requests that differ only in the numbers of their path."""

    durations: list[float] = field(default_factory=list)
    size: int = 0
    failures: int = 0


@dataclass
class Statistics:
    routes: defaultdict[str, Route] = field(default_factory=lambda: defaultdict(Route))
    hours: list[int] = field(default_factory=lambda: [0] * 24)
    statuses: Counter[str] = field(default_factory=Counter)
    browsers: Counter[str] = field(default_factory=Counter)
    searches: Counter[str] = field(default_factory=Counter)
    problems: Counter[str] = field(default_factory=Counter)
    visits: Counter[str] = field(default_factory=Counter)
    last_seen: dict[str, int] = field(default_factory=dict)

    def add(self, entry: Entry) -> None:
        route = self.routes[f"{entry.method} {pattern(entry.path)}"]
        route.durations.append(entry.duration)
        route.size += entry.size
        route.failures += entry.status >= 500
        self.hours[entry.time // 3600 % 24] += 1
        self.statuses[STATUS_NAMES[entry.status // 100]] += 1
        self.browsers[entry.browser] += 1
        if (words := entry.query.get("q")) is not None:
            self.searches.update(words.lower().split("+"))
        if entry.time - self.last_seen.get(entry.client, -PAUSE) >= PAUSE:
            self.visits[entry.client] += 1
        self.last_seen[entry.client] = entry.time


def pattern(path: str) -> str:
    return "/".join([":number" if part.isdigit() else part for part in path.split("/")])


def parse_time(text: str) -> int:
    day, _, clock = text.removesuffix("Z").partition("T")
    hours, minutes, seconds = [int(part) for part in clock.split(":")]
    if hours >= 24 or minutes >= 60 or seconds >= 60:
        raise ValueError("impossible time")
    return ((int(day[-2:]) * 24 + hours) * 60 + minutes) * 60 + seconds


def parse(line: str) -> Entry:
    """Reads a line such as `2026-03-01T08:15:30Z 10.0.0.7 "GET /items/3 HTTP/1.1" 200 512 0.031 Firefox/148.0`."""
    parts = line.split('"')
    if len(parts) != 3:
        raise ValueError("incomplete line")
    start, request, end = parts
    time, client = start.split()
    method, target, _ = request.split(" ")
    status, size, duration, agent = end.split()
    if not status.isdigit() or int(status) // 100 not in STATUS_NAMES:
        raise ValueError("unknown status")
    path, _, query = target.partition("?")
    pairs = [pair.partition("=") for pair in query.split("&") if pair]
    return Entry(
        parse_time(time),
        client,
        method,
        path,
        {key: value for key, _, value in pairs},
        int(status),
        0 if size == "-" else int(size),
        float(duration),
        agent.partition("/")[0],
    )


class Random:
    def __init__(self, seed: int) -> None:
        self.state = seed

    def below(self, limit: int) -> int:
        self.state = (self.state * 1_103_515_245 + 12_345) % 2**31
        return (self.state >> 8) % limit

    def pick(self, choices: list[str]) -> str:
        return choices[self.below(len(choices))]


WORDS = ["Tea", "coffee", "green", "Black", "cup", "large", "milk", "organic", "sugar", "gift"]
BROWSERS = ["Firefox/148.0", "Firefox/147.0", "Safari/26.2", "Chrome/143.0", "curl/8.17"]
STATUSES = ["200"] * 14 + ["201", "304", "304", "404", "500", "999"]


def request(random: Random) -> str:
    match random.below(10):
        case 0:
            return "GET /"
        case 1 | 2 | 3:
            return f"GET /items/{random.below(5000)}"
        case 4 | 5:
            return f"GET /search?q={random.pick(WORDS)}+{random.pick(WORDS)}&page={random.below(5)}"
        case 6:
            return f"POST /items/{random.below(5000)}/reviews"
        case 7:
            return "GET /static/style.css"
        case 8:
            return "POST /basket"
        case _:
            return f"DELETE /users/{random.below(900)}/sessions/{random.below(9)}"


def generate(random: Random, count: int) -> str:
    lines: list[str] = []
    time = 0
    for _ in range(count):
        time += random.below(12)
        minutes, seconds = divmod(time, 60)
        day, hour = minutes // 1440 + 1, minutes // 60 % 24 if random.below(500) > 0 else 24
        client = f"10.0.{random.below(6)}.{random.below(250)}"
        status = random.pick(STATUSES)
        size = "-" if status == "304" else str(random.below(40_000))
        duration = random.below(400) * random.below(400) / 100_000
        line = f'2026-03-{day:02}T{hour:02}:{minutes % 60:02}:{seconds:02}Z {client} "{request(random)} HTTP/1.1"'
        line += f" {status} {size} {duration:.3f} {random.pick(BROWSERS)}"
        lines.append(line if random.below(300) > 0 else line[:40])
    return "\n".join(lines)


def top(counter: Counter[str], count: int) -> str:
    ranking = sorted(counter.items(), key=lambda entry: (-entry[1], entry[0]))
    return ", ".join([f"{name} {number}" for name, number in ranking[:count]])


def main() -> None:
    text = generate(Random(42), 400_000)
    statistics = Statistics()
    for line in text.splitlines():
        try:
            statistics.add(parse(line))
        except ValueError as error:
            statistics.problems[str(error)] += 1
    print(f"{'route':<40}{'count':>7}{'mean':>8}{'median':>8}{'95%':>8}{'99%':>8}{'MB':>9}{'failed':>8}")
    for name, route in sorted(statistics.routes.items(), key=lambda entry: (-len(entry[1].durations), entry[0])):
        ordered = sorted(route.durations)
        times = [sum(ordered) / len(ordered)] + [ordered[(len(ordered) - 1) * part // 100] for part in (50, 95, 99)]
        columns = "".join([f"{time:>8.3f}" for time in times])
        print(f"{name:<40}{len(ordered):>7}{columns}{route.size / 1e6:>9.2f}{route.failures:>8}")
    print("answers:", top(statistics.statuses, 4))
    print("browsers:", top(statistics.browsers, 4))
    print("searches:", top(statistics.searches, 5))
    print("visits:", sum(statistics.visits.values()), "and most by", top(statistics.visits, 3))
    print("problems:", top(statistics.problems, 3))
    print("hours:", *statistics.hours)


main()
