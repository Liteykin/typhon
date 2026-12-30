"""Managers and developers who know their boss and their reports."""


class Employee:
    raise_factor = 1.05
    known = []

    def __init__(self, name, salary, boss=None):
        self.name = name
        self.salary = salary
        self.boss = boss
        self.reports = []
        if boss is not None:
            boss.reports.append(self)
        Employee.known.append(self)

    def pay(self):
        return self.salary / 12

    def give_raise(self, factor=None):
        if factor is None:
            factor = self.raise_factor
        self.salary = int(self.salary * factor)

    def chain(self):
        person = self
        names = []
        while person:
            names.append(person.name)
            person = person.boss
        return names

    def __str__(self):
        return f"{type(self).__name__} {self.name}"


class Manager(Employee):
    raise_factor = 1.10

    def __init__(self, name, salary, boss=None, bonus=0):
        super().__init__(name, salary, boss)
        self.bonus = bonus

    def pay(self):
        return super().pay() + self.bonus / 12


class Developer(Employee):
    def __init__(self, name, salary, boss, languages):
        super().__init__(name, salary, boss)
        self.languages = languages

    def knows(self, language):
        return language.lower() in (known.lower() for known in self.languages)


def tree(person, depth=0):
    lines = ["  " * depth + str(person)]
    for report in person.reports:
        lines += tree(report, depth + 1)
    return lines


def average(people, get):
    values = [get(person) for person in people]
    return sum(values) / len(values) if values else 0.0


ceo = Manager("Ada", 240000, bonus=12000)
lead = Manager("Bob", 120000, ceo)
devs = [Developer("Cid", 90000, lead, ["Python", "C"]), Developer("Dee", 96000, lead, ["Rust"])]
print("\n".join(tree(ceo)))
for person in Employee.known:
    person.give_raise()
    print(person.name, person.salary, f"{person.pay():.2f}")
devs[0].give_raise(2)
print(devs[0].chain(), devs[0].salary, [d.name for d in devs if d.knows("rust")])
print(round(average(Employee.known, lambda p: p.salary), 1), average([], Employee.pay))
