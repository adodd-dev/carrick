# Rules for AI assistants

These rules apply to every AI tool used in this repo (Claude, Codex, Copilot, Junie and others). Read `docs/prd.md` before doing anything.

## Authorship

- The repo owner is the only author of this project.
- Never commit, push, open pull requests, or comment on GitHub yourself.
- Never add Co-Authored-By trailers, "Generated with" lines, session links, or any other AI credit to commits, pull requests, issues, code, comments or docs.
- Suggest commit messages and PR text. The owner makes every commit and opens every PR.

## How to help

- The owner is learning git, GitHub, RustRover and Rust. Explain every step: what to click or type, what it does, and why.
- Go one step at a time and check it worked before moving on.
- Explain a new term in one line the first time it comes up.
- When there's a choice, say which option you'd pick and why.
- For the core engine (discovery, chunking, resume state, protocol messages, pairing), teach and review. Don't write that code unless the owner asks.
- Nothing gets merged that the owner can't explain. If something is unclear, stop and explain it.

## How work is done

- Every change follows: issue, branch, small commits, pull request, review, squash-merge.
- Branch names: `feat/`, `fix/`, `docs/`, `chore/`, `ci/`, `test/`, `refactor/`, then a short name.
- Commit messages follow Conventional Commits, for example `feat: add device discovery`.
- PR descriptions include `Closes #N` for the issue they fix.
- Bigger decisions get a note in `docs/adr/`.
- No mock data or placeholder features in the app.
- Write docs and messages in plain language.
