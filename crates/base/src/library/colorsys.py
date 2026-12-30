# Colors as numbers from 0.0 to 1.0. The last digits of the results depend on the order of the steps.
ONE_THIRD = 1.0 / 3.0
ONE_SIXTH = 1.0 / 6.0
TWO_THIRD = 2.0 / 3.0

def _limited(x: float) -> float:
    return 0.0 if x < 0.0 else 1.0 if x > 1.0 else x

def rgb_to_yiq(r: float, g: float, b: float) -> tuple[float, float, float]:
    y = 0.30 * r + 0.59 * g + 0.11 * b
    return y, 0.74 * (r - y) - 0.27 * (b - y), 0.48 * (r - y) + 0.41 * (b - y)

def yiq_to_rgb(y: float, i: float, q: float) -> tuple[float, float, float]:
    r = y + 0.9468822170900693 * i + 0.6235565819861433 * q
    g = y - 0.27478764629897834 * i - 0.6356910791873801 * q
    b = y - 1.1085450346420322 * i + 1.7090069284064666 * q
    return _limited(r), _limited(g), _limited(b)

# Where a color is on the wheel, by how far each part is below the largest one.
def _hue(r: float, g: float, b: float, most: float, least: float) -> float:
    size = most - least
    red, green, blue = (most - r) / size, (most - g) / size, (most - b) / size
    if r == most:
        hue = blue - green
    elif g == most:
        hue = 2.0 + red - blue
    else:
        hue = 4.0 + green - red
    return hue / 6.0 % 1.0

def rgb_to_hls(r: float, g: float, b: float) -> tuple[float, float, float]:
    most, least = max(r, g, b), min(r, g, b)
    both = least + most
    lightness = both / 2.0
    if most == least:
        return 0.0, lightness, 0.0
    size = most - least
    saturation = size / both if lightness <= 0.5 else size / (2.0 - most - least)
    return _hue(r, g, b, most, least), lightness, saturation

def _part(low: float, high: float, hue: float) -> float:
    hue %= 1.0
    if hue < ONE_SIXTH:
        return low + (high - low) * hue * 6.0
    if hue < 0.5:
        return high
    if hue < TWO_THIRD:
        return low + (high - low) * (TWO_THIRD - hue) * 6.0
    return low

def hls_to_rgb(h: float, l: float, s: float) -> tuple[float, float, float]:
    if s == 0.0:
        return l, l, l
    high = l * (1.0 + s) if l <= 0.5 else l + s - l * s
    low = 2.0 * l - high
    return _part(low, high, h + ONE_THIRD), _part(low, high, h), _part(low, high, h - ONE_THIRD)

def rgb_to_hsv(r: float, g: float, b: float) -> tuple[float, float, float]:
    most, least = max(r, g, b), min(r, g, b)
    if most == least:
        return 0.0, 0.0, most
    return _hue(r, g, b, most, least), (most - least) / most, most

def hsv_to_rgb(h: float, s: float, v: float) -> tuple[float, float, float]:
    if s == 0.0:
        return v, v, v
    sector = int(h * 6.0)
    rest = h * 6.0 - sector
    least, falling, rising = v * (1.0 - s), v * (1.0 - s * rest), v * (1.0 - s * (1.0 - rest))
    match sector % 6:
        case 0:
            return v, rising, least
        case 1:
            return falling, v, least
        case 2:
            return least, v, rising
        case 3:
            return least, falling, v
        case 4:
            return rising, least, v
        case _:
            return v, least, falling
