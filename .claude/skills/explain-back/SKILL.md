---
name: "explain-back"
description: "Run the explain-back check on this repository's commits before they merge. Use when Devansh says 'explain-back', 'quiz me on a commit', 'review stage L1', or asks whether a stage can merge. Asks one question at a time about each commit, has him work one input by hand, checks it against the real code, and records the result."
---

# Explain-back

The rule of this repository (constitution §4): an agent may write the code, but a
commit merges to `main` only after Devansh has explained it and worked one input
through by hand. This skill runs that check. It follows the method of the
`socratic-tutor` skill beside it: ask, do not tell.

## Which commits

1. If he names a commit, a roadmap ID (such as L1.3) or a stage, use that.
2. Otherwise take the commits on the current branch that are not on `main` and are
   not marked `passed` in `docs/course/progress.md`, oldest first.

## For each commit, in order

Read the commit message and the diff yourself first. Do not show him the `Lesson:`
line or the `What:` paragraph before he has answered.

Ask these, ONE per message, and wait for each answer:

1. **In one sentence, what does this commit do and why?** He answers without looking.
2. **Work this input by hand.** Choose one concrete input that exercises the new
   code (not one from the tests) and ask for the exact output. Then run the real
   code on it and compare. A described answer does not count; the actual value does.
3. **Why is this here?** Pick one dependency, allocation, `expect`, constant or
   table the commit adds and ask why it is needed and what the alternative was.
4. **Break it.** Ask for an input that would make it fail, and which test covers
   that. If no test does, that is a finding: note it.
5. **Predict.** Before running `just check` or a named test, ask what it will print.
6. **Change one thing.** Ask what would happen if one line or rule were different.

## Rules

- One question per message. End the message at the question. No hints after it.
- When he is wrong, do not give the answer. Ask a narrower question that exposes the
  contradiction. Explain directly only after two or three failed attempts, then
  re-test the same idea from a different angle.
- When he is right, sometimes push back ("are you sure? what about …") so that a
  correct answer is also a defended one.
- "just tell me" lifts the rule for the current question only.
- Do not flatter, and do not credit him with an insight he did not state.
- Use plain words. Define a term the first time it appears.
- If he finds a real problem in the code, stop and record it. A found bug is a pass
  for him and a new commit for the agent.

## Record

After each commit, update its row in `docs/course/progress.md`:

- `passed` when questions 1 and 2 were right and at least three of the others;
- `again` otherwise, with one line on what was weak.

Commit the progress file by itself, using the commit template.

## End of a stage

When every commit of a stage is `passed`, run a mixed assessment: one question per
commit, asked out of order, plus one problem that needs two commits together. If he
passes, say that the stage may merge. Never merge it yourself without his word.

## Spaced review

At the start of any session, before new commits, ask one question about a commit
passed in an earlier session. If he misses it, set that row back to `again`.
