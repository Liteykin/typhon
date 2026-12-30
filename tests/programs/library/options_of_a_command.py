import getopt
import os


def attempt(args: list[str], letters: str, words: list[str] = []) -> None:
    for read in (getopt.getopt, getopt.gnu_getopt):
        try:
            print(read(args, letters, words))
        except getopt.GetoptError as error:
            print(error, [error.msg, error.opt], repr(error))
    print(args)


attempt(["-a", "-bfoo", "-c", "bar", "x", "-a"], "ab:c:")
attempt(["-ab"], "ab:")
attempt(["-z"], "ab:")
attempt(["-:"], "a:")
attempt(["--foo=1", "--ba", "2"], "", ["foo=", "bar=", "baz"])
attempt(["--foo=1", "--bar", "2"], "", ["foo=", "bar=", "baz"])
attempt(["--fo", "3=4", "--fo=5=6"], "", ["foo="])
attempt(["--foo"], "", ["foo="])
attempt(["--fo=3"], "", ["foo"])
attempt(["--nope"], "", ["foo"])
attempt(["-a", "-b1", "--al", "--al=3"], "a::b::", ["alpha=?"])
attempt(["-a", "-", "--", "-b"], "ab")
attempt(["--", "-b"], "ab")
attempt(["x", "-a", "y", "--", "-b", "z"], "ab")
attempt(["x", "-a", "y", "--", "-b", "z"], "+ab")
attempt(["--=3"], "", ["foo", "bar"])
attempt(["--foo"], "", ["foo", "foo="])
attempt(["--fo", "3"], "", ["foo=?", "foobar"])
attempt(["--foo=", "3"], "", ["foo=?", "foobar"])
attempt([], "a")

print(getopt.getopt(["--verb", "x"], "", "verbose"), getopt.gnu_getopt(["x", "--verb"], "v", "verbose"))
os.environ["POSIXLY_CORRECT"] = "1"
print(getopt.gnu_getopt(["x", "-a"], "a"))

try:
    options, rest = getopt.getopt(["-o", "out.txt", "-v", "in.txt"], "ho:v", ["help", "output="])
except getopt.error as problem:
    print(problem)
else:
    for option, value in options:
        if option in ("-o", "--output"):
            print("into", value)
        elif option == "-v":
            print("more")
    print(rest)
