"""Mistakes that Python doesn't tell about. A union would hide them, so nothing here gets one."""

numbers = [1, 2, 3]
ages = {"ann": 30, "bob": 25}


def is_known(numbers, number):
    return number in numbers


def age_of(ages, name):
    return ages.get(name, 0)


def is_fifth(code):
    return code == "5"


def how_many(numbers):
    return numbers.count("1")


def same(first, second):
    return [first] == [str(second)]


print(is_known(numbers, 2), "2" in numbers)
print(age_of(ages, "ann"), ages.get(3))
print(is_fifth(5), how_many(numbers), same(1, 1))
