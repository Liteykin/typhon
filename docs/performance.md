# Performance

The same programs with Typhon, in Rust and on CPython. A script measures all of this and writes this page. Every
program it knows is on it, also those where Typhon loses. The computer has nothing else to do then. GitHub measures
what gets merged on a computer that others use too, so [its
table](https://github.com/Liteykin/typhon/blob/metrics/speed.md) shows what a change did, and this page how fast
Typhon is.

| | |
|---|---|
| Computer | Apple M2 Pro, 16 GB, macOS 27.3 |
| Date | 2026-12-31, with a load of 1.6 |
| Typhon | 0.2.0, with Apple clang version 21.0.0 (clang-2100.5.3.3) |
| Rust | 1.101.0, `--edition=2024 -Copt-level=3 -Ccodegen-units=1 -Cpanic=abort -Clto=fat -Cstrip=symbols` |
| CPython | 3.15.3 |

## In short

Rust is 1, and less is better. These are geometric means.

**Realistic programs** (12): [`chess`](../tests/speed/large/chess.py), [`documents`](../tests/speed/large/documents.py), [`interpreter`](../tests/speed/large/interpreter.py), [`learning`](../tests/speed/large/learning.py), [`logs`](../tests/speed/large/logs.py), [`markdown`](../tests/speed/large/markdown.py), [`orders`](../tests/speed/large/orders.py), [`packing`](../tests/speed/large/packing.py), [`patterns`](../tests/speed/large/patterns.py), [`rays`](../tests/speed/large/rays.py), [`routes`](../tests/speed/large/routes.py), [`sheet`](../tests/speed/large/sheet.py)

|  | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| Rust | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| Rust that checks for overflow | 1.02 | 1.02 | 1.02 | 0.96 | 1.00 |
| `typhon build` | 1.22 | 1.22 | 1.46 | 1.07 | 1.02 |
| `typhon run`, with compiling | 1.58 | 1.58 | 1.85 | 3.79 | – |
| CPython | 18.5 | 18.4 | 23.0 | 3.28 | – |

**Small programs** (66): one thing each, [all listed below](#small-programs)

|  | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| Rust | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| Rust that checks for overflow | 1.02 | 1.04 | 1.07 | 1.00 | 1.00 |
| `typhon build` | 0.79 | 0.77 | 0.82 | 1.02 | 0.40 |
| `typhon build --strict` | 0.79 | 0.77 | 0.83 | 1.02 | 0.38 |
| `typhon run`, with compiling | 1.17 | 1.20 | 1.32 | 4.97 | – |
| CPython | 17.3 | 18.5 | 28.7 | 3.84 | – |

`typhon build` needs over 5 % more cycles than Rust in 15 of 78 programs, most in
`documents` (2.70), `sheet` (1.77), `chunks` (1.49), `packing` (1.47), `waiting` (1.39), `chess` (1.32), `orders` (1.28), `learning` (1.26).

Compiling one program, the median of all:

| | |
|---|--:|
| `typhon check` | 5.2 ms |
| `typhon build` | 62.1 ms |
| `rustc -O` | 120 ms |
| `rustc` with the options above | 1.29 s |

## Realistic programs

Each one does a whole job, and mixes classes, texts, dictionaries and recursion as everyday code does. They were
written for this comparison, once in Python and once in Rust, and none is taken from an existing project.

What each program does, and how long it takes:

| Program |  | Rust | `typhon build` | `typhon run`, with compiling | CPython | CPython / `typhon build` |
| --- | --- | --: | --: | --: | --: | --: |
| `chess` [py](../tests/speed/large/chess.py) [rs](../tests/speed/large/chess.rs) | Counts the positions that a game of chess can reach from a few boards, by playing every legal move. | 57.9 ms | 76.3 ms | 170 ms | 3.24 s | **42.4** |
| `documents` [py](../tests/speed/large/documents.py) [rs](../tests/speed/large/documents.rs) | A reader and a writer for JSON, tried on a large generated document. | 128 ms | 342 ms | 377 ms | 2.56 s | **7.49** |
| `interpreter` [py](../tests/speed/large/interpreter.py) [rs](../tests/speed/large/interpreter.rs) | An interpreter for a small language: it reads a program into a tree, and walks the tree to run it. | 133 ms | 85.0 ms | 97.4 ms | 3.11 s | **36.6** |
| `learning` [py](../tests/speed/large/learning.py) [rs](../tests/speed/large/learning.rs) | A small neural network that learns the shape of a ring, with values that know how they were computed. | 357 ms | 447 ms | 460 ms | 2.70 s | **6.05** |
| `logs` [py](../tests/speed/large/logs.py) [rs](../tests/speed/large/logs.rs) | Reads the log of a web server, and collects what was asked for, how long it took and what went wrong. | 364 ms | 440 ms | 497 ms | 2.45 s | **5.58** |
| `markdown` [py](../tests/speed/large/markdown.py) [rs](../tests/speed/large/markdown.rs) | Turns a subset of Markdown into HTML: headings, lists, quotes, code, tables, emphasis and links. | 212 ms | 263 ms | 284 ms | 2.44 s | **9.27** |
| `orders` [py](../tests/speed/large/orders.py) [rs](../tests/speed/large/orders.rs) | A shop: takes orders, works out discounts, taxes and postage, keeps the stock, and reports what was sold. | 111 ms | 142 ms | 175 ms | 2.14 s | **15.0** |
| `packing` [py](../tests/speed/large/packing.py) [rs](../tests/speed/large/packing.rs) | Packs data with LZ77 and Huffman codes into bits, and unpacks it again. | 72.2 ms | 106 ms | 140 ms | 2.61 s | **24.6** |
| `patterns` [py](../tests/speed/large/patterns.py) [rs](../tests/speed/large/patterns.rs) | A small engine for regular expressions, which follows all ways through a pattern at the same time. | 224 ms | 198 ms | 250 ms | 3.43 s | **17.3** |
| `rays` [py](../tests/speed/large/rays.py) [rs](../tests/speed/large/rays.rs) | Draws mirroring balls on a chequered floor, by following the light from the eye back to its source. | 30.4 ms | 24.7 ms | 42.2 ms | 2.47 s | **99.7** |
| `routes` [py](../tests/speed/large/routes.py) [rs](../tests/speed/large/routes.rs) | Finds the best ways across a map with hills, forests, lakes and roads, once with Dijkstra and once with A*. | 216 ms | 234 ms | 356 ms | 2.57 s | **11.0** |
| `sheet` [py](../tests/speed/large/sheet.py) [rs](../tests/speed/large/sheet.rs) | A spreadsheet: formulas over cells and ranges, where a change computes only the cells that depend on it. | 314 ms | 570 ms | 633 ms | 3.09 s | **5.42** |

`typhon build` / Rust:

| Program | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| `chess` | 76.3 ms / 57.9 ms = **1.32** | 263M / 199M = **1.32** | 1.4G / 1.1G = **1.28** | 1.3M / 1.3M = **1.03** | 373k / 319k = **1.17** |
| `documents` | 342 ms / 128 ms = **2.67** | 1.2G / 441M = **2.70** | 5.6G / 2.2G = **2.53** | 41.6M / 31.5M = **1.32** | 440k / 369k = **1.19** |
| `interpreter` | 85.0 ms / 133 ms = **0.64** | 293M / 463M = **0.63** | 1.6G / 2.3G = **0.73** | 1.3M / 1.2M = **1.05** | 318k / 319k = **1.00** |
| `learning` | 447 ms / 357 ms = **1.25** | 1.6G / 1.2G = **1.26** | 6.3G / 5.5G = **1.14** | 2.0M / 1.6M = **1.26** | 265k / 336k = **0.79** |
| `logs` | 440 ms / 364 ms = **1.21** | 1.5G / 1.3G = **1.20** | 7.2G / 5.5G = **1.33** | 161M / 100M = **1.60** | 449k / 402k = **1.12** |
| `markdown` | 263 ms / 212 ms = **1.24** | 914M / 736M = **1.24** | 3.3G / 2.3G = **1.42** | 46.2M / 35.8M = **1.29** | 263k / 319k = **0.82** |
| `orders` | 142 ms / 111 ms = **1.29** | 483M / 379M = **1.28** | 2.5G / 1.6G = **1.52** | 100M / 105M = **0.96** | 447k / 369k = **1.21** |
| `packing` | 106 ms / 72.2 ms = **1.47** | 360M / 246M = **1.47** | 1.8G / 1.0G = **1.80** | 34.6M / 32.4M = **1.07** | 392k / 319k = **1.23** |
| `patterns` | 198 ms / 224 ms = **0.88** | 670M / 776M = **0.86** | 4.5G / 4.7G = **0.95** | 2.1M / 2.2M = **0.94** | 368k / 336k = **1.10** |
| `rays` | 24.7 ms / 30.4 ms = **0.81** | 81.4M / 102M = **0.80** | 428M / 333M = **1.28** | 1.2M / 1.2M = **0.99** | 174k / 303k = **0.57** |
| `routes` | 234 ms / 216 ms = **1.08** | 808M / 743M = **1.09** | 2.7G / 1.4G = **1.95** | 4.1M / 5.5M = **0.75** | 302k / 319k = **0.95** |
| `sheet` | 570 ms / 314 ms = **1.82** | 1.9G / 1.1G = **1.77** | 11.8G / 4.0G = **2.96** | 2.4M / 2.7M = **0.90** | 477k / 352k = **1.35** |

## Small programs

Each one is about a single thing, so they show what is fast and what isn't.

What each program does, and how long it takes:

| Program |  | Rust | `typhon build` | `typhon run`, with compiling | CPython | CPython / `typhon build` |
| --- | --- | --: | --: | --: | --: | --: |
| `ackermann` [py](../tests/speed/small/ackermann.py) [rs](../tests/speed/small/ackermann.rs) | Calls that go very deep and do almost nothing else. | 123 ms | 57.3 ms | 63.6 ms | 1.51 s | **26.4** |
| `append` [py](../tests/speed/small/append.py) [rs](../tests/speed/small/append.rs) | Fills an empty list again and again. | 45.1 ms | 35.0 ms | 68.0 ms | 1.18 s | **33.8** |
| `chunks` [py](../tests/speed/small/chunks.py) [rs](../tests/speed/small/chunks.rs) | Many small `bytes`, one after the other. | 121 ms | 186 ms | 181 ms | 756 ms | **4.06** |
| `circles` [py](../tests/speed/small/circles.py) [rs](../tests/speed/small/circles.rs) | Pairs of objects that own each other: only a search for circles can give them back. | 115 ms | 121 ms | 128 ms | 1.05 s | **8.62** |
| `closures` [py](../tests/speed/small/closures.py) [rs](../tests/speed/small/closures.rs) | Functions that remember something, called in a hot loop without knowing which one it is. | 14.4 ms | 14.8 ms | 20.0 ms | 649 ms | **43.8** |
| `collatz` [py](../tests/speed/small/collatz.py) [rs](../tests/speed/small/collatz.rs) | Which number needs the most steps to get to 1 when it is halved, or tripled plus one. | 38.2 ms | 43.3 ms | 55.5 ms | 1.78 s | **41.0** |
| `concat` [py](../tests/speed/small/concat.py) [rs](../tests/speed/small/concat.rs) | A text of two million letters that grows bit by bit. | 21.0 ms | 21.4 ms | 71.1 ms | 1.06 s | **49.5** |
| `count` [py](../tests/speed/small/count.py) [rs](../tests/speed/small/count.rs) | Counts words in a dictionary. | 15.3 ms | 10.5 ms | 14.6 ms | 73.3 ms | **6.96** |
| `dijkstra` [py](../tests/speed/small/dijkstra.py) [rs](../tests/speed/small/dijkstra.rs) | The shortest ways through a graph, with a heap of tuples in a list. | 78.8 ms | 62.4 ms | 77.3 ms | 1.42 s | **22.7** |
| `distance` [py](../tests/speed/small/distance.py) [rs](../tests/speed/small/distance.rs) | How many letters to change to get from one text to another, with a single row of the table. | 20.6 ms | 11.6 ms | 24.0 ms | 530 ms | **45.8** |
| `dot` [py](../tests/speed/small/dot.py) [rs](../tests/speed/small/dot.rs) | The product of two vectors. | 45.1 ms | 45.3 ms | 48.6 ms | 1.27 s | **28.1** |
| `edits` [py](../tests/speed/small/edits.py) [rs](../tests/speed/small/edits.rs) | How many letters to change to get from one text to another, with a table of lists. | 34.2 ms | 33.8 ms | 40.6 ms | 924 ms | **27.3** |
| `errors` [py](../tests/speed/small/errors.py) [rs](../tests/speed/small/errors.rs) | Exceptions that are raised and caught often, with a text and an attribute of their own. | 9.4 ms | 9.3 ms | 13.8 ms | 624 ms | **67.0** |
| `fib` [py](../tests/speed/small/fib.py) [rs](../tests/speed/small/fib.rs) | The numbers of Fibonacci with two calls each: how much a call costs. | 26.7 ms | 17.8 ms | 25.3 ms | 668 ms | **37.6** |
| `filter` [py](../tests/speed/small/filter.py) [rs](../tests/speed/small/filter.rs) | A comprehension that takes some items of a list. | 15.3 ms | 18.6 ms | 27.1 ms | 246 ms | **13.3** |
| `flood` [py](../tests/speed/small/flood.py) [rs](../tests/speed/small/flood.rs) | How far each place of a field is from a corner, with a `deque` of the places to go on from. | 15.9 ms | 17.4 ms | 40.5 ms | 907 ms | **52.2** |
| `format` [py](../tests/speed/small/format.py) [rs](../tests/speed/small/format.rs) | Numbers in three formats in an f-string. | 176 ms | 133 ms | 163 ms | 522 ms | **3.92** |
| `gcd` [py](../tests/speed/small/gcd.py) [rs](../tests/speed/small/gcd.rs) | The greatest common divisor by dividing again and again. | 21.8 ms | 21.8 ms | 25.0 ms | 207 ms | **9.50** |
| `groups` [py](../tests/speed/small/groups.py) [rs](../tests/speed/small/groups.rs) | Lists in a dictionary, made by `setdefault`. | 14.9 ms | 10.5 ms | 14.2 ms | 86.8 ms | **8.25** |
| `harmonic` [py](../tests/speed/small/harmonic.py) [rs](../tests/speed/small/harmonic.rs) | Adds up 1 / 1, 1 / 2, 1 / 3 and so on. | 20.4 ms | 19.8 ms | 22.5 ms | 762 ms | **38.5** |
| `hashes` [py](../tests/speed/small/hashes.py) [rs](../tests/speed/small/hashes.rs) | Hashes and random numbers: masks, shifts and products that nearly fill a register. | 39.8 ms | 39.4 ms | 60.2 ms | 6.74 s | **171** |
| `hello` [py](../tests/speed/small/hello.py) [rs](../tests/speed/small/hello.rs) | Prints one line: how long it takes to start. | 3.8 ms | 2.5 ms | 7.4 ms | 17.7 ms | **7.11** |
| `histogram` [py](../tests/speed/small/histogram.py) [rs](../tests/speed/small/histogram.rs) | Counts numbers in a dictionary with keys all over the place. | 29.8 ms | 22.2 ms | 27.2 ms | 516 ms | **23.2** |
| `insertion` [py](../tests/speed/small/insertion.py) [rs](../tests/speed/small/insertion.rs) | Sorts a list by moving each number down to its place. | 17.2 ms | 13.3 ms | 16.3 ms | 1.55 s | **117** |
| `knapsack` [py](../tests/speed/small/knapsack.py) [rs](../tests/speed/small/knapsack.rs) | What fits into a bag, with a table that each thing changes. | 25.6 ms | 23.5 ms | 49.6 ms | 1.90 s | **80.9** |
| `letters` [py](../tests/speed/small/letters.py) [rs](../tests/speed/small/letters.rs) | Texts letter by letter: turned around, compared, replaced and searched. | 54.0 ms | 29.6 ms | 37.2 ms | 176 ms | **5.94** |
| `life` [py](../tests/speed/small/life.py) [rs](../tests/speed/small/life.rs) | Conway's game of life on a field without borders: sets and dictionaries of tuples. | 20.7 ms | 21.5 ms | 26.6 ms | 94.4 ms | **4.39** |
| `lines` [py](../tests/speed/small/lines.py) [rs](../tests/speed/small/lines.rs) | Writes a text file and reads it line by line. | 125 ms | 129 ms | 124 ms | 312 ms | **2.42** |
| `linked` [py](../tests/speed/small/linked.py) [rs](../tests/speed/small/linked.rs) | Builds a linked list and turns it around. | 47.2 ms | 32.1 ms | 36.5 ms | 284 ms | **8.83** |
| `lookups` [py](../tests/speed/small/lookups.py) [rs](../tests/speed/small/lookups.rs) | Failures of Python itself, caught in a loop: a missing key, a bad number, a far index. | 15.1 ms | 11.0 ms | 17.3 ms | 614 ms | **55.9** |
| `machine` [py](../tests/speed/small/machine.py) [rs](../tests/speed/small/machine.rs) | A small interpreter: a chain of comparisons for each step, and a stack in a list. | 44.4 ms | 40.2 ms | 50.8 ms | 1.68 s | **41.7** |
| `mandel` [py](../tests/speed/small/mandel.py) [rs](../tests/speed/small/mandel.rs) | How fast each point of the Mandelbrot set escapes. | 16.8 ms | 16.6 ms | 22.1 ms | 340 ms | **20.4** |
| `mapped` [py](../tests/speed/small/mapped.py) [rs](../tests/speed/small/mapped.rs) | `map`, `filter`, `sorted` with a key and `sum`, one after the other. | 32.5 ms | 26.7 ms | 58.7 ms | 2.03 s | **76.0** |
| `matmul` [py](../tests/speed/small/matmul.py) [rs](../tests/speed/small/matmul.rs) | Multiplies two matrices that are lists of lists. | 18.9 ms | 8.5 ms | 26.1 ms | 688 ms | **80.9** |
| `members` [py](../tests/speed/small/members.py) [rs](../tests/speed/small/members.rs) | What two sets have in common, and whether a number is in them. | 77.7 ms | 29.7 ms | 33.0 ms | 61.7 ms | **2.08** |
| `money` [py](../tests/speed/small/money.py) [rs](../tests/speed/small/money.rs) | Lines with amounts of money, joined into one text. | 98.5 ms | 77.3 ms | 87.4 ms | 286 ms | **3.70** |
| `names` [py](../tests/speed/small/names.py) [rs](../tests/speed/small/names.rs) | Makes and sorts many texts. | 105 ms | 43.4 ms | 46.8 ms | 226 ms | **5.22** |
| `nbody` [py](../tests/speed/small/nbody.py) [rs](../tests/speed/small/nbody.rs) | Planets that attract each other: arithmetic with attributes of objects. | 15.4 ms | 14.8 ms | 30.1 ms | 1.74 s | **117** |
| `newton` [py](../tests/speed/small/newton.py) [rs](../tests/speed/small/newton.rs) | Square roots by better and better guesses. | 9.6 ms | 8.9 ms | 24.7 ms | 326 ms | **36.5** |
| `parse` [py](../tests/speed/small/parse.py) [rs](../tests/speed/small/parse.rs) | Splits a text at its commas and reads the numbers. | 36.5 ms | 35.2 ms | 37.8 ms | 256 ms | **7.27** |
| `particles` [py](../tests/speed/small/particles.py) [rs](../tests/speed/small/particles.rs) | Data classes with vectors in them, made anew in each step. | 5.0 ms | 5.2 ms | 10.5 ms | 706 ms | **136** |
| `paths` [py](../tests/speed/small/paths.py) [rs](../tests/speed/small/paths.rs) | The shortest way through a field with walls, with tuples as keys of a dictionary. | 5.6 ms | 5.1 ms | 9.3 ms | 26.2 ms | **5.13** |
| `pipeline` [py](../tests/speed/small/pipeline.py) [rs](../tests/speed/small/pipeline.rs) | Generators that feed each other, which only exist while the program is written. | 22.6 ms | 22.6 ms | 33.0 ms | 2.49 s | **110** |
| `points` [py](../tests/speed/small/points.py) [rs](../tests/speed/small/points.rs) | Many small objects that are made, changed, compared and thrown away. | 35.5 ms | 15.6 ms | 20.9 ms | 379 ms | **24.3** |
| `power` [py](../tests/speed/small/power.py) [rs](../tests/speed/small/power.rs) | Powers modulo a prime number, by squaring. | 14.6 ms | 14.5 ms | 16.2 ms | 458 ms | **31.6** |
| `primes` [py](../tests/speed/small/primes.py) [rs](../tests/speed/small/primes.rs) | Finds primes by trying all divisors. | 15.4 ms | 13.8 ms | 17.4 ms | 377 ms | **27.3** |
| `print_floats` [py](../tests/speed/small/print_floats.py) [rs](../tests/speed/small/print_floats.rs) | Prints many floats. | 23.2 ms | 15.4 ms | 18.3 ms | 166 ms | **10.8** |
| `print_ints` [py](../tests/speed/small/print_ints.py) [rs](../tests/speed/small/print_ints.rs) | Prints many whole numbers. | 44.7 ms | 12.9 ms | 16.4 ms | 398 ms | **30.7** |
| `quicksort` [py](../tests/speed/small/quicksort.py) [rs](../tests/speed/small/quicksort.rs) | Sorts a list with Quicksort, written by hand. | 60.7 ms | 62.9 ms | 81.4 ms | 1.16 s | **18.5** |
| `raising` [py](../tests/speed/small/raising.py) [rs](../tests/speed/small/raising.rs) | An exception with a message that is made each time, and passes through some functions. | 16.1 ms | 8.7 ms | 12.5 ms | 358 ms | **41.2** |
| `records` [py](../tests/speed/small/records.py) [rs](../tests/speed/small/records.rs) | Sorts records by a key with two parts, and by one that is a text. | 56.0 ms | 35.2 ms | 38.6 ms | 293 ms | **8.32** |
| `rows` [py](../tests/speed/small/rows.py) [rs](../tests/speed/small/rows.rs) | Reads a table from text, changes it, and writes it again. | 81.3 ms | 52.0 ms | 58.3 ms | 200 ms | **3.84** |
| `search` [py](../tests/speed/small/search.py) [rs](../tests/speed/small/search.rs) | Looks for numbers in a sorted list by halving it. | 79.8 ms | 71.5 ms | 114 ms | 2.44 s | **34.1** |
| `shapes` [py](../tests/speed/small/shapes.py) [rs](../tests/speed/small/shapes.rs) | A small class hierarchy, and calls that depend on the class of each object. | 12.9 ms | 6.3 ms | 12.4 ms | 377 ms | **59.6** |
| `shout` [py](../tests/speed/small/shout.py) [rs](../tests/speed/small/shout.rs) | Builds a text in capitals, letter by letter. | 32.6 ms | 22.1 ms | 97.8 ms | 1.79 s | **80.9** |
| `sieve` [py](../tests/speed/small/sieve.py) [rs](../tests/speed/small/sieve.rs) | The sieve of Eratosthenes, a list with a bool for each number. | 23.9 ms | 21.5 ms | 28.0 ms | 771 ms | **35.9** |
| `sort` [py](../tests/speed/small/sort.py) [rs](../tests/speed/small/sort.rs) | `sorted` of random numbers. | 29.4 ms | 22.5 ms | 26.2 ms | 400 ms | **17.7** |
| `split` [py](../tests/speed/small/split.py) [rs](../tests/speed/small/split.rs) | Splits a text into words and joins them again. | 73.3 ms | 63.3 ms | 67.4 ms | 290 ms | **4.59** |
| `stack` [py](../tests/speed/small/stack.py) [rs](../tests/speed/small/stack.rs) | A stack in a class, with a method for each step. | 25.4 ms | 24.8 ms | 37.3 ms | 3.07 s | **124** |
| `stencil` [py](../tests/speed/small/stencil.py) [rs](../tests/speed/small/stencil.rs) | The mean of each item and its neighbours, over and over. | 15.7 ms | 15.4 ms | 42.8 ms | 3.16 s | **205** |
| `total` [py](../tests/speed/small/total.py) [rs](../tests/speed/small/total.rs) | Adds up a list. | 10.4 ms | 10.2 ms | 37.4 ms | 1.06 s | **103** |
| `tree` [py](../tests/speed/small/tree.py) [rs](../tests/speed/small/tree.rs) | Builds a binary tree and counts its nodes. | 53.6 ms | 36.5 ms | 41.8 ms | 561 ms | **15.4** |
| `two_sum` [py](../tests/speed/small/two_sum.py) [rs](../tests/speed/small/two_sum.rs) | Pairs with a certain sum, found with a dictionary. | 91.2 ms | 76.0 ms | 79.5 ms | 184 ms | **2.42** |
| `unique` [py](../tests/speed/small/unique.py) [rs](../tests/speed/small/unique.rs) | Finds what comes more than once, with sets of numbers and of texts. | 143 ms | 69.9 ms | 73.1 ms | 137 ms | **1.96** |
| `vowels` [py](../tests/speed/small/vowels.py) [rs](../tests/speed/small/vowels.rs) | Counts the vowels of a text with `in`. | 95.9 ms | 54.4 ms | 125 ms | 1.65 s | **30.2** |
| `waiting` [py](../tests/speed/small/waiting.py) [rs](../tests/speed/small/waiting.rs) | A queue that a `deque` keeps: numbers come in at one end and leave at the other. | 32.0 ms | 45.1 ms | 51.3 ms | 1.61 s | **35.7** |

`typhon build` / Rust:

| Program | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| `ackermann` | 57.3 ms / 123 ms = **0.46** | 196M / 421M = **0.46** | 386M / 317M = **1.22** | 1.2M / 1.1M = **1.01** | 116k / 302k = **0.38** |
| `append` | 35.0 ms / 45.1 ms = **0.78** | 112M / 147M = **0.76** | 652M / 849M = **0.77** | 1.2M / 1.3M = **0.95** | 117k / 302k = **0.39** |
| `chunks` | 186 ms / 121 ms = **1.53** | 617M / 415M = **1.49** | 2.8G / 2.6G = **1.08** | 1.3M / 1.2M = **1.08** | 117k / 302k = **0.39** |
| `circles` | 121 ms / 115 ms = **1.05** | 408M / 387M = **1.05** | 2.1G / 2.5G = **0.83** | 2.6M / 1.2M = **2.23** | 76.1k / 302k = **0.25** |
| `closures` | 14.8 ms / 14.4 ms = **1.03** | 47.1M / 45.5M = **1.03** | 178M / 220M = **0.81** | 1.2M / 1.2M = **1.00** | 136k / 302k = **0.45** |
| `collatz` | 43.3 ms / 38.2 ms = **1.14** | 138M / 127M = **1.09** | 229M / 267M = **0.86** | 1.2M / 1.2M = **0.99** | 98.8k / 302k = **0.33** |
| `concat` | 21.4 ms / 21.0 ms = **1.02** | 69.7M / 68.8M = **1.01** | 427M / 429M = **1.00** | 5.0M / 3.5M = **1.44** | 117k / 302k = **0.39** |
| `count` | 10.5 ms / 15.3 ms = **0.69** | 28.7M / 49.1M = **0.59** | 160M / 221M = **0.72** | 2.3M / 2.5M = **0.93** | 193k / 303k = **0.64** |
| `dijkstra` | 62.4 ms / 78.8 ms = **0.79** | 213M / 257M = **0.83** | 403M / 423M = **0.95** | 9.1M / 8.3M = **1.10** | 136k / 303k = **0.45** |
| `distance` | 11.6 ms / 20.6 ms = **0.56** | 34.7M / 37.1M = **0.94** | 125M / 98.2M = **1.27** | 1.2M / 1.2M = **0.97** | 136k / 302k = **0.45** |
| `dot` | 45.3 ms / 45.1 ms = **1.00** | 154M / 154M = **1.00** | 149M / 170M = **0.88** | 1.4M / 1.4M = **1.02** | 133k / 319k = **0.42** |
| `edits` | 33.8 ms / 34.2 ms = **0.99** | 114M / 115M = **0.99** | 357M / 347M = **1.03** | 8.5M / 8.6M = **0.99** | 153k / 303k = **0.51** |
| `errors` | 9.3 ms / 9.4 ms = **0.99** | 25.1M / 25.9M = **0.97** | 55.3M / 57.8M = **0.96** | 1.3M / 1.1M = **1.11** | 55.4k / 302k = **0.18** |
| `fib` | 17.8 ms / 26.7 ms = **0.67** | 57.9M / 89.5M = **0.65** | 311M / 283M = **1.10** | 1.1M / 1.2M = **0.97** | 116k / 302k = **0.38** |
| `filter` | 18.6 ms / 15.3 ms = **1.21** | 59.5M / 49.3M = **1.21** | 191M / 272M = **0.70** | 2.4M / 2.4M = **0.99** | 117k / 302k = **0.39** |
| `flood` | 17.4 ms / 15.9 ms = **1.09** | 54.5M / 50.5M = **1.08** | 262M / 187M = **1.40** | 23.8M / 23.1M = **1.03** | 174k / 303k = **0.58** |
| `format` | 133 ms / 176 ms = **0.75** | 461M / 601M = **0.77** | 2.3G / 3.4G = **0.68** | 1.2M / 1.2M = **1.01** | 152k / 319k = **0.48** |
| `gcd` | 21.8 ms / 21.8 ms = **1.00** | 72.1M / 71.4M = **1.01** | 49.8M / 72.2M = **0.69** | 1.1M / 1.2M = **0.99** | 36.5k / 302k = **0.12** |
| `groups` | 10.5 ms / 14.9 ms = **0.71** | 29.7M / 47.8M = **0.62** | 152M / 203M = **0.75** | 5.0M / 5.1M = **0.98** | 230k / 303k = **0.76** |
| `harmonic` | 19.8 ms / 20.4 ms = **0.97** | 65.4M / 66.7M = **0.98** | 76.0M / 79.0M = **0.96** | 1.1M / 1.2M = **0.97** | 53.2k / 319k = **0.17** |
| `hashes` | 39.4 ms / 39.8 ms = **0.99** | 134M / 135M = **0.99** | 262M / 143M = **1.83** | 1.1M / 1.2M = **0.99** | 135k / 302k = **0.45** |
| `hello` | 2.5 ms / 3.8 ms = **0.66** | 4.4M / 5.1M = **0.86** | 10.9M / 13.8M = **0.79** | 1.1M / 1.2M = **0.99** | 36.6k / 302k = **0.12** |
| `histogram` | 22.2 ms / 29.8 ms = **0.75** | 71.0M / 100.0M = **0.71** | 364M / 299M = **1.22** | 1.8M / 1.9M = **0.96** | 212k / 303k = **0.70** |
| `insertion` | 13.3 ms / 17.2 ms = **0.77** | 41.8M / 56.1M = **0.74** | 266M / 305M = **0.87** | 1.4M / 1.3M = **1.01** | 117k / 302k = **0.39** |
| `knapsack` | 23.5 ms / 25.6 ms = **0.92** | 78.4M / 85.5M = **0.92** | 412M / 574M = **0.72** | 2.1M / 2.0M = **1.05** | 135k / 303k = **0.45** |
| `letters` | 29.6 ms / 54.0 ms = **0.55** | 99.4M / 181M = **0.55** | 512M / 1.1G = **0.45** | 3.2M / 4.1M = **0.79** | 136k / 302k = **0.45** |
| `life` | 21.5 ms / 20.7 ms = **1.04** | 70.7M / 67.8M = **1.04** | 244M / 174M = **1.40** | 2.9M / 2.6M = **1.09** | 229k / 303k = **0.76** |
| `lines` | 129 ms / 125 ms = **1.03** | 438M / 433M = **1.01** | 2.0G / 2.3G = **0.85** | 1.6M / 1.2M = **1.28** | 196k / 303k = **0.65** |
| `linked` | 32.1 ms / 47.2 ms = **0.68** | 106M / 161M = **0.66** | 662M / 728M = **0.91** | 1.8M / 1.7M = **1.08** | 118k / 302k = **0.39** |
| `lookups` | 11.0 ms / 15.1 ms = **0.73** | 32.4M / 48.5M = **0.67** | 201M / 237M = **0.85** | 1.3M / 1.2M = **1.12** | 212k / 303k = **0.70** |
| `machine` | 40.2 ms / 44.4 ms = **0.91** | 137M / 151M = **0.90** | 601M / 610M = **0.99** | 1.2M / 1.2M = **1.03** | 137k / 302k = **0.45** |
| `mandel` | 16.6 ms / 16.8 ms = **0.99** | 53.8M / 54.3M = **0.99** | 82.8M / 85.8M = **0.97** | 1.1M / 1.2M = **0.99** | 36.5k / 302k = **0.12** |
| `mapped` | 26.7 ms / 32.5 ms = **0.82** | 88.3M / 110M = **0.80** | 415M / 489M = **0.85** | 4.1M / 4.2M = **0.97** | 117k / 302k = **0.39** |
| `matmul` | 8.5 ms / 18.9 ms = **0.45** | 19.4M / 60.2M = **0.32** | 71.6M / 423M = **0.17** | 3.7M / 3.6M = **1.01** | 133k / 319k = **0.42** |
| `members` | 29.7 ms / 77.7 ms = **0.38** | 96.6M / 267M = **0.36** | 607M / 589M = **1.03** | 6.1M / 5.3M = **1.16** | 212k / 303k = **0.70** |
| `money` | 77.3 ms / 98.5 ms = **0.78** | 261M / 333M = **0.78** | 1.2G / 1.7G = **0.70** | 9.5M / 11.1M = **0.86** | 154k / 319k = **0.48** |
| `names` | 43.4 ms / 105 ms = **0.41** | 142M / 351M = **0.40** | 565M / 1.6G = **0.36** | 19.0M / 23.8M = **0.80** | 232k / 302k = **0.77** |
| `nbody` | 14.8 ms / 15.4 ms = **0.96** | 47.8M / 47.7M = **1.00** | 154M / 164M = **0.94** | 1.2M / 1.2M = **1.03** | 133k / 319k = **0.42** |
| `newton` | 8.9 ms / 9.6 ms = **0.93** | 22.6M / 23.2M = **0.97** | 30.0M / 33.1M = **0.91** | 1.1M / 1.2M = **0.97** | 53.2k / 319k = **0.17** |
| `parse` | 35.2 ms / 36.5 ms = **0.97** | 110M / 121M = **0.91** | 626M / 637M = **0.98** | 26.4M / 32.7M = **0.81** | 155k / 302k = **0.51** |
| `particles` | 5.2 ms / 5.0 ms = **1.04** | 8.8M / 8.8M = **1.00** | 44.7M / 44.0M = **1.02** | 1.2M / 1.2M = **1.04** | 133k / 319k = **0.42** |
| `paths` | 5.1 ms / 5.6 ms = **0.90** | 9.3M / 10.9M = **0.85** | 31.5M / 35.9M = **0.88** | 3.0M / 3.7M = **0.83** | 249k / 303k = **0.82** |
| `pipeline` | 22.6 ms / 22.6 ms = **1.00** | 74.5M / 75.1M = **0.99** | 377M / 339M = **1.11** | 1.2M / 1.2M = **1.06** | 117k / 302k = **0.39** |
| `points` | 15.6 ms / 35.5 ms = **0.44** | 48.8M / 115M = **0.43** | 264M / 741M = **0.36** | 5.2M / 3.7M = **1.43** | 135k / 302k = **0.45** |
| `power` | 14.5 ms / 14.6 ms = **0.99** | 44.9M / 46.3M = **0.97** | 70.9M / 69.0M = **1.03** | 1.2M / 1.2M = **1.00** | 36.5k / 302k = **0.12** |
| `primes` | 13.8 ms / 15.4 ms = **0.89** | 43.0M / 47.3M = **0.91** | 113M / 117M = **0.97** | 1.2M / 1.1M = **1.01** | 36.5k / 302k = **0.12** |
| `print_floats` | 15.4 ms / 23.2 ms = **0.66** | 44.7M / 75.7M = **0.59** | 145M / 335M = **0.43** | 1.2M / 1.1M = **1.06** | 53.2k / 319k = **0.17** |
| `print_ints` | 12.9 ms / 44.7 ms = **0.29** | 38.4M / 147M = **0.26** | 190M / 775M = **0.24** | 1.2M / 1.2M = **1.06** | 36.5k / 302k = **0.12** |
| `quicksort` | 62.9 ms / 60.7 ms = **1.04** | 216M / 207M = **1.04** | 296M / 256M = **1.16** | 11.4M / 11.4M = **1.00** | 135k / 302k = **0.45** |
| `raising` | 8.7 ms / 16.1 ms = **0.54** | 22.6M / 51.2M = **0.44** | 138M / 324M = **0.43** | 1.3M / 1.2M = **1.10** | 117k / 302k = **0.39** |
| `records` | 35.2 ms / 56.0 ms = **0.63** | 115M / 189M = **0.61** | 460M / 636M = **0.72** | 19.8M / 11.7M = **1.69** | 232k / 319k = **0.73** |
| `rows` | 52.0 ms / 81.3 ms = **0.64** | 172M / 273M = **0.63** | 955M / 1.5G = **0.64** | 12.1M / 11.3M = **1.07** | 231k / 319k = **0.72** |
| `search` | 71.5 ms / 79.8 ms = **0.90** | 246M / 276M = **0.89** | 449M / 601M = **0.75** | 2.0M / 2.0M = **1.02** | 116k / 302k = **0.38** |
| `shapes` | 6.3 ms / 12.9 ms = **0.49** | 13.5M / 40.6M = **0.33** | 52.4M / 81.5M = **0.64** | 1.4M / 1.5M = **0.96** | 134k / 319k = **0.42** |
| `shout` | 22.1 ms / 32.6 ms = **0.68** | 70.5M / 107M = **0.66** | 452M / 687M = **0.66** | 30.0M / 30.6M = **0.98** | 118k / 302k = **0.39** |
| `sieve` | 21.5 ms / 23.9 ms = **0.90** | 70.6M / 79.7M = **0.89** | 251M / 294M = **0.85** | 11.2M / 11.2M = **1.00** | 116k / 303k = **0.38** |
| `sort` | 22.5 ms / 29.4 ms = **0.77** | 74.4M / 98.9M = **0.75** | 280M / 337M = **0.83** | 4.5M / 6.1M = **0.74** | 212k / 302k = **0.70** |
| `split` | 63.3 ms / 73.3 ms = **0.86** | 210M / 246M = **0.85** | 1.3G / 1.2G = **1.09** | 26.1M / 80.3M = **0.32** | 134k / 302k = **0.44** |
| `stack` | 24.8 ms / 25.4 ms = **0.98** | 80.0M / 80.6M = **0.99** | 454M / 496M = **0.91** | 110M / 110M = **1.00** | 117k / 302k = **0.39** |
| `stencil` | 15.4 ms / 15.7 ms = **0.98** | 48.3M / 50.9M = **0.95** | 192M / 224M = **0.86** | 1.4M / 1.4M = **1.00** | 134k / 319k = **0.42** |
| `total` | 10.2 ms / 10.4 ms = **0.98** | 29.5M / 30.3M = **0.97** | 169M / 114M = **1.48** | 1.3M / 1.2M = **1.04** | 118k / 302k = **0.39** |
| `tree` | 36.5 ms / 53.6 ms = **0.68** | 121M / 179M = **0.68** | 585M / 1.0G = **0.58** | 5.4M / 3.3M = **1.64** | 134k / 303k = **0.44** |
| `two_sum` | 76.0 ms / 91.2 ms = **0.83** | 255M / 315M = **0.81** | 845M / 589M = **1.43** | 13.2M / 12.0M = **1.10** | 211k / 303k = **0.70** |
| `unique` | 69.9 ms / 143 ms = **0.49** | 234M / 486M = **0.48** | 1.1G / 1.6G = **0.68** | 7.0M / 9.0M = **0.78** | 212k / 319k = **0.66** |
| `vowels` | 54.4 ms / 95.9 ms = **0.57** | 187M / 331M = **0.56** | 964M / 1.3G = **0.75** | 5.7M / 5.7M = **1.01** | 117k / 302k = **0.39** |
| `waiting` | 45.1 ms / 32.0 ms = **1.41** | 150M / 108M = **1.39** | 799M / 618M = **1.29** | 1.3M / 1.1M = **1.10** | 156k / 302k = **0.52** |

## How it is measured

- Both versions of a program print the same, use the same algorithm and the same kind of data structures. The Python
  is ordinary code with types. The Rust is safe code with nothing but the standard library, so its `HashMap` has the
  default hash function; faster ones exist outside of it.
- Where the standard tools of both languages differ, each keeps its own. Python's dictionaries remember the order of
  their keys, its `sum` of floats corrects rounding errors, and its texts count letters instead of bytes. Rust doesn't
  do that work.
- A normal build in Rust doesn't notice when a number gets too large. Typhon always does, because Python's numbers have
  any size. The Rust that checks for overflow stops there instead.
- Everything includes the start of the program. `typhon run` begins with an empty cache; without a change in the
  program, the next run doesn't compile again.
- Each value is the lowest of up to 7 runs, and of at least 2 for programs that take long. Memory is the most that the
  program had at one time.
- Strict mode takes only programs that can't fail unseen. Some small programs needed an `assert` or two for that, and
  are in `tests/speed/strict`.

## Measuring it again

This needs `rustc`, `clang` and Python 3.15. It takes about ten minutes, and the computer should have nothing else to
do. On Linux, there are only cycles and instructions if the processor isn't hidden, as on most virtual computers, and
after `sudo sysctl kernel.perf_event_paranoid=2`.

```sh
cargo build --release
python3 tests/speed.py --write docs/performance.md
python3 tests/speed.py fib sort   # a quick look at two of them
```
