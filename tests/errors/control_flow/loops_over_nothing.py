"""A loop over an attribute that is always `()`."""


class A:
    def __init__(self):
        self.parts = ()


for part in A().parts:
    print(part)
