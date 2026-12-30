"""Arguments, variables and operators with another type than the one that is wanted."""


def average(total: float, count: int) -> float:
    return total / count


total = 0
for i in range(10):
    total += i * 0.5
print(average(10, 4))
print(average(total=1.0, cuont=2))
print(average(1.0), average(1.0, 2, 3))
rate = 1 if i > 2 else 2.0
flag: int = True
whole: int = 2.5
if flag is 3 and ~(i == 1):
    print(max(1, 2.5), 1.5 & 2)
total()
