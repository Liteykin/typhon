"""Warnings about a caller, in code that nobody calls."""

import warnings

warnings.warn("caller", stacklevel=2)
warnings.warn("caller", UserWarning, 2)
