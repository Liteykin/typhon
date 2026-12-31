from dataclasses import dataclass


@dataclass
class Storm:
    name: str
    winds: list[int]


def load(path: str) -> list[Storm]:
    storms: list[Storm] = []
    with open(path) as file:
        for line in file:
            name, *winds = line.split(",")
            storms.append(Storm(name, [int(wind) for wind in winds]))
    return storms


def strongest(storms: list[Storm]) -> str:
    best = 0
    name = "none"
    for storm in storms:
        for wind in storm.winds:
            if wind > best:
                best, name = wind, storm.name
    return name


print(strongest(load("storms.csv")))
