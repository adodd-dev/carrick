# Contributing to Carrick

Carrick is in planning. You can help now by finding a missing case in
the [requirements](docs/prd.md), checking the [Windows setup](docs/windows.md)
or improving a confusing explanation.

## Start with an issue

Search the [issue list](https://github.com/adodd-dev/carrick/issues)
before opening a new one. For a bug, explain what happened and how to
reproduce it. For a feature, describe the problem and who it affects.
If the problem could put someone's files or privacy at risk, follow
the [security policy](SECURITY.md) instead.

Agree on the scope before starting a large change. Keep the first release
focused on local file transfers. Follow our [code of conduct](CODE_OF_CONDUCT.md).

## Make a change

1. Fork the repository if you don't have write access. Start a branch
   from the latest `main`. For example, `git switch -c docs/windows-setup`
   creates a branch and switches to it.
2. Use a short branch name starting with `feat/`, `fix/`, `docs/`,
   `chore/`, `ci/`, `test/` or `refactor/`. Keep unrelated edits separate.
3. Check your changes with `git status --short` and `git diff`. Check new
   files too. For docs, preview the Markdown and follow the links. For
   a bug fix, include a test that fails before the fix and passes after it.
4. Stage only the files you meant to change. Run `git diff --cached --check`
   to catch whitespace problems. Make small [signed commits](https://docs.github.com/en/authentication/managing-commit-signature-verification/signing-commits)
   with a short message such as `docs: clarify Windows setup`.
5. Push the branch to your fork or the project and open a pull request
   against `main`. Include `Closes #N` with the issue number, explain how
   you checked the change and mention anything you couldn't test.

The [review guide](docs/review.md) explains what happens before a squash
merge. If a review leads to changes, push them to the same branch.

## Licence

Please contribute only work you have the right to share under both the
[MIT licence](LICENSE) and the [Apache License 2.0](LICENSE-APACHE).
People using the project can choose either licence.
