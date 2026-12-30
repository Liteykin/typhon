"""Formats of `struct` say which types go in and come out."""

import struct

ENTRY = struct.Struct(">QHH")


class Table:
    def __init__(self, data):
        self.data = data

    def entry(self, place):
        return ENTRY.unpack_from(self.data, place * ENTRY.size)

    def add(self, key, move, weight):
        self.data += ENTRY.pack(key, move, weight)


def header(data):
    magic, version, scale = struct.unpack("<4sHf", data)
    return magic, version, scale


def packed(value, ratio, name):
    return struct.pack("<If3s", value, ratio, name)


def words(block):
    return list(struct.unpack(">16L", block))


table = Table(bytearray())
table.add(5, 6, 7)
print(table.entry(0), header(b"RIFF\1\0\0\0\0\0"), packed(1, 2.5, b"abc"))
print(words(bytes(range(64)))[3])
