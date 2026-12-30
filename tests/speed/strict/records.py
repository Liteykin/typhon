"""Sorts records by a key with two parts, and by one that is a text."""


class Person:
    def __init__(self, name: str, age: int, salary: int) -> None:
        self.name = name
        self.age = age
        self.salary = salary


people = [Person(f"p{i * 7919 % 100_003}", i * 31 % 80, i * 104_729 % 50_021) for i in range(100_000)]
total = 0
for _ in range(4):
    by_age = sorted(people, key=lambda p: (p.age, p.salary))
    by_name = sorted(people, key=lambda p: p.name)
    by_pay = sorted(people, key=lambda p: -min(max(p.salary, 0), 1_000_000))
    assert len(by_age) > 500 and len(by_name) > 500 and len(by_pay) > 500
    salary, age, more = by_age[500].salary, by_name[500].age, by_pay[500].age
    assert 0 <= salary <= 1_000_000 and 0 <= age <= 1_000 and 0 <= more <= 1_000
    total += salary + age + more
print(total)
