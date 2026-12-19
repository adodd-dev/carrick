# Carrick: product requirements

Status: draft
Last updated: 2026-12-19
Repo: github.com/adodd-dev/carrick
Website: carrick.runs-on.dev (claimed, nothing hosted yet)

## Summary

Send files between Windows, macOS and Linux devices. Pair a device once and send without approving every transfer. Transfers are end-to-end encrypted and resume after a dropped connection or restart instead of starting over.

The first release, 0.1.0, is a desktop app for the local network. Sending between networks, mobile and more come after that, on the same engine.

## Background

Sending a big file to another computer is still more annoying than it should be. Most tools work fine on a good day. On a bad day the Wi-Fi drops for ten seconds, or the laptop goes to sleep, and a 20 GB transfer starts again from zero. Every send is also a one-off: find the device, send, wait for someone to click accept, and do it all again next time, even between your own machines.

Carrick fixes those two things first. Transfers keep going through drops and restarts, and your own devices stay paired.

Carrick has its own protocol and is written from scratch. We read other projects to learn from them, but we don't copy their code, protocol or UI, and we don't use other companies' names or trademarks.

## Who it's for

Mostly people moving files between their own computers: a desktop and a laptop, a work machine and a home machine. Videos, disk images, photo libraries, big archives.

Also people sending something to a colleague or friend nearby who runs a different OS.

## How it gets used

Moving a big file to the laptop. Sam drags a 30 GB video export onto "Laptop" in Carrick. Halfway through, the laptop goes to sleep. When Sam opens the lid, the transfer carries on from 15 GB and finishes. Sam doesn't press anything.

Sending to a friend's machine for the first time. Priya and a friend have never used Carrick. Both install it, and Priya's laptop shows up in the friend's device list as nearby. The friend sends Priya a file. Priya sees who it's from, what it is and how big it is, and accepts it. They don't pair, so every transfer between them asks first.

Pairing your own devices. Sam pairs the desktop and the laptop once: the laptop shows a code, the desktop enters it, and both show the same three words. From then on, files sent between them arrive without a prompt, and the two find each other whenever they're on the same network.

A flaky connection. A transfer on hotel Wi-Fi keeps dropping. Carrick shows "Reconnecting to Desk-PC" each time, picks up where it was, and checks every piece. The finished file is identical to the original.

## Goals for 0.1.0

1. A transfer survives network drops, sleep and app restarts, and resumes without resending data that already arrived.
2. Devices pair once and then trust each other.
3. It runs on Windows, macOS and Linux and stays light when idle.
4. It's safe by default. Transfers are encrypted, nothing is accepted from strangers without asking, and nothing leaves the local network.
5. It's run like a normal open-source project, with issues, PRs, reviews, versioned releases and a changelog.

## Not in 0.1.0

- Sending whole folders (0.2.0)
- Sending to a device that's offline and delivering it later
- Clipboard and text sharing
- Sending between different networks
- Other ways to connect devices besides the network
- Mobile apps
- Folder sync
- Working with other file-sharing protocols (only after a legal check)

All of these may come later. Nothing in the protocol or the engine should make them harder.

## Requirements

Priority: must = 0.1.0 can't ship without it; should = can slip to a 0.1.x patch.

### Identity

- R1 (must): Each install creates a device identity (a keypair) on first run and keeps it.
- R2 (must): A device has a name, the hostname by default, which the user can change.
- R3 (must): The app shows this device's name and a short fingerprint.

### Finding devices

- R4 (must): Computers running Carrick on the same network find each other without internet access.
- R5 (must): If they don't, the user can connect by IP address or hostname.
- R6 (should): Connecting by a code or QR that includes the address.
- R7 (must): When no devices show up, the app explains the usual causes (firewall, guest Wi-Fi, VPN) and offers the manual options.
- R8 (should): Discovery quietens down when the app is idle.

### Pairing

- R9 (must): One device shows a code or QR, and the other enters or scans it.
- R10 (must): Both screens then show the same few words, and the user confirms they match. This stops anyone in between from pretending to be the other device.
- R11 (must): Paired devices are remembered and reconnect by themselves when they're on the same network.
- R12 (must): A paired device can be renamed or removed.
- R13 (must): Transfers from an unpaired device always need the user to accept them.
- R14 (should): Auto-accept from a chosen paired device.

### Sending and receiving

- R15 (must): Send one or more files by dragging them onto a device or picking them.
- R16 (must): The receiver sees who is sending, the file names, the count and the total size, and can accept all, accept some or decline.
- R17 (must): Progress per file and in total, with speed and time left.
- R18 (must): Files go to a folder the user picks. An existing file is never overwritten without asking.
- R19 (must): Every file is checked against the sender's hashes before it counts as done.
- R20 (must): Either side can cancel. A cancelled transfer never leaves a half-written file under the real file name.
- R21 (must): Works with single files of at least 50 GB and transfers of at least 10,000 files.

