"""`NotImplemented` for a sum, which the built-in type then makes."""




class C(int):
    def __lt__(self, other: object) -> bool:
        if isinstance(other, C):
            return int(self) > int(other)
        return NotImplemented

    def __add__(self, other: object) -> int:
        if isinstance(other, C):
            return 100
        return NotImplemented


print(C(1) < C(2), C(1) > C(2))
print(C(1) + C(2))
print(C(1) + 2)
