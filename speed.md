# How fast Typhon is

The same programs with Typhon and in Rust, measured after changes of Typhon. Rust is 1, and less is better:
at 0.5, Typhon needs half as much. Compiling counts instructions too.

[`2f80b064`](https://github.com/Liteykin/typhon/commit/2f80b064), 2027-01-02, compared with [`c50c5edf`](https://github.com/Liteykin/typhon/commit/c50c5edf).

No program changed by more than the runs differ.

## All programs

| Program | Instructions | Cycles | Memory | File size | Compiling |
| --- | --: | --: | --: | --: | --: |
| `chess` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/chess.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/chess.rs) | 1.41 | 1.61 | 1.07 | 1.19 | 0.48 |
| `documents` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/documents.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/documents.rs) | 2.39 | 2.62 | 1.09 | 1.16 | 0.63 |
| `interpreter` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/interpreter.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/interpreter.rs) | 0.75 | 0.73 | 0.93 | 0.99 | 0.36 |
| `learning` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/learning.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/learning.rs) | 0.95 | 1.15 | 1.00 | 0.80 | 0.11 |
| `logs` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/logs.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/logs.rs) | 1.58 | 1.52 | 1.59 | 1.16 | 0.27 |
| `markdown` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/markdown.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/markdown.rs) | 1.66 | 1.48 | 1.10 | 0.80 | 0.13 |
| `orders` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/orders.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/orders.rs) | 1.64 | 1.69 | 0.98 | 1.16 | 0.36 |
| `packing` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/packing.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/packing.rs) | 1.90 | 1.85 | 1.05 | 1.19 | 0.40 |
| `patterns` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/patterns.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/patterns.rs) | 1.40 | 1.45 | 1.13 | 1.19 | 0.59 |
| `rays` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/rays.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/rays.rs) | 1.21 | 1.18 | 0.93 | 0.60 | 0.13 |
| `routes` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/routes.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/routes.rs) | 2.02 | 1.35 | 0.95 | 0.99 | 0.31 |
| `sheet` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/sheet.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/large/sheet.rs) | 0.97 | 1.00 | 1.07 | 1.32 | 0.63 |
| `ackermann` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/ackermann.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/ackermann.rs) | 1.24 | 0.76 | 0.86 | 0.50 | 0.10 |
| `append` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/append.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/append.rs) | 0.89 | 0.93 | 1.02 | 0.50 | 0.02 |
| `chunks` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/chunks.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/chunks.rs) | 2.88 | 2.95 | 1.02 | 0.50 | 0.03 |
| `circles` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/circles.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/circles.rs) | 2.41 | 3.31 | 1.49 | 0.25 | 0.02 |
| `closures` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/closures.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/closures.rs) | 0.75 | 0.70 | 0.99 | 0.40 | 0.03 |
| `collatz` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/collatz.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/collatz.rs) | 0.86 | 1.41 | 0.83 | 0.50 | 0.03 |
| `concat` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/concat.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/concat.rs) | 1.18 | 1.26 | 1.01 | 0.40 | 0.02 |
| `count` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/count.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/count.rs) | 0.71 | 0.68 | 0.53 | 0.60 | 0.03 |
| `dijkstra` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/dijkstra.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/dijkstra.rs) | 0.92 | 1.07 | 1.02 | 0.40 | 0.11 |
| `distance` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/distance.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/distance.rs) | 1.35 | 1.02 | 0.95 | 0.40 | 0.05 |
| `dot` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/dot.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/dot.rs) | 0.93 | 1.00 | 0.94 | 0.40 | 0.02 |
| `edits` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/edits.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/edits.rs) | 1.05 | 1.00 | 0.99 | 0.40 | 0.06 |
| `errors` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/errors.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/errors.rs) | 1.00 | 1.03 | 0.98 | 0.25 | 0.02 |
| `fib` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/fib.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/fib.rs) | 1.14 | 0.95 | 0.83 | 0.50 | 0.06 |
| `filter` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/filter.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/filter.rs) | 0.69 | 0.85 | 1.01 | 0.40 | 0.03 |
| `flood` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/flood.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/flood.rs) | 1.44 | 1.31 | 0.98 | 0.60 | 0.17 |
| `format` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/format.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/format.rs) | 0.93 | 0.99 | 0.91 | 0.40 | 0.02 |
| `gcd` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/gcd.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/gcd.rs) | 0.67 | 1.02 | 0.80 | 0.25 | 0.02 |
| `groups` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/groups.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/groups.rs) | 0.80 | 0.77 | 1.94 | 0.60 | 0.03 |
| `harmonic` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/harmonic.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/harmonic.rs) | 1.00 | 1.00 | 0.81 | 0.20 | 0.02 |
| `hashes` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/hashes.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/hashes.rs) | 1.57 | 1.60 | 0.94 | 0.50 | 0.03 |
| `hello` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/hello.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/hello.rs) | 0.70 | 0.78 | 0.80 | 0.20 | 0.01 |
| `histogram` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/histogram.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/histogram.rs) | 1.24 | 1.04 | 0.94 | 0.60 | 0.03 |
| `insertion` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/insertion.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/insertion.rs) | 0.87 | 1.01 | 0.94 | 0.40 | 0.02 |
| `knapsack` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/knapsack.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/knapsack.rs) | 0.79 | 0.90 | 1.02 | 0.50 | 0.05 |
| `letters` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/letters.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/letters.rs) | 0.97 | 0.99 | 0.60 | 0.40 | 0.03 |
| `life` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/life.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/life.rs) | 1.42 | 1.21 | 0.91 | 0.60 | 0.05 |
| `lines` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/lines.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/lines.rs) | 1.24 | 1.45 | 1.10 | 0.60 | 0.04 |
| `linked` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/linked.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/linked.rs) | 0.10 | 0.20 | 0.84 | 0.50 | 0.03 |
| `lookups` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/lookups.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/lookups.rs) | 0.82 | 0.72 | 1.07 | 0.60 | 0.06 |
| `machine` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/machine.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/machine.rs) | 0.99 | 1.09 | 0.91 | 0.40 | 0.06 |
| `mandel` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/mandel.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/mandel.rs) | 1.00 | 1.00 | 0.80 | 0.25 | 0.02 |
| `mapped` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/mapped.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/mapped.rs) | 0.85 | 0.86 | 0.95 | 0.40 | 0.03 |
| `matmul` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/matmul.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/matmul.rs) | 0.18 | 0.31 | 0.97 | 0.40 | 0.02 |
| `members` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/members.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/members.rs) | 1.02 | 0.44 | 0.87 | 0.60 | 0.02 |
| `money` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/money.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/money.rs) | 0.84 | 0.86 | 0.87 | 0.40 | 0.02 |
| `names` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/names.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/names.rs) | 0.37 | 0.41 | 0.63 | 0.80 | 0.03 |
| `nbody` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/nbody.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/nbody.rs) | 0.98 | 1.03 | 0.94 | 0.40 | 0.05 |
| `newton` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/newton.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/newton.rs) | 1.00 | 1.00 | 0.81 | 0.20 | 0.02 |
| `parse` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/parse.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/parse.rs) | 0.95 | 1.02 | 0.75 | 0.40 | 0.05 |
| `particles` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/particles.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/particles.rs) | 1.10 | 1.00 | 0.94 | 0.40 | 0.02 |
| `paths` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/paths.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/paths.rs) | 0.87 | 0.81 | 0.79 | 0.80 | 0.05 |
| `pipeline` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/pipeline.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/pipeline.rs) | 1.12 | 1.20 | 1.02 | 0.50 | 0.03 |
| `points` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/points.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/points.rs) | 0.21 | 0.34 | 0.81 | 0.50 | 0.04 |
| `power` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/power.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/power.rs) | 1.17 | 1.02 | 0.80 | 0.25 | 0.02 |
| `primes` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/primes.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/primes.rs) | 1.00 | 1.00 | 0.80 | 0.25 | 0.02 |
| `print_floats` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/print_floats.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/print_floats.rs) | 0.44 | 0.46 | 0.89 | 0.20 | 0.01 |
| `print_ints` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/print_ints.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/print_ints.rs) | 0.27 | 0.33 | 0.88 | 0.20 | 0.01 |
| `quicksort` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/quicksort.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/quicksort.rs) | 1.21 | 1.05 | 0.98 | 0.40 | 0.06 |
| `raising` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/raising.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/raising.rs) | 0.61 | 0.65 | 1.02 | 0.40 | 0.02 |
| `records` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/records.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/records.rs) | 0.70 | 0.72 | 1.38 | 0.60 | 0.03 |
| `rows` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/rows.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/rows.rs) | 1.02 | 1.06 | 1.23 | 0.80 | 0.05 |
| `search` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/search.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/search.rs) | 0.74 | 0.79 | 1.01 | 0.50 | 0.02 |
| `shapes` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/shapes.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/shapes.rs) | 0.63 | 0.31 | 0.88 | 0.40 | 0.03 |
| `shout` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/shout.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/shout.rs) | 0.66 | 0.68 | 0.85 | 0.40 | 0.02 |
| `sieve` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/sieve.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/sieve.rs) | 0.73 | 0.83 | 0.98 | 0.50 | 0.02 |
| `sort` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/sort.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/sort.rs) | 0.83 | 0.84 | 0.84 | 0.60 | 0.03 |
| `split` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/split.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/split.rs) | 1.18 | 1.42 | 1.45 | 0.40 | 0.02 |
| `stack` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/stack.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/stack.rs) | 0.91 | 0.93 | 1.00 | 0.40 | 0.02 |
| `stencil` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/stencil.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/stencil.rs) | 0.94 | 1.00 | 0.95 | 0.40 | 0.02 |
| `sums` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/sums.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/sums.rs) | 1.12 | 1.02 | 0.95 | 0.40 | 0.03 |
| `total` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/total.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/total.rs) | 1.56 | 1.30 | 0.94 | 0.50 | 0.04 |
| `tree` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/tree.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/tree.rs) | 0.37 | 0.58 | 0.82 | 0.40 | 0.09 |
| `two_sum` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/two_sum.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/two_sum.rs) | 1.41 | 1.50 | 1.16 | 0.60 | 0.02 |
| `unique` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/unique.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/unique.rs) | 0.69 | 0.49 | 0.69 | 0.60 | 0.02 |
| `vowels` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/vowels.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/vowels.rs) | 0.88 | 1.05 | 0.97 | 0.40 | 0.04 |
| `waiting` [py](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/waiting.py) [rs](https://github.com/Liteykin/typhon/blob/2f80b064/tests/speed/small/waiting.rs) | 1.39 | 1.42 | 1.00 | 0.60 | 0.11 |
| **Mean of the realistic programs** | **1.42** | **1.40** | **1.06** | **1.02** | **0.31** |
| **Mean of the small programs** | **0.86** | **0.88** | **0.93** | **0.43** | **0.03** |

Measured on Neoverse-N2, 15 GB, Ubuntu 26.04.1 LTS with Ubuntu clang version 21.1.8 (6ubuntu1) and Rust 1.101.0.

## History

The means of the programs that are the same in all of these commits, which are 77. Cycles only compare on the same processor.

| Commit | Date | Processor | Instructions | Cycles | Memory | File size | Compiling |
| --- | --- | --- | --: | --: | --: | --: | --: |
| [`2f80b064`](https://github.com/Liteykin/typhon/commit/2f80b064) | 2027-01-02 | Neoverse-N2 | 0.912 | 0.933 | 0.949 | 0.488 | 0.044 |
| [`c50c5edf`](https://github.com/Liteykin/typhon/commit/c50c5edf) | 2027-01-01 | Neoverse-N2 | 0.912 | 0.931 | 0.949 | 0.488 | 0.044 |
| [`574b7820`](https://github.com/Liteykin/typhon/commit/574b7820) | 2027-01-01 | Neoverse-N2 | 0.912 | 0.931 | 0.949 | 0.488 | 0.044 |
| [`aa654a78`](https://github.com/Liteykin/typhon/commit/aa654a78) | 2026-12-31 | Neoverse-N2 | 0.915 | 0.933 | 0.950 | 0.488 | 0.045 |
| [`079996f3`](https://github.com/Liteykin/typhon/commit/079996f3) | 2026-12-31 | Neoverse-N2 | 0.963 | 0.970 | 0.950 | 0.488 | 0.044 |
| [`fcc0f986`](https://github.com/Liteykin/typhon/commit/fcc0f986) | 2026-12-31 | Neoverse-V3 | 0.963 | 0.976 | 0.950 | 0.488 | 0.044 |
| [`dab1f7fd`](https://github.com/Liteykin/typhon/commit/dab1f7fd) | 2026-12-31 | Neoverse-N2 | 0.963 | 0.970 | 0.949 | 0.488 | 0.044 |
| [`f43caec8`](https://github.com/Liteykin/typhon/commit/f43caec8) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.974 | 0.950 | 0.488 | 0.044 |
| [`88b3cea2`](https://github.com/Liteykin/typhon/commit/88b3cea2) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.972 | 0.950 | 0.488 | 0.044 |
| [`76e2484d`](https://github.com/Liteykin/typhon/commit/76e2484d) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.972 | 0.950 | 0.488 | 0.044 |
| [`51650416`](https://github.com/Liteykin/typhon/commit/51650416) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.971 | 0.951 | 0.488 | 0.044 |
| [`37e3f04b`](https://github.com/Liteykin/typhon/commit/37e3f04b) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.973 | 0.951 | 0.488 | 0.044 |
| [`f775c062`](https://github.com/Liteykin/typhon/commit/f775c062) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.971 | 0.951 | 0.488 | 0.044 |
| [`af07d4ca`](https://github.com/Liteykin/typhon/commit/af07d4ca) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.973 | 0.951 | 0.488 | 0.044 |
| [`93f713e8`](https://github.com/Liteykin/typhon/commit/93f713e8) | 2026-12-31 | Neoverse-N2 | 0.963 | 0.968 | 0.951 | 0.488 | 0.043 |
| [`0a964a1b`](https://github.com/Liteykin/typhon/commit/0a964a1b) | 2026-12-31 | Neoverse-N2 | 0.964 | 0.970 | 0.951 | 0.488 | 0.043 |
| [`5a6b6d78`](https://github.com/Liteykin/typhon/commit/5a6b6d78) | 2026-12-31 | Neoverse-V3 | 0.964 | 0.972 | 0.951 | 0.488 | 0.043 |
| [`02b4ab56`](https://github.com/Liteykin/typhon/commit/02b4ab56) | 2026-12-30 | Neoverse-V3 | 0.980 | 0.986 | 0.954 | 0.485 | 0.041 |
| [`40cb1369`](https://github.com/Liteykin/typhon/commit/40cb1369) | 2026-12-30 | Neoverse-N2 | 0.980 | 0.986 | 0.954 | 0.485 | 0.041 |
| [`db21255b`](https://github.com/Liteykin/typhon/commit/db21255b) | 2026-12-30 | Neoverse-N2 | 0.980 | 0.985 | 0.954 | 0.485 | 0.041 |
