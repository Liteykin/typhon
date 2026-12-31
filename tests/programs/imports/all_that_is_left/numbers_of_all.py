number = 10
squares = [n * n for n in range(4)]
pairs = {key: [value for value in range(size)] for key, size in [("a", 1), ("b", 2)]}
evens = {n for n in squares if n % 2 == 0}
total = sum(n for first, *others in [(1, 2, 3)] for n in others)
letters = [number for number in "abc"]

for row in squares:
    text = str(row)
kept = text
del row, text

again = 1
del again
again = 2
