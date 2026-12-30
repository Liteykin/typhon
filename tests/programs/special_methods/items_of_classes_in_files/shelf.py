class Shelf:
    def __class_getitem__(cls, number: int) -> str:
        return f"{cls.__name__} {number}"
