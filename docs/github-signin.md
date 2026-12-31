# GitHub sign-in and upload

VapourOS can publish work from the person's own GitHub account. The live ISO ships no shared token.

## Sign in

```sh
vapour github login
```

That starts host `gh auth login --hostname github.com --git-protocol https`, then `gh auth setup-git`. Arch `gh` writes the credential into the host store (`~/.config/gh/hosts.yml`, or the git credential helper). Control Software **Sign in** opens `foot` and runs the same command. `vapour github menu` lists the actions.

The live image lists Arch packages `github-cli` and `git`. `github-cli` installs `/usr/bin/gh`. On an installed system without those packages, install them with `sudo pacman -S --needed github-cli git`.

## Upload

Upload never runs on its own. After sign-in:

```sh
vapour github export DIR
vapour github upload DIR OWNER/REPO --as LOGIN --confirm
```

`export` writes session and theme files. It does not push. `upload` pushes the chosen folder to `OWNER/REPO` when that account can write the repository.

Upload is refused when:

- no GitHub account is signed in
- `--as LOGIN` is not the signed-in account
- `--confirm` is missing
- the path walks up with `..` or names a credential file
- the host credential file is world-readable
- the signed-in account cannot write the repository

The remote URL is `https://github.com/OWNER/REPO.git`. It contains no token. `git` and `gh` read the host store.

## What Blood does not do

Blood does not implement TLS, does not store a GitHub token, and does not upload automatically. `curl` and `gh` stay the host tools. See [`docs/substrate-ledger.md`](substrate-ledger.md).
