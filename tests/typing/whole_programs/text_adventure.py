"""A small game with rooms, exits and things to pick up."""


class Room:
    def __init__(self, name, description):
        self.name = name
        self.description = description
        self.exits = {}
        self.items = []

    def connect(self, direction, other):
        opposite = {"north": "south", "south": "north", "east": "west", "west": "east"}
        self.exits[direction] = other
        other.exits[opposite[direction]] = self


class Player:
    def __init__(self, room):
        self.room = room
        self.bag = []
        self.moves = 0

    def carries(self, item):
        return item in self.bag


class Game:
    def __init__(self):
        hall = Room("Hall", "A cold hall.")
        kitchen = Room("Kitchen", "It smells of soup.")
        cellar = Room("Cellar", "Too dark to see.")
        hall.connect("north", kitchen)
        kitchen.connect("east", cellar)
        kitchen.items.append("lamp")
        cellar.items.append("gold")
        self.player = Player(hall)
        self.is_over = False
        self.commands = {"go": self.go, "take": self.take, "look": self.look, "quit": self.leave}

    def go(self, where):
        room = self.player.room.exits.get(where)
        if not room:
            return "You can't go there."
        self.player.room = room
        self.player.moves += 1
        return self.look("")

    def take(self, what):
        room = self.player.room
        if room.name == "Cellar" and not self.player.carries("lamp"):
            return "You see nothing."
        if what not in room.items:
            return f"There is no {what}."
        room.items.remove(what)
        self.player.bag.append(what)
        if what == "gold":
            self.is_over = True
            return "You win!"
        return "Taken."

    def look(self, _):
        room = self.player.room
        items = ", ".join(room.items) or "nothing"
        return f"{room.name}: {room.description} Items: {items}. Exits: {', '.join(sorted(room.exits))}"

    def leave(self, _):
        self.is_over = True
        return "Bye."

    def handle(self, line):
        verb, _, rest = line.strip().partition(" ")
        command = self.commands.get(verb)
        if command is None:
            return f"I don't know how to {verb}."
        return command(rest)


game = Game()
for line in ["look", "go east", "go north", "take lamp", "dance", "go east", "take gold", "look"]:
    if game.is_over:
        break
    print(">", line)
    print(game.handle(line))
print(game.player.moves, game.player.bag)
