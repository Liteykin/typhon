"""What the body of a class can see, and what its methods see of the code around it."""


class Room:
    sizes = [n * 2 for n in range(3)]

    def enter(self) -> int:
        global visits
        visits = 5
        return visits


visits = 1
print(Room().enter(), visits, Room.sizes)


class House:
    class Wall:
        def color(self) -> str:
            return "white"

    class Fence(Wall):
        pass

    wall = Wall()


print(House.Fence().color(), House.wall.color())
