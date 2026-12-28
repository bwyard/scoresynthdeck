# How work gets in

## Branches
- `dev` is where finished work goes. `main` is what was released, or is about to be
- Every feature or fix has one branch of its own, made from `dev`, and one pull request into `dev`
- Open the pull request at the first push, as a draft. It is ready when the checks are green
- Never put several features into one branch. If a feature needs another one, that one goes into `dev` first
- Merge with a merge commit, never squash or rebase: the release notes are made from the single commits

## Before a merge
- The checks on GitHub are green. `dev` and `main` ask for them: [protection](.github/protection/branches.json)
- Somebody has reviewed it, and what was found is repaired
- A page that looks different has pictures from before and after

## Commits
- `feat:` and `fix:` end up in What's new, so write them for somebody who plays, not for a programmer
- `docs:`, `test:`, `ci:`, `build:`, `refactor:` and `chore:` do not

## Releases
1. `dev` goes into `main` by a pull request, only when a release is wanted
2. Somebody starts the workflow **Release** on `main`. It opens a pull request with the next version and its notes
3. Merging that pull request makes the release

Nothing else makes a release or a version number. A build to try something is made from `dev`, is named by its date, and is not a release.

## Checks on your own computer
[TESTING.md](TESTING.md) says what is tested and how.
