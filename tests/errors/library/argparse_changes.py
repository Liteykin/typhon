import argparse

args = argparse.ArgumentParser().parse_args()
del args.name
print(vars(args).update(name=3))
