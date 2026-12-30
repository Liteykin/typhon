"""Wrong arguments for `statistics` and `textwrap`."""

import statistics
import textwrap

statistics.mean(["a", "b"])
statistics.mode([[1], [2]])
textwrap.wrap("a", widht=5)
textwrap.fill(5)
