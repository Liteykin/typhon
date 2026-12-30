"""What files, and the classes and functions in them, say about where they come from."""

import json
import math as numbers
import sys

import helpers
import helpers as other
import shapes.round
from helpers import Tool, make
from shapes import round as circles

print(__name__, __doc__)
print(helpers.__name__, repr(helpers.__doc__), other.__name__, helpers.__file__.split("/")[-1])
print(circles.__name__, circles.__doc__, circles.Circle.__module__, circles.Circle.__qualname__)
print(numbers.__name__, json.__name__, sys.__name__)
print(Tool.__module__, Tool().__module__, Tool.__doc__, Tool.Part.__qualname__, type(Tool.Part()).__module__)
print(make.__module__, make.__qualname__, make.__doc__, helpers.make.__name__, Tool.use.__module__)
print(helpers.names(), type(Tool()), shapes.round.Circle.__name__)
try:
    helpers.fail(len(sys.argv))
except helpers.Broken as error:
    print(type(error).__module__, type(error).__qualname__, error.__doc__)
