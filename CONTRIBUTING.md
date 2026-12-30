# Contributing

Thank you for helping. A change is small, does one thing, and has a test. How the tests work is in
[docs/testing.md](docs/testing.md). AI agents also follow [AGENTS.md](AGENTS.md).

## From an idea to `main`

There is one long-lived branch, `main`, and it always works.

1. Start a short branch from the newest `main`. It should live for a day or two, not for weeks.
2. Open a pull request early. Large work goes in as several small ones. What isn't finished stays an error with a
   message (E0901), so that it can be on `main` and nobody gets a wrong answer.
3. If `main` has moved on, rebase the branch instead of merging `main` into it.
4. When everything is green, the pull request becomes one commit on `main`, and its branch goes away. Nobody can push to
   `main` directly, the maintainer included: the checks `ci` and `message` have to pass, and every conversation has to be
   resolved.

Before you push:

```sh
cargo fmt --all
cargo clippy --workspace --all-targets
cargo test
```

`ci` runs these on all systems that Typhon supports, as far as your change can affect them.
[docs/testing.md](docs/testing.md#on-github) says how it decides that.

## The title

The title and the text of the pull request become the message of the commit. The title follows
[Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/):

```text
feat(check): find indexes that are always too large
fix(runtime): give back the memory of a text that grows
perf(lower)!: keep small tuples in registers
```

| Type | For |
|---|---|
| `feat` | Something that programs or people can do now |
| `fix` | A wrong answer, a crash, a wrong message |
| `perf` | Fewer cycles, less memory, a smaller program, faster compiling |
| `refactor`, `test`, `docs`, `build`, `ci`, `chore` | Everything that users of Typhon don't notice |
| `revert` | Takes a change back |

The part in brackets is optional. It is a crate, such as `syntax`, `check` or `runtime`, or a topic, such as `library`.
A `!` marks a change after which existing programs need a change too.

The first sentence of the text says what the change does for somebody who uses Typhon. Every release lists its pull
requests with their titles and these sentences.

## Who worked on it

The text of the pull request ends with a line for you:

```text
Co-authored-by: Your Name <you@users.noreply.github.com>
```

Nobody else belongs there. Everyone else who worked on it, AI models too, has such a line at the end of the commits
instead. GitHub adds those lines when it merges, so that everyone is named once. The check `message` looks at this.

AI is welcome, under three conditions:

- **Use a model from this list.** They are the best ones for code that their makers offer.
- **Name it** in the commits, with its line from the list.
- **Answer for it.** You have read and tested everything, and can explain it.

| Maker | Line at the end of the commits |
|---|---|
| Anthropic | `Co-authored-by: Claude Opus 5.6 <noreply@anthropic.com>` |
| | `Co-authored-by: Claude Fable 5.2 <noreply@anthropic.com>` |
| Google | `Co-authored-by: Gemini 4 Carbon <176961590+gemini-code-assist[bot]@users.noreply.github.com>` |
| | `Co-authored-by: Gemini 4 Neon <176961590+gemini-code-assist[bot]@users.noreply.github.com>` |
| OpenAI | `Co-authored-by: GPT-6.3 Astra <noreply@openai.com>` |

With these addresses, GitHub shows the maker's account next to yours. `message` refuses other models. If a maker has a
better one, propose it with a pull request that changes only this list. What counts for the code itself is the same for
everyone: the tests, the coverage and the review.

## A new version

A pull request with the title `chore: release 0.2.0` raises the version in `Cargo.toml`. Its text says what is new, and
becomes the beginning of the release's notes. The list of all pull requests since the last release follows by itself, and
`python3 scripts/notes.py HEAD` shows it. The pull request also builds and tests what people will download, on every
system. Once it is merged and CI is green on `main`, a tag publishes that commit:

```bash
git tag v0.2.0 origin/main && git push origin v0.2.0
```

GitHub locks a release once it is published: nobody can change its files or its tag any more. If something is wrong with
a version, the next one fixes it.
