"""Reads files that aren't quite UTF-8."""

import sys

folder = sys.argv[1] + "/"
for i in range(14):
    for errors in ["strict", "replace", "ignore"]:
        for encoding in ["utf-8", "utf-8-sig"]:
            try:
                with open(f"{folder}wrong_{i}", encoding=encoding, errors=errors) as f:
                    text = f.read()
                    print(i, errors, encoding, len(text), repr(text[:20]), repr(text[-9:]))
            except UnicodeDecodeError as e:
                print(i, errors, encoding, type(e).__name__, e)
    try:
        with open(f"{folder}wrong_{i}", errors="replace") as f:
            lines = [len(line) for line in f]
            print(lines)
        with open(f"{folder}wrong_{i}") as f:
            for line in f:
                print(len(line))
    except UnicodeError as e:
        print(type(e).__name__, e)
