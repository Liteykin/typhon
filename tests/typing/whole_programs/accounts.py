"""A small bank with accounts, transfers and a statement for each customer."""


class InsufficientFunds(Exception):
    pass


class Account:
    interest = 0.01

    def __init__(self, owner, balance=0):
        self.owner = owner
        self.balance = balance
        self.history = []
        self.limit = None

    def deposit(self, amount, note=None):
        if amount <= 0:
            raise ValueError("amount must be positive")
        self.balance += amount
        self.history.append(("deposit", amount, note))
        return self.balance

    def withdraw(self, amount, note=None):
        if self.limit is not None and amount > self.limit:
            raise InsufficientFunds(f"limit is {self.limit}")
        if amount > self.balance:
            raise InsufficientFunds(f"{self.owner} has only {self.balance}")
        self.balance -= amount
        self.history.append(("withdraw", amount, note))
        return self.balance

    def total(self, kind):
        return sum(amount for what, amount, _ in self.history if what == kind)


class Bank:
    def __init__(self):
        self.accounts = {}
        self.log = []

    def open(self, owner, start=0):
        account = Account(owner, start)
        self.accounts[owner] = account
        self.log.append(f"open {owner}")
        return account

    def find(self, owner):
        return self.accounts.get(owner)

    def transfer(self, source, target, amount):
        a, b = self.find(source), self.find(target)
        if a is None or b is None:
            self.log.append(f"unknown account {source} or {target}")
            return False
        try:
            a.withdraw(amount, f"to {target}")
        except InsufficientFunds as problem:
            self.log.append(str(problem))
            return False
        b.deposit(amount, f"from {source}")
        return True

    def richest(self):
        best = None
        for account in self.accounts.values():
            if best is None or account.balance > best.balance:
                best = account
        return best


def report(bank):
    lines = []
    for name, account in sorted(bank.accounts.items()):
        lines.append(f"{name:<8}{account.balance:>8}")
        for what, amount, note in account.history:
            lines.append(f"  {what:<10}{amount:>6} {note or '-'}")
    return "\n".join(lines)


def main():
    bank = Bank()
    bank.open("ann", 100)
    bank.open("bob").limit = 50
    print(bank.transfer("ann", "bob", 70), bank.transfer("bob", "ann", 60), bank.transfer("bob", "cid", 1))
    print(bank.transfer("ann", "bob", 500))
    print(report(bank))
    top = bank.richest()
    if top:
        print(top.owner, top.total("deposit"))
    for line in bank.log:
        print("*", line)


main()
