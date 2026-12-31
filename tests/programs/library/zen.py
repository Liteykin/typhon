"""`this` shows its text where the program imports it, and only once. It has more than that."""


def show() -> None:
    import this

    print(this.i)


print("first")
show()
import this

show()
print(this.s)
print(this.d, this.i, this.c)
print("".join(this.d.get(letter, letter) for letter in this.s))
