"""A module inside of another one that Python only reads when a program imports it."""
import dbm

dbm.dumb.open("names", "c")
