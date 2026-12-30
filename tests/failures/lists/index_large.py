"""An index that needs more than 64 bits."""

xs = [1, 2]
for i in [0, 2**62]:
    print(xs[i * 4])
