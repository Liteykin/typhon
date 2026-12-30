"""Folders for imports that nobody knows before the program runs."""
import sys

sys.path.insert(0, sys.argv[1])
sys.path.insert(0, "/some/folder")
if "/some/folder" not in sys.path:
    sys.path.append(input())
print(sys.path[0], "." in sys.path)
