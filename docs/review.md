# Handing over work for review

Start with `docs/prd.md` and the issue. Check the branch and local changes
with `git status --short --branch`. If the issue, branch and files don't
match, stop and find out why.

## Working on an issue

Work on a branch for the issue. Only one person edits a working
directory at a time. For independent work in parallel, use a separate
branch and Git worktree for each issue. A worktree is another working
directory for the same repository.

The person working on the issue edits the files. The reviewer leaves
them unchanged. The owner decides what to publish and authorises pushes
to the issue branch, pull requests and squash merges.

## Passing work on

Give the reviewer the issue number, branch and commit to review.
Explain what changed, how you checked it and what still needs testing.
Keep private notes and local settings out of Git. Put lasting decisions
in the PRD, design docs or a decision record.

For local notes, add the folder name to the file shown by
`git rev-parse --git-path info/exclude`. Check a file in that folder
with `git check-ignore -v` and its path. The output should show the
rule that excludes it. This only works for untracked files.

## Reviewing and merging

1. Use small signed commits on the issue branch. Open a pull request
   with a short title such as `docs: explain the review process` and
   `Closes #N` in the body, replacing N with the issue number. Give each
   linked issue its own line.
2. Record the latest commit ID with `git rev-parse HEAD`. Read the issue
   and check the changes, including new files, against the requirements.
3. Report problems in order of importance. Explain what could go wrong,
   where it happens and how to check a fix. The writer fixes any problems
   and asks for another review.
4. Wait for CI to pass. While CI is being set up, record the local checks
   and their results. For docs, check links, read the rendered changes and
   run `git diff --check origin/main...HEAD`. Flag any checks you couldn't run.
5. Compare the latest commit on the pull request with the reviewed ID.
   If it changed, review the new changes. Squash merge only once the
   checks pass, the findings are resolved and the owner can explain the
   change. Never push directly to `main`.

After the merge, check the linked issue and update the local notes.
