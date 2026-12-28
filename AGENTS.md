# Rules for coding agents

`PLAN.md` is the source of truth. If `.vapour/state.md` exists, read it first: it says where the build has got to.

- Work through the plan's stages in order. A stage is done only when its gate passes with real output.
- **Push automatically.** After each finished change, commit it and run `git push origin main` in the same turn, without asking. Check first that no key, token or personal detail is in it. If the push is refused because `origin` is ahead, run `git pull --rebase` and push once more. If it still fails, say so plainly; never leave it unsaid that work is only local.
- Tangled only: push to `origin`, never force-push. Push nothing to GitHub until the owner says the ISO is ready.
- Test only in QEMU, containers, network namespaces and temporary folders. Never write to a real disk or change this computer's settings. Never use `sudo`.
- Never commit keys, tokens or personal details. Keep the commit address set in this repository.
- Never publish a release. Make local drafts only.
- Blood does pure computation on trusted data. Rust does anything with privilege, secrets, untrusted input or firmware.
- Every part follows the module contract in appendix S of the plan, and ships its skill and schema with its code.
- Appendix W of the plan sets the code and memory-safety standard. Never sign, change or rename files from the recognised boot path, and never work round an anti-cheat.
- No stubs, faked results or weakened tests. British English.
