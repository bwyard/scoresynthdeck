# Code standards

Every change has to pass all of this before it is merged, also a small one and also one written by an AI helper. Give
this page to whoever writes or reviews code here.

## Comments
None, unless somebody would break the code without it.

- Take the comment away and read the code again. If nothing is lost, it stays away
- Never say what a name already says. If it does not say it, change the name
- A comment that stays gives a reason that the code cannot show, in lines of at most 80 characters
- No text at the top of a file about what is in it. That belongs in the README of the crate or in `docs/`
- No history, no dates, no numbers of pull requests

```ts
// Wrong: the name says it.
/** The knob that picks a word. */
const WORD_KNOB = 2;

// Right: without it, somebody would make this 0.5 again.
// At exactly 0.5 the engine follows the group.
const OWN_MIDDLE = 0.501;
```

## Names
- One thing has one name, everywhere: in the code, on the screen and in the docs
- It is the usual word of the industry, such as volume, velocity or pan
- A name that needs a comment is the wrong name

## Code
- Functional: pure functions, values that never change, and reading or writing only at the edges
- Nothing twice. Look for a function, crate or component that does it already, and make that one wider
- Built for every user of it, not for one page or one sound. What is special comes in as data
- Small modules that do one thing, with names that say what
- Wrong input is sent back at the start, not caught in deep nesting
- TypeScript: `type`, never `interface`. No `class`, except for an error. Svelte 5 runes
- Rust: iterators over loops, `Result` and `Option` over `unwrap`, and an established crate over our own copy
- No shortcut is left for later. A file that is touched is left clean

## Tests
- Every change of behavior has a test, with what goes wrong and the edges too
- They check what somebody sees or hears, not how it is made
- A fault that is repaired has a test that failed before

## What somebody sees
- One idea of what a control does, the same on every page
- Pictures from before and after for every page that looks different, and it was tried in the real app

## The review
Somebody who did not write it goes through these against the real diff, and answers each one: fine, or what is wrong. The
answers go to whoever asked for the review. What a change says about itself is not proof.

1. Correct: it does what it says, also at the edges
2. Tests
3. Functional, with the right abstraction
4. Uses what is there
5. Comments
6. Does not collide with other open pull requests
7. Nothing is read before what wrote it is done
8. No simpler or faster way
9. Svelte 5, and each component at its level: sparks, glyphs, sigils, arcana
10. What the industry does, with safety and accessibility
11. Guards at the start

| Tier | What | Before a merge |
|---|---|---|
| T0 | Broken, unsafe, loses data, or has no test | Repair |
| T1 | Wrong design, or something written twice | Repair |
| T2 | Smaller things, comments too | Repair |
| T3 | Small things and wording | Repair |
