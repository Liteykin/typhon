"""A flag that turns into an `int` when it gets something that it doesn't know."""

from enum import Flag, FlagBoundary


class Mode(Flag, boundary=FlagBoundary.EJECT):
    READ = 1
