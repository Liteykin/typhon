"""`map`, `filter`, `sorted(key=...)`, and functions that are passed around."""


class Player:
    def __init__(self, name, score, team=None):
        self.name = name
        self.score = score
        self.team = team

    def __repr__(self):
        return f"{self.name}:{self.score}"


def by_team(player):
    return (player.team or "", -player.score)


def names(players):
    return list(map(lambda p: p.name, players))


def above(players, limit):
    return list(filter(lambda p: p.score > limit, players))


def pick(players, keys, reverse=False):
    return [sorted(players, key=key, reverse=reverse)[0] for key in keys]


def apply(function, items):
    return [function(item) for item in items]


def pipeline(*steps):
    def run(value):
        for step in steps:
            value = step(value)
        return value

    return run


def best(players, key=None):
    if key is None:
        key = lambda p: p.score
    return max(players, key=key)


players = [Player("Ann", 30, "red"), Player("Bob", 10), Player("Cid", 20, "blue"), Player("Dee", 25, "red")]
print(names(players), above(players, 15))
print(sorted(players, key=by_team))
print(pick(players, [lambda p: p.score, lambda p: len(p.name)], reverse=True))
print(apply(str.upper, ["a", "b"]), apply(lambda s: s * 2, ["abc", ""]))
print(pipeline(str.strip, lambda s: s + "!", str.title)("  hello world "))
print(best(players), best(players, lambda p: -p.score), best(players, key=lambda p: len(p.name)))
print(sum(map(int, "1 2 3".split())), max(map(len, ["a", "bcd"])))
