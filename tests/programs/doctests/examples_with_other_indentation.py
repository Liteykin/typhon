"""What an example prints has to start where the example starts."""

import doctest


class Box:
    def twice(self, a: int) -> int:
        """
        >>> Box().twice(2)
      4 "or" 'four'
        """
        return 2 * a


try:
    doctest.testmod()
except ValueError as error:
    print(error)
