"""`copy` of an open file, and of an object that has one."""

import copy
from typing import TextIO


class Log:
    def __init__(self, file: TextIO) -> None:
        self.file = file


with open("a.txt") as file:
    log = Log(file)
    copy.copy(log)
    copy.deepcopy([log])
    copy.copy(file)
