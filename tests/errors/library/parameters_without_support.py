"""Parameters of functions of the library that Python has, and Typhon can't do anything with."""

import getpass
import pickle

pickle.dumps(5, buffer_callback=None)
getpass.getpass("name: ", echo_char="*")
