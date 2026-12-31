def strongest(winds):
    best = 0
    for name in winds:
        best = max(best, winds[name])
    return best


def names(winds, limit):
    return [name for name, wind in winds.items() if wind > limit]


winds = {"Ada": 61, "Bo": 74, "Cleo": 58}
print(strongest(winds), names(winds, 60))
