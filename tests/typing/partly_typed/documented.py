"""What the text of a function says about its types counts, unless the code says something else."""


class Point:
    def __init__(self, x, y):
        """Makes a point.

        :param float x: from the left
        :param y: from the top
        :type y: float
        """
        self.x = x
        self.y = y


def google(rows, table, point=None):
    """Joins things.

    Args:
        rows (list[list[int]]): what to join.
        table (dict[str, float], optional): more of it
        point (Point): where

    Returns:
        str: the text
    """
    return f"{len(rows)} {len(table)}"


def numpy_style(weights, size):
    """
    Parameters
    ----------
    weights : list of float
        How heavy each one is.
    size : int, optional

    Returns
    -------
    float
    """
    return weights[size]


def commented(a, b, c):
    # type: (int, tuple[str, int], Point | None) -> bool
    return True


def wrong(text):
    """
    :param int text: it isn't a number
    """
    return text.upper()


def called(x):
    """
    :param str x: it is a number by now
    """
    return x + 1


def add(a, b):
    """Adds b (the second one) to a : both have to fit

    a (whatever): the first one
    """
    return a + b


print(called(1))
