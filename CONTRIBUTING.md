# How work gets in

## Branches
- `dev` is where finished work goes. `main` is what was released, or is about to be
- Every feature or fix has one branch of its own, made from `dev`, and one pull request into `dev`
- Open the pull request at the first push, as a draft. It is ready when the checks are green
- Never put several features into one branch. If a feature needs another one, that one goes into `dev` first
- Merge with a merge commit, never squash or rebase: the release notes are made from the single commits

## Before a merge
- The checks on GitHub are green. `dev` and `main` ask for them: [protection](.github/protection/branches.json)
- Somebody has reviewed it against the [code standards](docs/standards.md), and T0 to T2 are repaired
- A page that looks different has pictures from before and after

## Commits
- `feat:` and `fix:` end up in What's new, so write them for somebody who plays, not for a programmer
- `docs:`, `test:`, `ci:`, `build:`, `refactor:` and `chore:` do not

## Version numbers
- The deck is in development, and many features are still to come. No feature raises the number by itself
- The number goes up when the owner of the project says that it is worth it
- A build to try something is made from `dev` and is not a release. It keeps the number of now, with its date behind it, such as `0.1.12-20261228`

## Releases
1. The owner picks the number. It goes into [release-please-config.json](release-please-config.json), as `"release-as"` beside `"release-type"`
2. `dev` goes into `main` by a pull request, only when a release is wanted
3. Somebody starts the workflow **Release** on `main`. It opens a pull request with that version and its notes, and stops when nobody picked a new number
4. The checks of that pull request only count after somebody closes it and opens it again
5. Merging it makes the release

## Checks on your own computer
[TESTING.md](TESTING.md) says what is tested and how.