### Resume

This is the reason Carrick exists, so these get the most testing.

- R22 (must): When the connection drops, the transfer pauses and continues once the devices can reach each other again. Data that already arrived and passed its check is not sent again.
- R23 (must): A transfer survives either app being closed or crashing, and continues after a restart.
- R24 (must): A transfer survives sleep, a change of Wi-Fi network and an IP address change.
- R25 (must): The user can pause and resume by hand.
- R26 (must): The app shows when a transfer is paused, reconnecting, checking or resumed, in plain words.
- R27 (must): Corrupted data is caught and only the bad part is fetched again.
- R28 (must): If a source file changes while a transfer is paused, Carrick notices and tells the user. It never mixes old and new data.
- R29 (should): Unfinished transfers can be thrown away, and their partial data is cleaned up.

### History

- R30 (must): A list of sent and received transfers, which can be filtered by device.
- R31 (must): Open a received file or show it in its folder.
- R32 (should): Send a past transfer again.
- R33 (should): Clear the history without deleting files.

### The app

- R34 (must): Lives in the tray or menu bar. Closing the window doesn't stop transfers.
- R35 (should): Can start on login.
- R36 (must): Settings for device name, download folder, auto-accept per device, start on login and update channel.
- R37 (should): Notifications for incoming requests and finished transfers.
- R38 (should): A command-line tool that can list devices, send files and show status, using the same engine as the app.
- R39 (must): Light and dark mode, following the OS.

### Updates

- R40 (must): The app checks for updates and installs them when the user agrees. Updates are signed and the signature is checked.
- R41 (should): A stable channel (the default) and a release-candidate channel for people who want to test.
- R42 (must): An update never interrupts a running transfer without asking first.

## Quality bar

These numbers are starting points. If one turns out to be unrealistic, change it here and write down why.

- Speed: at least 80% of what the slower link can really do, on gigabit Ethernet and on 5 GHz Wi-Fi.
- After the network comes back, data is moving again within 5 seconds.
- Idle: close to zero CPU and low memory. The exact budget is set once the stack is chosen.
- Installer under 20 MB if the stack allows it.
- The window opens in under a second on an average machine.
- No corrupted files, ever.
- Connections are encrypted, devices are authenticated by their keys, and no ports are open beyond what discovery and transfers need. There's a written threat model.
- No telemetry, no accounts and no third-party servers by default. The website has no trackers either.
- Usable with the keyboard alone, with visible focus, WCAG 2.2 AA contrast and screen-reader labels. Respects reduced-motion settings.
- Supported: Windows 10 and 11 (x64), macOS 13 and later (Apple Silicon and Intel), Linux x86-64 (tested on Ubuntu LTS and Fedora).
- Two Carrick versions with the same protocol major version can always send to each other. An older version gets a clear message instead of a confusing failure.

## Protocol

- Written down in `docs/protocol.md` before it's built, and kept up to date.
- Versioned from the first message. Both sides agree on the highest version they share.
- Unknown fields are ignored. New features are agreed during the handshake, never assumed.
- A transfer is described by a manifest of files, sizes and hashes. That's what makes resume and checking possible.
- Data is checked in pieces, so one bad piece doesn't mean sending the whole file again.
- Leaves room for later features (folders, offline delivery, other networks, sync) without breaking version 1.

## Design

- Brand, design system and screen designs are agreed before any screen is built.
- Screens: devices (this one, paired, nearby), send, transfer progress including the reconnecting states, incoming request, pairing, history, settings, tray menu, and the empty and error states.
- Status comes first. The most important thing on screen is what's happening to your files.
- Little chrome, platform conventions, no decoration for its own sake. Animation only where it helps you see what changed.
- Wording is plain and calm, for example "Lost connection to Desk-PC. Carrick will continue when it's back."
- The app is built from real data from the start. No mock screens.

## Releases and versions

- Semantic versioning. We stay on 0.x until the protocol is stable. While on 0.x, a change that breaks the protocol bumps the minor version.
- One place holds the app version. It only changes in a release PR.
- The protocol has its own version number.
- The changelog is generated from commit messages (Conventional Commits) in Keep a Changelog format, then edited by hand where it reads badly.
- To cut a release: merge a release PR, push a signed tag, let CI build a draft release, smoke-test the installers on real machines, then publish. Nothing gets uploaded by hand.
- Order: alpha pre-releases while building, then a feature freeze and a release branch, then release candidates, then stable. After the freeze only fixes for blockers and regressions go in. Stable is the same code as the last release candidate.
- Each release has installers for all three systems, the command-line tool, checksums and signed update files.
- Release notes have a short summary, the changes grouped by type and credit for contributors.
- Patch releases come from the release branch while `main` moves on.
- The update-signing key is backed up offline. If it's lost, installed copies can never update again.

