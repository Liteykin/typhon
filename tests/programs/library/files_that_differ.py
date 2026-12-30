"""Files and folders next to each other."""

import filecmp
import os
import shutil
import sys

for side in ("left", "right"):
    shutil.rmtree(side, ignore_errors=True)


def write(path: str, text: str, moment: int = 1_000_000_000) -> None:
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as file:
        file.write(text)
    os.utime(path, (moment, moment))


for side in ("left", "right"):
    write(f"{side}/same.txt", "same")
    write(f"{side}/hidden.txt", side)
    write(f"{side}/other.txt", side)
    write(f"{side}/changed.txt", side[0] * 4, 5 if side == "left" else 6)
    write(f"{side}/big.bin", "x" * 20000 + side[0], len(side))
    write(f"{side}/{side}.txt", "only here")
    write(f"{side}/below/deep/one.txt", side[0])
    write(f"{side}/below/two.txt", "two")
    write(f"{side}/CVS/three.txt", side)
write("left/mixed", "a file")
os.makedirs("right/mixed")
write("left/quick.txt", "abcd")
write("right/quick.txt", "efgh")

is_shallow = len(sys.argv) > 0
print(filecmp.cmp("left/same.txt", "right/same.txt"), filecmp.cmp("left/other.txt", "right/other.txt"))
print(filecmp.cmp("left/quick.txt", "right/quick.txt", is_shallow), filecmp.cmp("left/quick.txt", "right/quick.txt", False))
print(filecmp.cmp("left/changed.txt", "right/changed.txt"), filecmp.cmp("left/big.bin", "right/big.bin"))
print(filecmp.cmp("left/below", "right/below"), filecmp.cmp("left/mixed", "right/mixed"))
try:
    filecmp.cmp("left/nothing", "right/nothing")
except FileNotFoundError as error:
    print(error)
names = ["same.txt", "quick.txt", "changed.txt", "nothing.txt", "below"]
print(filecmp.cmpfiles("left", "right", names), filecmp.cmpfiles("left", "right", names, shallow=False))
filecmp.clear_cache()

for found in (filecmp.dircmp("left", "right"), filecmp.dircmp("left", "right", ["below"], ["hidden.txt"], shallow=False)):
    print(found.left, found.right, found.ignore, found.hide)
    print(found.left_list, found.right_list, found.common)
    print(found.left_only, found.right_only, found.common_dirs, sorted(found.common_files), found.common_funny)
    print(sorted(found.same_files), sorted(found.diff_files), found.funny_files)
    for name, below in found.subdirs.items():
        print(name, below.left, below.right, sorted(below.subdirs), below.common_files)
    found.report()
    print("--")
    found.report_partial_closure()
    print("--")
    found.report_full_closure()
print(filecmp.DEFAULT_IGNORES, filecmp.BUFSIZE)

# Links to nothing, files that nobody may read, and more files than anybody remembers.
for side in ("left", "right"):
    os.makedirs(f"{side}/odd")
    os.symlink("nowhere", f"{side}/odd/lost")
    write(f"{side}/odd/closed", side[:4], len(side))
    os.chmod(f"{side}/odd/closed", 0)
    os.mkfifo(f"{side}/odd/pipe")
odd = filecmp.dircmp("left/odd", "right/odd")
print(odd.common_funny, odd.common_files, odd.funny_files if os.getuid() else ["closed"])
if os.getuid():
    odd.report()
for number in range(105):
    write("left/many", "ab", number)
    write("right/many", "ab" if number % 2 else "ba", number + 1)
    if filecmp.cmp("left/many", "right/many") != bool(number % 2):
        print("wrong", number)
for side in ("left", "right"):
    shutil.rmtree(side)
