"""The `else` of a loop whose test sets a name can define functions, and leave loops of their own."""

numbers = [5, 3, 1, 4]
while (least := min(numbers)) < 4:
    print("least", least)
    numbers.remove(least)
else:

    def shown(count: int) -> str:
        for place in range(count):
            if place == 2:
                break
        return "x" * count

    print(shown(least))
