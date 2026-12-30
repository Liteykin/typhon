"""Pickles whose types nobody wrote down."""

import os
import pickle
import sys
import tempfile
from dataclasses import dataclass
from typing import Any


@dataclass
class Player:
    name: str
    level: int
    bag: dict[str, int]


n = len(sys.argv)

# Without a type, there is what the program wrote.
anything = pickle.loads(pickle.dumps({"name": "x", "scores": [1, 2.5]}))
print(anything["name"], anything)


def again(value: Any) -> Any:
    return pickle.loads(pickle.dumps(value))


for value in (n, "text", 2.5, None, [1, 2], ("a", 1), {"k": [None]}):
    print(again(value), again(value) == value)

with tempfile.TemporaryDirectory() as folder:
    path = os.path.join(folder, "game.pickle")
    with open(path, "wb") as f:
        pickle.dump(Player("ann", n, {"apple": 2}), f)
    with open(path, "rb") as f:
        player = pickle.load(f)
    print(player)
    player.level += 1
    player.bag["pear"] = 1
    with open(path, "wb") as f:
        pickle.dump({"player": player, "when": 2.5}, f, protocol=4)
    with open(path, "rb") as f:
        state = pickle.load(f)
    print(state["player"].name, state["player"].level, state["player"].bag, state["when"])
