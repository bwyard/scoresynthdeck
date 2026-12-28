# Protection of `dev` and `main`

Both branches only take pull requests whose checks are green, also from the owner. No approval is asked for, because nobody can approve their own. The names are the jobs in [ci.yml](../workflows/ci.yml): rename one there and it has to change here too.

GitHub does not read this file by itself. After a change:

```sh
for branch in dev main; do
  gh api -X PUT "repos/bwyard/scoresynthdeck/branches/$branch/protection" --input .github/protection/branches.json
done
```
