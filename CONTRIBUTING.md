# Contributing to nuvek-web

Thanks for taking the time to help. Bug reports, ideas, documentation fixes and code are all
welcome. This guide says how to get a change from an idea to a merged pull request.

Everyone taking part is expected to follow the [Code of Conduct](CODE_OF_CONDUCT.md).

**Security problems are not reported in issues.** Follow [SECURITY.md](SECURITY.md) and use
GitHub's private vulnerability reporting.

## Reporting a bug

[Open a bug report](https://github.com/jean1880/nuvek-web/issues/new?template=bug_report.yml).
Search the [open and closed issues](https://github.com/jean1880/nuvek-web/issues?q=is%3Aissue)
first, and try `master`, where fixes land before a release.

**Review everything you paste for secrets.** Logs and configuration can hold tokens, hostnames and
file paths. Replace anything sensitive with `****` before you post.

## Before you write code

**Open an issue first for anything bigger than a small fix**: a new feature, a new cargo feature,
a change of behaviour or a new dependency. A short discussion up front avoids a pull request that
cannot be merged as written. Typo fixes, small documentation fixes and obvious bug fixes can go
straight to a pull request.

The rules that most often decide a review:

- **Secret-free by construction.** The crate reads environment variables; it never holds or logs a
  value.
- **Every feature builds on its own.** `--no-default-features --features config` must keep working.
- **No `unwrap`, `expect` or `panic!` outside tests.**
- **Nothing assumes one deployment.** A path, port or name that would differ elsewhere is the
  caller's.

## Setting up

You need stable Rust.

```bash
git clone https://github.com/jean1880/nuvek-web.git
cd nuvek-web
```

## Testing

What CI runs, and what to run before you push:

```bash
cargo fmt --check
cargo clippy --all-features -- -D warnings
cargo test --all-features
cargo clippy --no-default-features --features config -- -D warnings
cargo test --no-default-features --features config
cargo deny check bans licenses sources
```

- **A bug fix** comes with a test that fails without the fix.
- **New logic** comes with unit tests beside it.

## Commits

Commits follow [Conventional Commits](https://www.conventionalcommits.org/):

```text
fix(serve): refuse a path that leaves the static root
feat(config): add a reader for a comma-separated list
```

- **Types**: `feat`, `fix`, `docs`, `refactor`, `perf`, `test`, `build`, `ci`, `chore`, `style`.
- **Subject**: says what is now true, in lower case, without a full stop.
- **Body**: explains why, when the subject alone doesn't. Mention a breaking change as
  `BREAKING CHANGE:` in the footer.
- **Sign off every commit** (`git commit -s`). The `Signed-off-by:` line certifies the
  [Developer Certificate of Origin](https://developercertificate.org/): that you wrote the change
  or otherwise have the right to submit it under the project's licence. Pull requests with
  unsigned commits are not merged.

Write prose in Canadian English (colour, behaviour, centre, licence as a noun). Code identifiers
keep their own spelling.

## Pull requests

1. Run the checks above and make sure they pass.
2. Open the pull request against `master`. Its title follows the Conventional Commits format.
3. Link the issue with `Fixes #123`, so it closes on merge.
4. Update the README when a feature, function or environment variable changes.

Releases are cut by the maintainer. Leave the version in `Cargo.toml` alone.

## AI-assisted contributions

Using AI tools in a contribution is fine. The responsibility for it stays with you: say so in the
pull request, understand every line, and run the checks yourself.

## Licence

nuvek-web is released under the [MIT Licence](LICENSE). By contributing, you agree that your
contribution is licensed under the same terms, and you certify the Developer Certificate of Origin
with your `Signed-off-by:` line.
