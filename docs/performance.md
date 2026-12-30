# Performance

The same programs with Typhon, in Rust and on CPython. A script measures all of this and writes this page. Every
program it knows is on it, also those where Typhon loses. The computer has nothing else to do then. GitHub measures
what gets merged on a computer that others use too, so [its
table](https://github.com/Liteykin/typhon/blob/metrics/speed.md) shows what a change did, and this page how fast
Typhon is.

| | |
|---|---|
| Computer | Apple M2 Pro, 16 GB, macOS 27.3 |
| Date | 2026-12-30, with a load of 23.5 |
| Typhon | 0.1.0, with Apple clang version 21.0.0 (clang-2100.5.3.3) |
| Rust | 1.101.0, `--edition=2024 -Copt-level=3 -Ccodegen-units=1 -Cpanic=abort -Clto=fat -Cstrip=symbols` |
| CPython | 3.15.3 |

## In short

Rust is 1, and less is better. These are geometric means.

**Realistic programs** (12): [`chess`](../tests/speed/large/chess.py), [`documents`](../tests/speed/large/documents.py), [`interpreter`](../tests/speed/large/interpreter.py), [`learning`](../tests/speed/large/learning.py), [`logs`](../tests/speed/large/logs.py), [`markdown`](../tests/speed/large/markdown.py), [`orders`](../tests/speed/large/orders.py), [`packing`](../tests/speed/large/packing.py), [`patterns`](../tests/speed/large/patterns.py), [`rays`](../tests/speed/large/rays.py), [`routes`](../tests/speed/large/routes.py), [`sheet`](../tests/speed/large/sheet.py)

|  | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| Rust | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| Rust that checks for overflow | 1.04 | 1.02 | 1.02 | 1.02 | 1.00 |
| `typhon build` | 1.37 | 1.32 | 1.59 | 1.16 | 0.91 |
| `typhon run`, with compiling | 1.55 | 1.65 | 2.06 | 3.70 | – |
| CPython | 22.0 | 19.3 | 23.0 | 3.30 | – |

**Small programs** (65): one thing each, [all listed below](#small-programs)

|  | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| Rust | 1.00 | 1.00 | 1.00 | 1.00 | 1.00 |
| Rust that checks for overflow | 1.04 | 1.04 | 1.08 | 1.01 | 1.00 |
| `typhon build` | 0.84 | 0.80 | 0.83 | 1.01 | 0.34 |
| `typhon build --strict` | 0.86 | 0.80 | 0.83 | 1.01 | 0.33 |
| `typhon run`, with compiling | 1.34 | 1.30 | 1.49 | 4.00 | – |
| CPython | 22.4 | 19.6 | 29.4 | 3.86 | – |

`typhon build` needs over 5 % more cycles than Rust in 19 of 77 programs, most in
`documents` (2.96), `sheet` (2.42), `packing` (1.77), `orders` (1.51), `waiting` (1.45), `newton` (1.40), `markdown` (1.32), `routes` (1.31).

Compiling one program, the median of all:

| | |
|---|--:|
| `typhon check` | 6.8 ms |
| `typhon build` | 105 ms |
| `rustc -O` | 186 ms |
| `rustc` with the options above | 1.69 s |

## Realistic programs

Each one does a whole job, and mixes classes, texts, dictionaries and recursion as everyday code does. They were
written for this comparison, once in Python and once in Rust, and none is taken from an existing project.

What each program does, and how long it takes:

| Program |  | Rust | `typhon build` | `typhon run`, with compiling | CPython | CPython / `typhon build` |
| --- | --- | --: | --: | --: | --: | --: |
| `chess` [py](../tests/speed/large/chess.py) [rs](../tests/speed/large/chess.rs) | Counts the positions that a game of chess can reach from a few boards, by playing every legal move. | 68.7 ms | 86.4 ms | 207 ms | 7.94 s | **91.9** |
| `documents` [py](../tests/speed/large/documents.py) [rs](../tests/speed/large/documents.rs) | A reader and a writer for JSON, tried on a large generated document. | 152 ms | 462 ms | 449 ms | 3.09 s | **6.69** |
| `interpreter` [py](../tests/speed/large/interpreter.py) [rs](../tests/speed/large/interpreter.rs) | An interpreter for a small language: it reads a program into a tree, and walks the tree to run it. | 183 ms | 93.1 ms | 119 ms | 4.07 s | **43.7** |
| `learning` [py](../tests/speed/large/learning.py) [rs](../tests/speed/large/learning.rs) | A small neural network that learns the shape of a ring, with values that know how they were computed. | 514 ms | 533 ms | 498 ms | 3.73 s | **7.00** |
| `logs` [py](../tests/speed/large/logs.py) [rs](../tests/speed/large/logs.rs) | Reads the log of a web server, and collects what was asked for, how long it took and what went wrong. | 409 ms | 552 ms | 573 ms | 3.85 s | **6.97** |
| `markdown` [py](../tests/speed/large/markdown.py) [rs](../tests/speed/large/markdown.rs) | Turns a subset of Markdown into HTML: headings, lists, quotes, code, tables, emphasis and links. | 248 ms | 345 ms | 327 ms | 4.64 s | **13.4** |
| `orders` [py](../tests/speed/large/orders.py) [rs](../tests/speed/large/orders.rs) | A shop: takes orders, works out discounts, taxes and postage, keeps the stock, and reports what was sold. | 128 ms | 201 ms | 192 ms | 3.92 s | **19.4** |
| `packing` [py](../tests/speed/large/packing.py) [rs](../tests/speed/large/packing.rs) | Packs data with LZ77 and Huffman codes into bits, and unpacks it again. | 81.3 ms | 150 ms | 158 ms | 3.82 s | **25.4** |
| `patterns` [py](../tests/speed/large/patterns.py) [rs](../tests/speed/large/patterns.rs) | A small engine for regular expressions, which follows all ways through a pattern at the same time. | 266 ms | 235 ms | 295 ms | 3.80 s | **16.2** |
| `rays` [py](../tests/speed/large/rays.py) [rs](../tests/speed/large/rays.rs) | Draws mirroring balls on a chequered floor, by following the light from the eye back to its source. | 32.3 ms | 33.8 ms | 44.3 ms | 2.57 s | **76.1** |
| `routes` [py](../tests/speed/large/routes.py) [rs](../tests/speed/large/routes.rs) | Finds the best ways across a map with hills, forests, lakes and roads, once with Dijkstra and once with A*. | 224 ms | 305 ms | 432 ms | 2.59 s | **8.50** |
| `sheet` [py](../tests/speed/large/sheet.py) [rs](../tests/speed/large/sheet.rs) | A spreadsheet: formulas over cells and ranges, where a change computes only the cells that depend on it. | 338 ms | 1.03 s | 761 ms | 3.37 s | **3.27** |

`typhon build` / Rust:

| Program | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| `chess` | 86.4 ms / 68.7 ms = **1.26** | 275M / 210M = **1.31** | 1.5G / 1.1G = **1.37** | 1.3M / 1.2M = **1.03** | 336k / 319k = **1.05** |
| `documents` | 462 ms / 152 ms = **3.04** | 1.4G / 475M = **2.96** | 5.9G / 2.2G = **2.68** | 45.6M / 32.2M = **1.42** | 386k / 369k = **1.05** |
| `interpreter` | 93.1 ms / 183 ms = **0.51** | 303M / 531M = **0.57** | 1.7G / 2.3G = **0.75** | 1.3M / 1.2M = **1.08** | 286k / 319k = **0.89** |
| `learning` | 533 ms / 514 ms = **1.04** | 1.6G / 1.4G = **1.15** | 6.3G / 5.5G = **1.14** | 2.2M / 1.5M = **1.41** | 218k / 336k = **0.65** |
| `logs` | 552 ms / 409 ms = **1.35** | 1.7G / 1.3G = **1.30** | 7.7G / 5.4G = **1.42** | 161M / 100M = **1.60** | 403k / 402k = **1.00** |
| `markdown` | 345 ms / 248 ms = **1.39** | 1.0G / 766M = **1.32** | 3.6G / 2.3G = **1.52** | 47.8M / 36.8M = **1.30** | 235k / 319k = **0.74** |
| `orders` | 201 ms / 128 ms = **1.57** | 588M / 388M = **1.51** | 2.7G / 1.6G = **1.66** | 100M / 105M = **0.96** | 386k / 369k = **1.05** |
| `packing` | 150 ms / 81.3 ms = **1.85** | 441M / 249M = **1.77** | 2.0G / 1.0G = **1.96** | 37.7M / 32.5M = **1.16** | 402k / 319k = **1.26** |
| `patterns` | 235 ms / 266 ms = **0.88** | 751M / 808M = **0.93** | 4.9G / 4.8G = **1.01** | 2.1M / 2.3M = **0.91** | 335k / 336k = **1.00** |
| `rays` | 33.8 ms / 32.3 ms = **1.05** | 85.5M / 102M = **0.84** | 428M / 333M = **1.29** | 1.1M / 1.2M = **0.96** | 152k / 303k = **0.50** |
| `routes` | 305 ms / 224 ms = **1.36** | 967M / 737M = **1.31** | 3.6G / 1.4G = **2.65** | 8.0M / 5.5M = **1.44** | 269k / 319k = **0.84** |
| `sheet` | 1.03 s / 338 ms = **3.05** | 2.7G / 1.1G = **2.42** | 13.7G / 4.0G = **3.42** | 2.4M / 2.7M = **0.89** | 419k / 352k = **1.19** |

## Small programs

Each one is about a single thing, so they show what is fast and what isn't.

What each program does, and how long it takes:

| Program |  | Rust | `typhon build` | `typhon run`, with compiling | CPython | CPython / `typhon build` |
| --- | --- | --: | --: | --: | --: | --: |
| `ackermann` [py](../tests/speed/small/ackermann.py) [rs](../tests/speed/small/ackermann.rs) | Calls that go very deep and do almost nothing else. | 140 ms | 60.5 ms | 79.0 ms | 1.86 s | **30.7** |
| `append` [py](../tests/speed/small/append.py) [rs](../tests/speed/small/append.rs) | Fills an empty list again and again. | 49.2 ms | 35.0 ms | 59.6 ms | 1.58 s | **45.2** |
| `circles` [py](../tests/speed/small/circles.py) [rs](../tests/speed/small/circles.rs) | Pairs of objects that own each other: only a search for circles can give them back. | 143 ms | 125 ms | 135 ms | 1.35 s | **10.8** |
| `closures` [py](../tests/speed/small/closures.py) [rs](../tests/speed/small/closures.rs) | Functions that remember something, called in a hot loop without knowing which one it is. | 15.4 ms | 15.4 ms | 24.6 ms | 1.08 s | **69.9** |
| `collatz` [py](../tests/speed/small/collatz.py) [rs](../tests/speed/small/collatz.rs) | Which number needs the most steps to get to 1 when it is halved, or tripled plus one. | 40.9 ms | 43.4 ms | 57.1 ms | 1.99 s | **45.8** |
| `concat` [py](../tests/speed/small/concat.py) [rs](../tests/speed/small/concat.rs) | A text of two million letters that grows bit by bit. | 22.8 ms | 24.9 ms | 90.0 ms | 1.12 s | **44.9** |
| `count` [py](../tests/speed/small/count.py) [rs](../tests/speed/small/count.rs) | Counts words in a dictionary. | 17.6 ms | 10.8 ms | 20.9 ms | 102 ms | **9.45** |
| `dijkstra` [py](../tests/speed/small/dijkstra.py) [rs](../tests/speed/small/dijkstra.rs) | The shortest ways through a graph, with a heap of tuples in a list. | 78.2 ms | 76.3 ms | 115 ms | 1.76 s | **23.0** |
| `distance` [py](../tests/speed/small/distance.py) [rs](../tests/speed/small/distance.rs) | How many letters to change to get from one text to another, with a single row of the table. | 11.8 ms | 13.1 ms | 27.0 ms | 562 ms | **43.0** |
| `dot` [py](../tests/speed/small/dot.py) [rs](../tests/speed/small/dot.rs) | The product of two vectors. | 47.5 ms | 49.2 ms | 55.5 ms | 1.32 s | **26.9** |
| `edits` [py](../tests/speed/small/edits.py) [rs](../tests/speed/small/edits.rs) | How many letters to change to get from one text to another, with a table of lists. | 38.5 ms | 37.1 ms | 48.7 ms | 1.02 s | **27.6** |
| `errors` [py](../tests/speed/small/errors.py) [rs](../tests/speed/small/errors.rs) | Exceptions that are raised and caught often, with a text and an attribute of their own. | 9.3 ms | 9.7 ms | 15.1 ms | 663 ms | **68.6** |
| `fib` [py](../tests/speed/small/fib.py) [rs](../tests/speed/small/fib.rs) | The numbers of Fibonacci with two calls each: how much a call costs. | 29.6 ms | 19.4 ms | 31.6 ms | 712 ms | **36.6** |
| `filter` [py](../tests/speed/small/filter.py) [rs](../tests/speed/small/filter.rs) | A comprehension that takes some items of a list. | 17.0 ms | 22.7 ms | 33.1 ms | 271 ms | **11.9** |
| `flood` [py](../tests/speed/small/flood.py) [rs](../tests/speed/small/flood.rs) | How far each place of a field is from a corner, with a `deque` of the places to go on from. | 19.5 ms | 20.1 ms | 69.4 ms | 1.17 s | **58.2** |
| `format` [py](../tests/speed/small/format.py) [rs](../tests/speed/small/format.rs) | Numbers in three formats in an f-string. | 192 ms | 200 ms | 258 ms | 565 ms | **2.83** |
| `gcd` [py](../tests/speed/small/gcd.py) [rs](../tests/speed/small/gcd.rs) | The greatest common divisor by dividing again and again. | 23.4 ms | 26.4 ms | 32.5 ms | 225 ms | **8.56** |
| `groups` [py](../tests/speed/small/groups.py) [rs](../tests/speed/small/groups.rs) | Lists in a dictionary, made by `setdefault`. | 16.7 ms | 13.1 ms | 16.0 ms | 97.7 ms | **7.44** |
| `harmonic` [py](../tests/speed/small/harmonic.py) [rs](../tests/speed/small/harmonic.rs) | Adds up 1 / 1, 1 / 2, 1 / 3 and so on. | 21.6 ms | 22.3 ms | 28.0 ms | 785 ms | **35.2** |
| `hashes` [py](../tests/speed/small/hashes.py) [rs](../tests/speed/small/hashes.rs) | Hashes and random numbers: masks, shifts and products that nearly fill a register. | 43.3 ms | 43.3 ms | 66.1 ms | 7.21 s | **167** |
| `hello` [py](../tests/speed/small/hello.py) [rs](../tests/speed/small/hello.rs) | Prints one line: how long it takes to start. | 3.0 ms | 2.7 ms | 9.7 ms | 16.3 ms | **6.06** |
| `histogram` [py](../tests/speed/small/histogram.py) [rs](../tests/speed/small/histogram.rs) | Counts numbers in a dictionary with keys all over the place. | 31.6 ms | 24.3 ms | 32.3 ms | 549 ms | **22.6** |
| `insertion` [py](../tests/speed/small/insertion.py) [rs](../tests/speed/small/insertion.rs) | Sorts a list by moving each number down to its place. | 18.5 ms | 15.0 ms | 20.2 ms | 3.50 s | **233** |
| `knapsack` [py](../tests/speed/small/knapsack.py) [rs](../tests/speed/small/knapsack.rs) | What fits into a bag, with a table that each thing changes. | 31.0 ms | 26.9 ms | 72.2 ms | 2.60 s | **96.6** |
| `letters` [py](../tests/speed/small/letters.py) [rs](../tests/speed/small/letters.rs) | Texts letter by letter: turned around, compared, replaced and searched. | 54.9 ms | 32.5 ms | 58.0 ms | 206 ms | **6.35** |
| `life` [py](../tests/speed/small/life.py) [rs](../tests/speed/small/life.rs) | Conway's game of life on a field without borders: sets and dictionaries of tuples. | 27.9 ms | 27.1 ms | 33.7 ms | 112 ms | **4.12** |
| `lines` [py](../tests/speed/small/lines.py) [rs](../tests/speed/small/lines.rs) | Writes a text file and reads it line by line. | 144 ms | 142 ms | 131 ms | 357 ms | **2.51** |
| `linked` [py](../tests/speed/small/linked.py) [rs](../tests/speed/small/linked.rs) | Builds a linked list and turns it around. | 55.9 ms | 34.3 ms | 47.5 ms | 556 ms | **16.2** |
| `lookups` [py](../tests/speed/small/lookups.py) [rs](../tests/speed/small/lookups.rs) | Failures of Python itself, caught in a loop: a missing key, a bad number, a far index. | 17.4 ms | 12.1 ms | 20.3 ms | 1.53 s | **126** |
| `machine` [py](../tests/speed/small/machine.py) [rs](../tests/speed/small/machine.rs) | A small interpreter: a chain of comparisons for each step, and a stack in a list. | 49.0 ms | 44.8 ms | 65.8 ms | 3.90 s | **87.1** |
| `mandel` [py](../tests/speed/small/mandel.py) [rs](../tests/speed/small/mandel.rs) | How fast each point of the Mandelbrot set escapes. | 18.2 ms | 18.7 ms | 23.2 ms | 357 ms | **19.0** |
| `mapped` [py](../tests/speed/small/mapped.py) [rs](../tests/speed/small/mapped.rs) | `map`, `filter`, `sorted` with a key and `sum`, one after the other. | 37.2 ms | 29.3 ms | 90.0 ms | 2.66 s | **90.7** |
| `matmul` [py](../tests/speed/small/matmul.py) [rs](../tests/speed/small/matmul.rs) | Multiplies two matrices that are lists of lists. | 21.3 ms | 8.4 ms | 35.5 ms | 856 ms | **102** |
| `members` [py](../tests/speed/small/members.py) [rs](../tests/speed/small/members.rs) | What two sets have in common, and whether a number is in them. | 86.6 ms | 32.3 ms | 37.5 ms | 79.4 ms | **2.46** |
| `money` [py](../tests/speed/small/money.py) [rs](../tests/speed/small/money.rs) | Lines with amounts of money, joined into one text. | 106 ms | 99.9 ms | 136 ms | 301 ms | **3.01** |
| `names` [py](../tests/speed/small/names.py) [rs](../tests/speed/small/names.rs) | Makes and sorts many texts. | 113 ms | 48.2 ms | 55.6 ms | 253 ms | **5.25** |
| `nbody` [py](../tests/speed/small/nbody.py) [rs](../tests/speed/small/nbody.rs) | Planets that attract each other: arithmetic with attributes of objects. | 15.4 ms | 17.5 ms | 39.9 ms | 2.07 s | **119** |
| `newton` [py](../tests/speed/small/newton.py) [rs](../tests/speed/small/newton.rs) | Square roots by better and better guesses. | 8.7 ms | 18.1 ms | 33.8 ms | 362 ms | **20.0** |
| `parse` [py](../tests/speed/small/parse.py) [rs](../tests/speed/small/parse.rs) | Splits a text at its commas and reads the numbers. | 39.2 ms | 43.0 ms | 48.5 ms | 267 ms | **6.20** |
| `particles` [py](../tests/speed/small/particles.py) [rs](../tests/speed/small/particles.rs) | Data classes with vectors in them, made anew in each step. | 7.5 ms | 4.3 ms | 11.7 ms | 789 ms | **185** |
| `paths` [py](../tests/speed/small/paths.py) [rs](../tests/speed/small/paths.rs) | The shortest way through a field with walls, with tuples as keys of a dictionary. | 9.0 ms | 7.8 ms | 15.0 ms | 38.2 ms | **4.91** |
| `pipeline` [py](../tests/speed/small/pipeline.py) [rs](../tests/speed/small/pipeline.rs) | Generators that feed each other, which only exist while the program is written. | 24.6 ms | 28.6 ms | 45.2 ms | 2.67 s | **93.2** |
| `points` [py](../tests/speed/small/points.py) [rs](../tests/speed/small/points.rs) | Many small objects that are made, changed, compared and thrown away. | 36.8 ms | 23.8 ms | 32.3 ms | 439 ms | **18.5** |
| `power` [py](../tests/speed/small/power.py) [rs](../tests/speed/small/power.rs) | Powers modulo a prime number, by squaring. | 15.8 ms | 21.0 ms | 25.1 ms | 545 ms | **26.0** |
| `primes` [py](../tests/speed/small/primes.py) [rs](../tests/speed/small/primes.rs) | Finds primes by trying all divisors. | 17.0 ms | 18.0 ms | 24.7 ms | 402 ms | **22.4** |
| `print_floats` [py](../tests/speed/small/print_floats.py) [rs](../tests/speed/small/print_floats.rs) | Prints many floats. | 26.0 ms | 18.1 ms | 26.0 ms | 174 ms | **9.61** |
| `print_ints` [py](../tests/speed/small/print_ints.py) [rs](../tests/speed/small/print_ints.rs) | Prints many whole numbers. | 47.5 ms | 17.8 ms | 23.4 ms | 422 ms | **23.7** |
| `quicksort` [py](../tests/speed/small/quicksort.py) [rs](../tests/speed/small/quicksort.rs) | Sorts a list with Quicksort, written by hand. | 65.9 ms | 69.7 ms | 96.2 ms | 1.32 s | **19.0** |
| `raising` [py](../tests/speed/small/raising.py) [rs](../tests/speed/small/raising.rs) | An exception with a message that is made each time, and passes through some functions. | 22.7 ms | 12.2 ms | 19.7 ms | 2.60 s | **214** |
| `records` [py](../tests/speed/small/records.py) [rs](../tests/speed/small/records.rs) | Sorts records by a key with two parts, and by one that is a text. | 73.4 ms | 46.7 ms | 59.0 ms | 548 ms | **11.7** |
| `rows` [py](../tests/speed/small/rows.py) [rs](../tests/speed/small/rows.rs) | Reads a table from text, changes it, and writes it again. | 92.4 ms | 78.0 ms | 68.2 ms | 390 ms | **4.99** |
| `search` [py](../tests/speed/small/search.py) [rs](../tests/speed/small/search.rs) | Looks for numbers in a sorted list by halving it. | 94.7 ms | 79.4 ms | 133 ms | 7.27 s | **91.6** |
| `shapes` [py](../tests/speed/small/shapes.py) [rs](../tests/speed/small/shapes.rs) | A small class hierarchy, and calls that depend on the class of each object. | 14.7 ms | 10.6 ms | 23.0 ms | 637 ms | **60.0** |
| `shout` [py](../tests/speed/small/shout.py) [rs](../tests/speed/small/shout.rs) | Builds a text in capitals, letter by letter. | 44.6 ms | 29.1 ms | 104 ms | 2.34 s | **80.3** |
| `sieve` [py](../tests/speed/small/sieve.py) [rs](../tests/speed/small/sieve.rs) | The sieve of Eratosthenes, a list with a bool for each number. | 35.0 ms | 32.0 ms | 37.0 ms | 1.26 s | **39.3** |
| `sort` [py](../tests/speed/small/sort.py) [rs](../tests/speed/small/sort.rs) | `sorted` of random numbers. | 36.7 ms | 32.5 ms | 35.3 ms | 519 ms | **16.0** |
| `split` [py](../tests/speed/small/split.py) [rs](../tests/speed/small/split.rs) | Splits a text into words and joins them again. | 81.2 ms | 70.4 ms | 76.0 ms | 693 ms | **9.84** |
| `stack` [py](../tests/speed/small/stack.py) [rs](../tests/speed/small/stack.rs) | A stack in a class, with a method for each step. | 29.0 ms | 33.5 ms | 57.0 ms | 14 s | **405** |
| `stencil` [py](../tests/speed/small/stencil.py) [rs](../tests/speed/small/stencil.rs) | The mean of each item and its neighbours, over and over. | 19.0 ms | 21.7 ms | 52.3 ms | 12 s | **547** |
| `total` [py](../tests/speed/small/total.py) [rs](../tests/speed/small/total.rs) | Adds up a list. | 10.8 ms | 15.2 ms | 59.4 ms | 5.25 s | **345** |
| `tree` [py](../tests/speed/small/tree.py) [rs](../tests/speed/small/tree.rs) | Builds a binary tree and counts its nodes. | 62.8 ms | 41.6 ms | 50.7 ms | 1.28 s | **30.7** |
| `two_sum` [py](../tests/speed/small/two_sum.py) [rs](../tests/speed/small/two_sum.rs) | Pairs with a certain sum, found with a dictionary. | 115 ms | 88.7 ms | 100 ms | 551 ms | **6.22** |
| `unique` [py](../tests/speed/small/unique.py) [rs](../tests/speed/small/unique.rs) | Finds what comes more than once, with sets of numbers and of texts. | 154 ms | 81.5 ms | 112 ms | 207 ms | **2.54** |
| `vowels` [py](../tests/speed/small/vowels.py) [rs](../tests/speed/small/vowels.rs) | Counts the vowels of a text with `in`. | 121 ms | 64.0 ms | 152 ms | 1.96 s | **30.6** |
| `waiting` [py](../tests/speed/small/waiting.py) [rs](../tests/speed/small/waiting.rs) | A queue that a `deque` keeps: numbers come in at one end and leave at the other. | 35.9 ms | 53.7 ms | 69.9 ms | 2.04 s | **38.0** |

`typhon build` / Rust:

| Program | Time | Cycles | Instructions | Memory | File size |
| --- | --: | --: | --: | --: | --: |
| `ackermann` | 60.5 ms / 140 ms = **0.43** | 196M / 417M = **0.47** | 387M / 318M = **1.22** | 1.1M / 1.1M = **0.99** | 101k / 302k = **0.34** |
| `append` | 35.0 ms / 49.2 ms = **0.71** | 112M / 155M = **0.72** | 648M / 852M = **0.76** | 1.2M / 1.3M = **0.96** | 101k / 302k = **0.33** |
| `circles` | 125 ms / 143 ms = **0.88** | 409M / 403M = **1.01** | 2.1G / 2.5G = **0.83** | 2.6M / 1.1M = **2.26** | 67.2k / 302k = **0.22** |
| `closures` | 15.4 ms / 15.4 ms = **1.00** | 47.4M / 46.2M = **1.03** | 178M / 220M = **0.81** | 1.1M / 1.1M = **1.03** | 118k / 302k = **0.39** |
| `collatz` | 43.4 ms / 40.9 ms = **1.06** | 138M / 127M = **1.09** | 230M / 269M = **0.85** | 1.1M / 1.1M = **0.99** | 84.6k / 302k = **0.28** |
| `concat` | 24.9 ms / 22.8 ms = **1.09** | 70.3M / 70.9M = **0.99** | 428M / 431M = **0.99** | 6.5M / 5.5M = **1.17** | 101k / 302k = **0.33** |
| `count` | 10.8 ms / 17.6 ms = **0.61** | 31.0M / 51.3M = **0.60** | 163M / 222M = **0.73** | 2.3M / 2.5M = **0.93** | 168k / 303k = **0.55** |
| `dijkstra` | 76.3 ms / 78.2 ms = **0.98** | 237M / 254M = **0.93** | 404M / 422M = **0.96** | 10.7M / 8.2M = **1.30** | 118k / 303k = **0.39** |
| `distance` | 13.1 ms / 11.8 ms = **1.11** | 36.8M / 35.9M = **1.02** | 126M / 98.5M = **1.28** | 1.2M / 1.2M = **0.99** | 118k / 302k = **0.39** |
| `dot` | 49.2 ms / 47.5 ms = **1.04** | 155M / 155M = **1.00** | 150M / 171M = **0.87** | 1.4M / 1.3M = **1.01** | 117k / 319k = **0.37** |
| `edits` | 37.1 ms / 38.5 ms = **0.96** | 115M / 122M = **0.95** | 358M / 348M = **1.03** | 8.5M / 8.6M = **0.99** | 118k / 303k = **0.39** |
| `errors` | 9.7 ms / 9.3 ms = **1.04** | 26.5M / 26.7M = **0.99** | 55.7M / 58.1M = **0.96** | 1.3M / 1.1M = **1.10** | 50.5k / 302k = **0.17** |
| `fib` | 19.4 ms / 29.6 ms = **0.66** | 59.1M / 91.9M = **0.64** | 311M / 283M = **1.10** | 1.1M / 1.1M = **0.97** | 101k / 302k = **0.34** |
| `filter` | 22.7 ms / 17.0 ms = **1.33** | 62.5M / 51.0M = **1.23** | 192M / 273M = **0.70** | 2.4M / 2.4M = **0.99** | 101k / 302k = **0.33** |
| `flood` | 20.1 ms / 19.5 ms = **1.03** | 59.0M / 56.3M = **1.05** | 263M / 187M = **1.41** | 23.7M / 23.1M = **1.03** | 152k / 303k = **0.50** |
| `format` | 200 ms / 192 ms = **1.04** | 621M / 614M = **1.01** | 2.9G / 3.4G = **0.86** | 1.1M / 1.1M = **0.99** | 134k / 319k = **0.42** |
| `gcd` | 26.4 ms / 23.4 ms = **1.13** | 76.5M / 72.5M = **1.06** | 50.3M / 72.3M = **0.69** | 1.1M / 1.1M = **1.01** | 34.0k / 302k = **0.11** |
| `groups` | 13.1 ms / 16.7 ms = **0.78** | 32.3M / 49.4M = **0.65** | 148M / 204M = **0.73** | 5.0M / 5.1M = **0.98** | 184k / 303k = **0.61** |
| `harmonic` | 22.3 ms / 21.6 ms = **1.03** | 66.3M / 67.4M = **0.98** | 76.4M / 79.9M = **0.96** | 1.1M / 1.1M = **0.99** | 50.6k / 319k = **0.16** |
| `hashes` | 43.3 ms / 43.3 ms = **1.00** | 136M / 136M = **1.00** | 263M / 144M = **1.82** | 1.1M / 1.1M = **0.99** | 118k / 302k = **0.39** |
| `hello` | 2.7 ms / 3.0 ms = **0.89** | 5.0M / 6.0M = **0.83** | 11.2M / 14.6M = **0.77** | 1.1M / 1.1M = **0.99** | 34.0k / 302k = **0.11** |
| `histogram` | 24.3 ms / 31.6 ms = **0.77** | 74.3M / 100M = **0.74** | 354M / 299M = **1.18** | 1.8M / 1.8M = **0.96** | 184k / 303k = **0.61** |
| `insertion` | 15.0 ms / 18.5 ms = **0.81** | 43.5M / 56.9M = **0.76** | 267M / 306M = **0.87** | 1.3M / 1.3M = **1.03** | 101k / 302k = **0.33** |
| `knapsack` | 26.9 ms / 31.0 ms = **0.87** | 81.3M / 87.7M = **0.93** | 413M / 574M = **0.72** | 2.0M / 1.9M = **1.07** | 118k / 303k = **0.39** |
| `letters` | 32.5 ms / 54.9 ms = **0.59** | 100M / 177M = **0.57** | 513M / 1.1G = **0.48** | 3.2M / 4.0M = **0.78** | 118k / 302k = **0.39** |
| `life` | 27.1 ms / 27.9 ms = **0.97** | 74.2M / 78.7M = **0.94** | 250M / 175M = **1.43** | 3.3M / 3.7M = **0.89** | 184k / 303k = **0.61** |
| `lines` | 142 ms / 144 ms = **0.99** | 451M / 454M = **0.99** | 2.0G / 2.3G = **0.84** | 1.6M / 1.2M = **1.28** | 169k / 303k = **0.56** |
| `linked` | 34.3 ms / 55.9 ms = **0.61** | 108M / 168M = **0.64** | 664M / 731M = **0.91** | 1.9M / 1.6M = **1.14** | 101k / 302k = **0.33** |
| `lookups` | 12.1 ms / 17.4 ms = **0.70** | 34.1M / 50.6M = **0.67** | 201M / 237M = **0.85** | 1.3M / 1.1M = **1.13** | 185k / 303k = **0.61** |
| `machine` | 44.8 ms / 49.0 ms = **0.91** | 140M / 153M = **0.91** | 602M / 610M = **0.99** | 1.2M / 1.1M = **1.01** | 118k / 302k = **0.39** |
| `mandel` | 18.7 ms / 18.2 ms = **1.03** | 55.5M / 55.4M = **1.00** | 83.8M / 86.6M = **0.97** | 1.1M / 1.1M = **0.99** | 34.0k / 302k = **0.11** |
| `mapped` | 29.3 ms / 37.2 ms = **0.79** | 89.9M / 112M = **0.80** | 416M / 490M = **0.85** | 4.1M / 4.8M = **0.85** | 101k / 302k = **0.33** |
| `matmul` | 8.4 ms / 21.3 ms = **0.40** | 22.0M / 63.6M = **0.35** | 72.0M / 423M = **0.17** | 3.6M / 3.6M = **1.00** | 117k / 319k = **0.37** |
| `members` | 32.3 ms / 86.6 ms = **0.37** | 96.5M / 273M = **0.35** | 573M / 591M = **0.97** | 6.2M / 8.0M = **0.77** | 167k / 303k = **0.55** |
| `money` | 99.9 ms / 106 ms = **0.94** | 307M / 340M = **0.90** | 1.4G / 1.7G = **0.85** | 10.3M / 11.0M = **0.93** | 135k / 319k = **0.42** |
| `names` | 48.2 ms / 113 ms = **0.43** | 149M / 360M = **0.41** | 567M / 1.6G = **0.36** | 19.0M / 23.7M = **0.80** | 184k / 302k = **0.61** |
| `nbody` | 17.5 ms / 15.4 ms = **1.13** | 50.3M / 47.8M = **1.05** | 155M / 165M = **0.94** | 1.1M / 1.1M = **1.00** | 118k / 319k = **0.37** |
| `newton` | 18.1 ms / 8.7 ms = **2.07** | 34.5M / 24.6M = **1.40** | 30.5M / 33.2M = **0.92** | 1.1M / 1.1M = **0.99** | 50.5k / 319k = **0.16** |
| `parse` | 43.0 ms / 39.2 ms = **1.10** | 114M / 122M = **0.93** | 614M / 638M = **0.96** | 26.4M / 32.7M = **0.81** | 134k / 302k = **0.44** |
| `particles` | 4.3 ms / 7.5 ms = **0.57** | 9.7M / 14.0M = **0.69** | 45.2M / 44.2M = **1.02** | 1.2M / 1.1M = **1.03** | 117k / 319k = **0.37** |
| `paths` | 7.8 ms / 9.0 ms = **0.86** | 12.1M / 14.1M = **0.86** | 32.8M / 36.0M = **0.91** | 3.0M / 3.6M = **0.84** | 202k / 303k = **0.67** |
| `pipeline` | 28.6 ms / 24.6 ms = **1.16** | 78.3M / 75.8M = **1.03** | 377M / 339M = **1.11** | 1.2M / 1.1M = **1.04** | 101k / 302k = **0.33** |
| `points` | 23.8 ms / 36.8 ms = **0.65** | 53.8M / 116M = **0.46** | 266M / 741M = **0.36** | 6.1M / 3.6M = **1.69** | 118k / 302k = **0.39** |
| `power` | 21.0 ms / 15.8 ms = **1.33** | 52.4M / 46.8M = **1.12** | 71.7M / 69.7M = **1.03** | 1.1M / 1.1M = **0.99** | 34.0k / 302k = **0.11** |
| `primes` | 18.0 ms / 17.0 ms = **1.06** | 45.0M / 49.2M = **0.91** | 113M / 117M = **0.97** | 1.1M / 1.1M = **0.99** | 34.0k / 302k = **0.11** |
| `print_floats` | 18.1 ms / 26.0 ms = **0.69** | 47.2M / 79.4M = **0.59** | 145M / 335M = **0.43** | 1.2M / 1.1M = **1.04** | 50.6k / 319k = **0.16** |
| `print_ints` | 17.8 ms / 47.5 ms = **0.37** | 44.2M / 149M = **0.30** | 191M / 774M = **0.25** | 1.2M / 1.1M = **1.03** | 34.0k / 302k = **0.11** |
| `quicksort` | 69.7 ms / 65.9 ms = **1.06** | 219M / 210M = **1.04** | 297M / 256M = **1.16** | 11.4M / 11.3M = **1.00** | 118k / 302k = **0.39** |
| `raising` | 12.2 ms / 22.7 ms = **0.53** | 25.4M / 53.5M = **0.47** | 138M / 324M = **0.43** | 1.3M / 1.1M = **1.10** | 101k / 302k = **0.33** |
| `records` | 46.7 ms / 73.4 ms = **0.64** | 128M / 212M = **0.60** | 461M / 636M = **0.72** | 19.8M / 11.7M = **1.69** | 184k / 319k = **0.58** |
| `rows` | 78.0 ms / 92.4 ms = **0.84** | 210M / 288M = **0.73** | 985M / 1.5G = **0.67** | 13.5M / 12.2M = **1.10** | 202k / 319k = **0.63** |
| `search` | 79.4 ms / 94.7 ms = **0.84** | 249M / 284M = **0.88** | 450M / 602M = **0.75** | 2.0M / 2.0M = **1.01** | 101k / 302k = **0.33** |
| `shapes` | 10.6 ms / 14.7 ms = **0.72** | 21.5M / 40.5M = **0.53** | 53.0M / 81.6M = **0.65** | 1.3M / 1.4M = **0.93** | 118k / 319k = **0.37** |
| `shout` | 29.1 ms / 44.6 ms = **0.65** | 80.8M / 120M = **0.68** | 453M / 688M = **0.66** | 31.5M / 32.7M = **0.97** | 101k / 302k = **0.33** |
| `sieve` | 32.0 ms / 35.0 ms = **0.91** | 85.5M / 90.0M = **0.95** | 252M / 296M = **0.85** | 11.2M / 11.2M = **1.00** | 101k / 303k = **0.33** |
| `sort` | 32.5 ms / 36.7 ms = **0.89** | 86.2M / 106M = **0.81** | 281M / 340M = **0.83** | 6.1M / 9.3M = **0.66** | 167k / 302k = **0.55** |
| `split` | 70.4 ms / 81.2 ms = **0.87** | 217M / 247M = **0.88** | 1.2G / 1.2G = **1.07** | 28.1M / 82.4M = **0.34** | 118k / 302k = **0.39** |
| `stack` | 33.5 ms / 29.0 ms = **1.15** | 90.3M / 82.3M = **1.10** | 455M / 497M = **0.92** | 110M / 110M = **1.00** | 101k / 302k = **0.33** |
| `stencil` | 21.7 ms / 19.0 ms = **1.14** | 56.8M / 53.1M = **1.07** | 192M / 224M = **0.86** | 1.4M / 1.3M = **1.01** | 117k / 319k = **0.37** |
| `total` | 15.2 ms / 10.8 ms = **1.41** | 33.5M / 31.2M = **1.08** | 169M / 115M = **1.47** | 1.2M / 1.2M = **1.01** | 101k / 302k = **0.33** |
| `tree` | 41.6 ms / 62.8 ms = **0.66** | 128M / 185M = **0.69** | 586M / 1.0G = **0.58** | 5.3M / 3.3M = **1.63** | 118k / 303k = **0.39** |
| `two_sum` | 88.7 ms / 115 ms = **0.77** | 271M / 327M = **0.83** | 856M / 592M = **1.45** | 15.9M / 14.3M = **1.12** | 167k / 303k = **0.55** |
| `unique` | 81.5 ms / 154 ms = **0.53** | 244M / 488M = **0.50** | 1.1G / 1.6G = **0.69** | 8.2M / 8.2M = **1.00** | 184k / 319k = **0.58** |
| `vowels` | 64.0 ms / 121 ms = **0.53** | 189M / 348M = **0.54** | 965M / 1.3G = **0.75** | 5.7M / 5.6M = **1.01** | 101k / 302k = **0.33** |
| `waiting` | 53.7 ms / 35.9 ms = **1.50** | 159M / 110M = **1.45** | 800M / 619M = **1.29** | 1.3M / 1.1M = **1.10** | 135k / 302k = **0.45** |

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
