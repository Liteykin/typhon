"""`sys.exit(main())` with status 0."""

import sys


def main() -> int:
    print("done")
    return 0


if __name__ == "__main__":
    sys.exit(main())
