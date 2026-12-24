---
name: cronus-release
description: Use when a version of Cronus is to be published as a release on GitHub.
argument-hint: "[version]"
disable-model-invocation: true
---

# Releasing Cronus

A published release cannot be taken back: copies are downloaded, installed programs read it and others fetch its tag. So everything is prepared and checked as a draft, and each step that leaves the device waits for a yes of its own.

Asked for: $ARGUMENTS (nothing: propose the next version from `[Unreleased]` in `CHANGELOG.md` and ask)

## Gates

Check all of these first and report every one that fails. With any failing, publish nothing; only the local preparation below may be done.

| Gate | How to see it |
|---|---|
| On `master`, clean tree, not behind `origin/master` | `git status`, `git fetch`, `git log` |
| The product has its key | `KEY` in `crates/cronus-delivery/src/origin.rs` is not `None` |
| The installer can be signed | the person names the signing command for `-SignCommand` |
| The list can be signed | `minisign` is installed and the person has the secret key |
| There is something to release | `[Unreleased]` has entries and `v<version>` is not a tag or a release |

Without the key every installed copy refuses the list; without code signing the installer is for trials only. Both are decisions of the person, made once before the first release. The secret key stays outside the project: never read it, ask for its path only, and let the person type every command that uses it.

## Steps

1. **Version.** Set `version` under `[workspace.package]` in `Cargo.toml`, then `cargo update --workspace`.
2. **Changelog.** Move the entries of `[Unreleased]` under `## [X.Y.Z] - YYYY-MM-DD` below it, and keep an empty `[Unreleased]`. Fix the comparison links at the bottom to point to `cronusio/cronus`.
3. **Check.** Run the checks of `/cronus-build check`, the trial ones included.
4. **Commit** `chore(release): vX.Y.Z`, then ask before `git push`.
5. **Build** from the pushed commit: `powershell -ExecutionPolicy Bypass -File packaging/windows/build.ps1 -SignCommand '<command>'`. `Get-AuthenticodeSignature` must answer `Valid` for the installer and for both programs in `target/x86_64-pc-windows-msvc/release`.
6. **List.** When there is an earlier release, `gh release download --pattern releases.json --dir target/installer --clobber`; for the first one there must be no `releases.json` there. Then:

   ```powershell
   pwsh .claude/skills/cronus-release/list.ps1 -Version X.Y.Z -Installer target/installer/cronus-X.Y.Z-x64-setup.exe -List target/installer/releases.json
   ```

7. **Sign the list.** The person runs `minisign -S -H -s <secret key> -m target/installer/releases.json`. Check it with `minisign -V -P <KEY> -m target/installer/releases.json`. Do not touch the file afterwards.
8. **Draft**, which makes no tag and can be deleted with `gh release delete vX.Y.Z`:

   ```powershell
   gh release create vX.Y.Z --draft --target <full commit id> --title "Cronus X.Y.Z" --notes-file <the changelog section> target/installer/cronus-X.Y.Z-x64-setup.exe target/installer/releases.json target/installer/releases.json.minisig
   ```

   Download the assets of the draft into an empty folder and compare their digests with the local files.
9. **Publish.** Show the draft and say what becomes permanent. Only after an explicit yes to this very release: `gh release edit vX.Y.Z --draft=false --latest`.
10. **Verify.** `releases.json` and `releases.json.minisig` from `https://github.com/cronusio/cronus/releases/latest/download/` pass `minisign -V`, and the address in the list downloads a file of the listed digest.

Never publish a release as a pre-release, which installed copies do not see, and never replace a file of a published one: publish the next version.

## Report

The version, the address of the release or of the draft, the commit, what was pushed, and for each how it is removed or that it cannot be. Name every gate that stopped you.
