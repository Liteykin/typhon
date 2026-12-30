def f(fmt, n):
    return fmt % (n, n)


def g(fmt, n):
    return fmt % n


print(f("%d-%x"[:5], 30))
print(g("%c", 65), g(b"%d", 7))
print("%c" % 66)
