"""`pickle` writes a class only once, however many objects it has."""

import copy
import pickle
from dataclasses import dataclass


@dataclass
class Place:
    number: int
    next: "Place | None" = None


places = [Place(1, Place(2)), Place(3)]
print(pickle.loads(pickle.dumps(places)))
print(pickle.loads(pickle.dumps({"first": Place(1), "second": Place(2)})), copy.deepcopy(places))
