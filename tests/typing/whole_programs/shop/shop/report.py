def show(order, width):
    print("=" * width)
    for item in order.items:
        print(line(item.label(), order.lines[item.name], width))
    print("=" * width)


def line(text, count, width):
    return text.ljust(width - 4) + str(count).rjust(4)
