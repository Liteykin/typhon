"""A `match` over all values of a `Literal` sets a variable for certain, in the module and in a function."""

import sys
from typing import Final, Literal

mode: Literal["fast", "slow"] = "fast"
if len(sys.argv) > 5:
    mode = "slow"
match mode:
    case "fast":
        steps = 1
    case "slow":
        steps = 2
print(steps)


class Machine:
    NAME: Final = "m"
    state: Literal["on", "off"] = "on"

    def named(self) -> Literal["machine"]:
        return "machine"


def shown(machine: Machine) -> str:
    match machine.state:
        case "on":
            return "1"
        case "off":
            return "0"


machine = Machine()
machine.state = "off"
print(shown(machine), machine.named(), machine.NAME)
state: Literal["on", "off"] = "on" if shown(machine) == "0" else "off"
machine.state = state if state == "off" else "on"
print(machine.state)
