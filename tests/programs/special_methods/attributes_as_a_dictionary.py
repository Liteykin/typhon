"""`__dict__` as a dictionary of all attributes, read and changed."""


class Room:
    def __init__(self) -> None:
        self.size = 1
        self.name = "a"


room = Room()
known = room.__dict__
print(known, known["size"], known.get("name"), "size" in known, len(known), list(known))
print(sorted(known.items(), key=lambda pair: pair[0]))
room.__dict__.update({"size": 5})
print(room.size, room.__dict__)
room.__dict__.clear()
print(room.__dict__)
