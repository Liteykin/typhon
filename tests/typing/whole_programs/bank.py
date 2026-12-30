"""Accounts with a history, savings that earn interest, and a bank that moves money between them."""


class InsufficientFunds(Exception):
    pass


class Account:
    count = 0

    def __init__(self, owner, balance=0):
        self.owner = owner
        self.balance = balance
        self.history = []
        Account.count += 1

    def deposit(self, amount):
        if amount <= 0:
            raise ValueError("amount must be positive")
        self.balance += amount
        self.history.append(("deposit", amount))

    def withdraw(self, amount):
        if amount > self.balance:
            raise InsufficientFunds(f"{self.owner} has only {self.balance}")
        self.balance -= amount
        self.history.append(("withdraw", amount))

    def __lt__(self, other):
        return self.balance < other.balance

    def __eq__(self, other):
        return isinstance(other, Account) and self.owner == other.owner


class Savings(Account):
    def __init__(self, owner, balance=0, rate=0.05):
        super().__init__(owner, balance)
        self.rate = rate

    def add_interest(self):
        self.deposit(self.balance * self.rate)


class Bank:
    def __init__(self):
        self.accounts = {}

    def open(self, account):
        self.accounts[account.owner] = account
        return account

    def transfer(self, source, target, amount):
        try:
            self.accounts[source].withdraw(amount)
        except InsufficientFunds as error:
            print("failed:", error)
            return False
        self.accounts[target].deposit(amount)
        return True


bank = Bank()
bank.open(Account("ann", 100))
bob = bank.open(Savings("bob", 50))
bank.transfer("ann", "bob", 30)
bank.transfer("ann", "bob", 300)
bob.add_interest()
for account in sorted(bank.accounts.values()):
    print(account.owner, account.balance, account.history)
print(Account.count, max(bank.accounts.values()).owner)
