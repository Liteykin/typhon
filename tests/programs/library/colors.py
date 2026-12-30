import colorsys
from random import Random

numbers = Random(5)
steps = [0.0, 0.1, 0.25, 1 / 3, 0.5, 0.6, 2 / 3, 0.75, 0.9, 1.0]
colors = [(r, g, b) for r in steps for g in steps for b in steps]
colors += [(numbers.random(), numbers.random(), numbers.random()) for _ in range(300)]

for r, g, b in colors:
    yiq = colorsys.rgb_to_yiq(r, g, b)
    hls = colorsys.rgb_to_hls(r, g, b)
    hsv = colorsys.rgb_to_hsv(r, g, b)
    print((r, g, b), yiq, hls, hsv)
    print(colorsys.yiq_to_rgb(*yiq), colorsys.hls_to_rgb(*hls), colorsys.hsv_to_rgb(*hsv))
    # Any three numbers are a color in each of these.
    print(colorsys.yiq_to_rgb(r, g - 0.5, b - 0.5), colorsys.hls_to_rgb(r, g, b), colorsys.hsv_to_rgb(r, g, b))

print(colorsys.ONE_THIRD, colorsys.ONE_SIXTH, colorsys.TWO_THIRD)
print(colorsys.hsv_to_rgb(-0.4, 0.5, 0.5), colorsys.hls_to_rgb(2.4, 0.5, 0.5))
