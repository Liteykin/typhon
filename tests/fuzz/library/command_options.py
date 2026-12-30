import getopt
import sys
from random import Random

numbers = Random(int(sys.argv[1]))
WORDS = ["all", "alpha", "alpha=", "beta=?", "beta", "bet=", "x", "long-one="]
ARGUMENTS = ["-", "--", "-a", "-b", "-abc", "-c1", "-d", "--al", "--all", "--alpha=2", "--b", "--beta=", "--be=1",
             "--x", "--x=1", "--long", "file", "", "-=", "--=", "-a:"]  # fmt: skip

for _ in range(2000):
    letters = "".join([numbers.choice("abcd::") for _ in range(numbers.randrange(6))])
    words = numbers.sample(WORDS, numbers.randrange(5))
    args = [numbers.choice(ARGUMENTS) for _ in range(numbers.randrange(6))]
    for stops in ("", "+"):
        for read in (getopt.getopt, getopt.gnu_getopt):
            try:
                print(read(args, stops + letters, words))
            except getopt.GetoptError as error:
                print(args, stops + letters, words, error, repr(error.opt))
