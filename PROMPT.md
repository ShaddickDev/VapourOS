Read `PLAN.md` in this repository from start to finish. It is the complete plan for VapourOS, a gaming-first Linux distribution in Blood and Rust. Build all of it, from this empty repository to an ISO that installs and boots in QEMU.

How to work:

- If `.vapour/state.md` exists, read it first and continue from there. Otherwise start at stage 1.
- Work through stages 1 to 15 in order. A stage is done only when its gate passes with real output saved in `docs/progress.md`. Then commit, push and start the next stage straight away.
- Do not ask me questions and do not stop between stages. Take the plan's default. Where there is none, choose the simplest option that passes the gate and note it in `docs/decisions.md`.
- Update `.vapour/state.md` before every commit, so that a new session can carry on.
- If something is still blocked after three different attempts, write the exact error and what I must do under *Blocked* in `state.md`, leave that feature out, and carry on.
- Build every part so that it can be replaced and changed by AI, as appendices S and T say. This starts in stage 5, not at the end.
- Never fake a result, weaken a test or commit a stub.

These limits hold even when they block a gate:

- Test only in QEMU, containers, network namespaces and temporary folders. Never write to a real disk, USB stick or partition.
- Never use `sudo`, and never change this computer's boot files, EFI variables, TPM, firewall, network or services.
- Treat `~/VapourOS-old`, `~/vapour-gemini` and `~/vapour-worktrees` as read-only.
- Never commit or print a private key or token. Never publish a release; make local drafts only.
- Use Tangled only. Push nothing to GitHub and add no GitHub remote until I say the ISO is ready for it.
- Never bypass or mislead an anti-cheat.

You may commit and push to this repository's `origin` without asking, but never force-push.

Finish only when stage 15 passes or everything left is under *Blocked*. Then give me the report described in section 5 of the plan.
