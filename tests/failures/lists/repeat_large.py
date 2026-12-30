"""A list repeated more often than 64 bits can count."""

xs = [0]
print(len(xs * 1000))
print(len(xs * 10**30))
