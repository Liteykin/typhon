"""Databases and shelves that would have to be made in a format that comes later."""
import dbm
import shelve

with shelve.open("things") as shelf:
    shelf["a"] = 1
shelve.open("things", "n")
shelve.open("things", flag="c", writeback=True)
dbm.open("names", "c")
