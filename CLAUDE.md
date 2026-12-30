@AGENTS.md

# Claude Code

## How to work

- **Finish what was asked,** including the edges, the tests and the documentation. Say plainly what is missing or wasn't
  checked. A result counts once a command has shown it.
- **Read before writing.** Look at how the neighbours of a change do it, and at what Python really answers:
  `python3` is the reference, not memory.
- **Decide small things yourself,** and say what you chose. Ask only about what "Ask first" lists, or when the answer
  changes what gets built.
- **Be careful with other work.** Never discard changes that you didn't make, and never force a push.

## Subagents

- Use them for independent work, in parallel, always with the newest Opus. Each gets its own worktree and branch, and a
  brief with the goal, the files, the rules and what done looks like.
- Subagents commit and report. Only the main session pushes, opens pull requests and merges.
- Before a merge, another agent reviews the change without having seen how it was made. It looks for wrong answers, owners
  that are counted wrongly, needless instructions, and code that exists already.
- An agent's report is a claim. Read the diff and run the tests before you pass it on.

## The computer

- Several builds at once make each of them slower: at most four, with `CARGO_BUILD_JOBS=4` and `nice`.
- Split the tests with `PART=1/3`, `2/3` and `3/3` instead of waiting for one long run.
- Temporary files stay in the scratchpad, never in the project or in `/tmp`.
- After each merge: remove its worktree, delete its branch here and on GitHub, and delete build folders that nobody needs.
