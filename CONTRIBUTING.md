# Contributing

Thank you for contributing to nsh-screen-guard. Please keep changes focused and include enough information for a reviewer to reproduce and verify them.

By participating in this project, you agree to follow our [Code of Conduct](CODE_OF_CONDUCT.md).

## Development setup

Install the prerequisites listed in the [README](README.md#install): Rust 1.97 or newer, Native Shell (`nsh`) 0.11.1, and Cargo. No Node.js or npm install is needed.

Run the initial checks from the repository root:

```sh
cargo test
nsh test tests/app
```

## Build and test

Use the checks that cover your change:

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
nsh test tests/app
scripts/check-package.sh
```

For platform-specific Rust changes, also run the relevant target check when the toolchain is available:

```sh
cargo check --target aarch64-linux-android
cargo clippy --target aarch64-apple-ios -- -D warnings
```

Add or update tests for behavior changes. TSX changes should cover the hook or wrapper through the fake module; Rust changes should cover guard counting, saved platform state, and release behavior where applicable. Do not claim device or capture measurements that were not actually performed.

When documenting a measurement, include the operating system version, test environment, and date. Keep known platform limitations in the README current.

## Commits

Use [Conventional Commits](https://www.conventionalcommits.org/) with a concise English description:

```text
feat: add a platform guard
fix: restore window state after the last guard
test: cover nested guard release
docs: clarify a platform limitation
```

Common types are `feat`, `fix`, `docs`, `test`, `refactor`, `perf`, `build`, and `ci`. Keep unrelated changes in separate commits.

## Pull requests

A pull request should include:

- A clear description of the problem, the change, and any known limitations.
- The tests or checks run and their results.
- New or updated automated tests for behavior changes.
- The platform, OS version, and measurement date for device or capture claims.
- Documentation updates when commands, behavior, measurements, or supported targets change.

Keep the change scoped and avoid unrelated refactoring. Do not include generated build output, credentials, customer data, personal information, or other secrets.

## Reporting issues

Open a GitHub issue with:

- A short description of the expected and actual behavior.
- Steps to reproduce, with a minimal Rust or TSX example when possible.
- The crate and `nsh` versions, operating system and version, target platform, and device or simulator when relevant.
- Relevant error messages or logs, with credentials and personal information removed.
- Whether the problem concerns guarding, capture-state reporting, restoration after release, or a platform build.

Do not open a public issue for a security problem; use [`SECURITY.md`](SECURITY.md) instead.
