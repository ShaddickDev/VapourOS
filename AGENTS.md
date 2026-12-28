# Rules for coding agents

`PLAN.md` is the source of truth. These rules are the short form.

## Start here

1. Run `git pull --rebase` and `git status -sb`. If there are changes you did not make, leave them alone and say so.
2. Read `.vapour/state.md`. It says whether the build has started, where it has got to and the next exact step.
3. Do what the owner asked. **Start or continue the stages only when the owner says to build**, for example by giving you `PROMPT.md`. Questions and changes to the plan are not a request to build.
4. To build, read sections 0 to 3 of `PLAN.md`, your stage in section 4, and its appendices from the table below. In the very first building session, read the whole plan.

| Stage | Appendices |
| --- | --- |
| Every stage | N tests, W code standards |
| 1 Repository and CI | A layout, B Blood from Rust |
| 2 Kernel | D kernel options, I pinned Arch packages, V signing and what Epic checks |
| 3 Hardware | F profiles |
| 4 Boot animation | B, C disk, D boot and PINs, L keyboards, U animation, V unlocking, Y painted scenes |
| 5 `vapourised` and `vapour` | F, H daemon, J security, M commands, S modules |
| 6 Firewall and network | H, J, M |
| 7 VapourWC | B, D, E compositor, P looks, S slots, X hooks for AI, Z displays, and `docs/research/wayland.md` |
| 8 Shell and settings | D lock screen, L, P looks and toolkit, Q themes, R app colours, S, X places for AI, Y scenes and materials, Z displays, and `docs/research/desktop.md` |
| 9 Gaming | F, G game session, V |
| 10 Secure Boot | C, D, V |
| 11 Installer | C, D, K timing, L, V keys |
| 12 Updates and USB creator | C, D, I updates, Z USB creator |
| 13 AI | J, M, S, T AI that changes the system, X AI throughout the desktop |
| 14 Extras | Q, S, Y, Z |
| 15 Release ISO | I, V, and sections 2, 5 and 6 |

From stage 5 on, every part also follows appendix S. Find an appendix with `grep -n '^## ' PLAN.md`.

## Before you stop

Leave the work so that a different agent, knowing nothing of your session, can carry on:

- When building, update `.vapour/state.md`: stage, last passing gate, next exact step, blocked items. Name files and commands, not intentions.
- Put gate results in `docs/progress.md` and choices in `docs/decisions.md`.
- Commit and push. Say what you did not test.

## Rules

- Work through the plan's stages in order. A stage is done only when its gate passes with real output.
- **Push automatically.** After each finished change, commit it and run `git push origin main` in the same turn, without asking. Check first that no key, token or personal detail is in it. If the push is refused because `origin` is ahead, run `git pull --rebase` and push once more. If it still fails, say so plainly; never leave it unsaid that work is only local.
- Tangled only: push to `origin`, never force-push. Push nothing to GitHub until the owner says the ISO is ready.
- One agent at a time works on `main`. Any others use their own worktree and touch no common files.
- Test only in QEMU, containers, network namespaces and temporary folders. Never write to a real disk or change this computer's settings. Never use `sudo`.
- Never commit keys, tokens or personal details. Keep the commit address set in this repository.
- Never publish a release. Make local drafts only.
- The system is Rust only. The desktop environment is Rust and Blood: Blood does pure computation on trusted data (`paint`, `layout`, `theme`), and Rust does everything else.
- Niri, `cosmic-comp` and Jay are GPL-3.0. Never copy or translate their code into this MIT project.
- Every part follows the module contract in appendix S of the plan, and ships its skill, schema and AI card with its code.
- One UI toolkit, Slint, through `vapour-ui`. No first-party C, C++, Python, JavaScript or QML.
- The base is Arch Linux. Do not bring in Nix, a read-only root image or a login greeter.
- Everything works without AI. Everyday AI goes only through `vapour-assist`, never acts, and never reads the screen, keys or microphone unasked.
- Appendix W of the plan sets the code and memory-safety standard. Never sign, change or rename files from the recognised boot path, and never work round an anti-cheat.
- `linux-vapour` and its modules are always signed. Use only throwaway `TEST` keys: never make, ask for or handle the real ones.
- No stubs, faked results or weakened tests. British English.