## How we work

- Every change goes through an issue, a branch, small commits, a PR, CI and a review, then a squash-merge.
- `main` is protected: no direct pushes, CI must pass, no force-pushes. Commits and tags are signed.
- Bigger decisions get a short note in `docs/adr/` that says what we picked, what else we looked at and why.
- Security problems are reported privately through GitHub's private vulnerability reporting, as described in `SECURITY.md`.
- I'm writing the core engine myself (discovery, chunking, resume state, protocol messages, pairing). AI tools can explain things, review and write boilerplate, but nothing gets merged that I can't explain.
- I'm the only author. AI tools never commit, push, open PRs or comment on GitHub under their own name, and never add Co-Authored-By lines, "Generated with" footers or any other credit to commits, PRs, issues, code or docs. I make every commit and PR myself.
- AI tools explain as they go. I'm still learning git, Rust and the tooling, so every step comes with what to click or type, what it does and why, one step at a time. New terms get a one-line explanation the first time they come up. When there's a choice, they say what they'd pick and why.

## Repo layout

What lives where, so nothing gets scattered:

- `README.md`: what Carrick is, status, install, how to build
- `AGENTS.md`: rules for AI assistants (`CLAUDE.md` imports it)
- `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, `SECURITY.md`
- `CHANGELOG.md`: added with the first release
- `docs/prd.md`: this document
- `docs/protocol.md`: the protocol spec
- `docs/security.md`: the threat model
- `docs/design/`: brand, design system and screen designs
- `docs/adr/`: decision records, numbered (`0001-tech-stack.md`)
- `.github/`: issue and PR templates, CI workflows
- Code folders are decided with the tech stack.

## Timeline

Seven weeks to 0.1.0. The order matters more than the dates. If something has to give, the date moves and the release candidate stays.

1. Name checks, brand, design system and screen designs. Repo set up. Stack chosen.
2. Project skeleton, CI on all three systems, device identity, discovery on a real network.
3. Protocol spec, sending a file for real, release pipeline. 0.1.0-alpha.1.
4. Checking and resume after drops and restarts.
5. Automated tests that break the network on purpose, threat model, pairing. 0.1.0-alpha.2.
6. History, settings, updater, accessibility pass. Feature freeze. 0.1.0-rc.1.
7. Testing the release candidate, blocker fixes only, docs, website. 0.1.0.

If we fall behind, drop the shoulds first, then the release-candidate channel, then signing on one OS. Never drop resume, the network tests, pairing security or the release-candidate step.

## Done means

- Every must requirement works on Windows, macOS and Linux in the smoke test.
- The automated tests show resume works after a pulled cable, after killing either app, with a 50 GB file and with 10,000 files.
- No open bugs that lose data or weaken security.
- Speed and idle numbers are measured and published in the README.
- README, CONTRIBUTING, SECURITY, the protocol spec and the threat model are published, and the website links to the downloads.

Longer term: 20 or more outside contributors with merged PRs within a year, and the engine published as a crate other people can build on.

## Risks

- I'm learning parts of the stack as I go, so the engine may take longer than planned. Tasks stay small, and the timeline says what to cut.
- Firewalls, VPNs and networks that block discovery will break the first-run experience for some people. Manual connection exists for that, and testing on real networks starts in week 2.
- Code signing costs money on macOS and Windows. 0.1.0 can ship unsigned with clear install notes if it has to.
- Losing the update-signing key would strand every installed copy. It's kept in CI secrets with an offline backup.
- Scope creep. The "Not in 0.1.0" list and the feature freeze are there to stop it.
- Libraries we depend on change. Versions are pinned, and we read changelogs before upgrading.

## Terms

- Pairing: confirming once that two devices trust each other.
- Manifest: the list of files, sizes and hashes that describes a transfer.
- Chunk: a piece of a file that's sent and checked on its own.
- Resume state: what the receiver has saved about which chunks arrived and passed their check.

## Still to decide

- Tech stack and architecture. Requirements: one engine shared by the app and the CLI, kept separate from the UI so a UI crash doesn't kill a transfer. It must build on all three desktop systems, meet the quality bar and be workable in RustRover on Windows. Rust for the engine is the current plan. The UI toolkit and networking library are open.
- Release tooling (what generates the changelog and drafts the release).
- Licence: confirm MIT, or switch to MIT/Apache-2.0 before outside contributions start.
- Whether to sign macOS and Windows builds for 0.1.0, or ship unsigned with clear install notes.
- Translation setup.
- Test machines: at least two, ideally on different systems.
