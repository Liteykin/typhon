"""`warnings.warn` with something that is no kind of warning."""

import warnings

warnings.warn("text", int)
warnings.warn("text", "UserWarning")
warnings.warn(3)
warnings.warn()
