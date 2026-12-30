"""Parameters that Python has, and that aren't there yet."""
import argparse
import configparser
import copy
import csv
import hashlib
import io
import os
import statistics

argparse.ArgumentParser(prefix_chars="+")
configparser.ConfigParser(allow_unnamed_section=True)
csv.DictReader(io.StringIO("a,b"), restkey="more")
copy.deepcopy([1], memo={})
hashlib.md5(string=b"a")
os.mkdir("folder", dir_fd=3)
statistics.stdev([1, 2], xbar=1)
