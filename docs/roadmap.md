# Roadmap

Typhon is at version 0.1. Both modes work, and so does most of the language. The [design](spec.md) says how.

## Next: more of Python

Programs from open projects decide the order. Over a thousand of their files run through Typhon, and what stops most of
them comes first. `python3 tests/support/count.py --missing` lists every part that is still missing.

1. The rest of the standard library. The syntax, the built-in types with all of their methods, and the special methods
   are complete.
2. `threading`, `multiprocessing` and networking, which the library builds on.

## Version 1

| | What | Done when |
|---|---|---|
| **Trust** | Editor support. `@promise(alloc=False)`, for a build that fails if speed is lost. `Annotated[int, range(256)]`, for small numbers in lists | Most untyped projects run without changes by hand |
| **No library from outside** | A small code generator of our own for `typhon run`, for ARM64 and x86-64, in place of Cranelift | It passes the same tests, and neither compiling nor the programs get slower |
| **Into Python** | `typhon build --wheel` for macOS and Linux, then Windows, so that Python programs can use what Typhon compiled. In the other direction, typed packages that uv installed | A wheel speeds up a real project, and a program that needs a pure Python package compiles with it |

A wheel from Typhon has the compiled code and the source. So on a platform without compiled code it works too, only
slower, and nobody who installs it needs Typhon or a compiler.

## After version 1

These are goals and not promises. None of them exists yet, and each needs a design of its own first.

| Goal | What it means | The first step | What is hard |
|---|---|---|---|
| **Threads** | Python 3.15 can run without its global lock. Typhon programs should use all cores too, with `threading` and `ThreadPoolExecutor` as they are | `ThreadPoolExecutor.map` for functions that share nothing they change. The compiler knows what each function does, so it can prove that | Counting owners becomes slower once two threads can see an object. Only those that are really shared may pay for it. Two threads that change the same thing should be an error before the start, as in Rust |
| **Testing** | `typhon test` in place of pytest: plain functions with `assert`, examples in docstrings, and properties that find their own values | The same tests as pytest, natively compiled. A failed `assert` shows every value in it, and only tests that a change can reach run again | Fixtures and plugins of pytest are found by name while it runs. That needs something simpler, with types |
| **Machine learning** | Code in the style of PyTorch, compiled into one program for the processor or the graphics card | Arrays with a type and a shape that is checked before the start, on the processor alone | Shapes, gradients, and the memory of a graphics card. MLIR is the candidate for this part, as an optional tool like `clang` today |
| **Kernels for graphics cards** | A typed Python function marked as a kernel runs on an NVIDIA card, once for each index | A loop over one array of floats. Typhon already gives LLVM its programs as text, and LLVM has a backend for these cards | A kernel can't raise an exception, make an object or use large whole numbers. So it follows the rules of `--strict`. Who copies which array to the card and back has to be visible in the program |
| **Every package** | Wheels with C code inside, such as NumPy, work in a Typhon program | Programs that need one start a CPython inside of them, and only the calls between both worlds cost something. `typhon why` shows where | Those packages expect CPython's objects and its lock. Such a program is larger, starts more slowly, and gives up a part of what makes the others safe. It has to be asked for, and never happens quietly |
| **The browser** | `typhon build --target wasm` gives a WebAssembly module that a web page or a server can load | Functions on numbers and lists through LLVM, which can produce WebAssembly already. The runtime doesn't use Rust's standard library, so it can go along | Exceptions, stack traces and files work differently there |
| **Graphics cards in the browser** | The machine learning part runs on WebGPU there, from the same source | One operation on arrays, such as a matrix product, as a WebGPU shader next to the native one | WebGPU has its own shader language, and no 64-bit floats. So its answers can't always be CPython's, and the program has to ask for that |
| **Python versions** | A project says which Python it is for, with `requires-python` in `pyproject.toml`. Typhon then checks against that version and gives its answers. Support for a version ends when Python's own does | Each feature and each library function that differs says in which versions it exists. `typhon check` reports what the chosen version doesn't have | Differences in behaviour are harder than missing names. There must be one library for all versions, not a copy for each |
| **Itself** | The compiler moves from Rust to typed Python, piece by piece | One small step of the compiler, such as the lexer, in Python | It has to stay as fast as the Rust it replaces |

## Risks

| Risk | What Typhon does |
|---|---|
| The checker is harder than it looks | It refuses anything unclear, and says what isn't supported yet instead of guessing |
| Existing programs need features that are missing | Real code shows which ones, so the order isn't a guess |
| LLVM's text format changes between versions | Typhon uses its stable core, and the tests run with the oldest and the newest supported `clang` |
| LLVM has bugs of its own | The comparison with CPython finds them. It has found one already |
| `typhon run` is slower than `typhon build` in loops over arrays | Accepted, and `typhon why` says so |
| Python's `x ** 2` and `x * x` differ in the last digit, for about one float in 800 | Typhon stays exact and calls `pow`, which is slower. `typhon why` suggests `x * x` where it matters |
| Cranelift slows down on enormous functions | Accepted for now. One expression with 4,000 additions takes about half a second to compile |
