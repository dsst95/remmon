# Contributing

Thanks for helping improve Remmon. Bug reports, feature proposals,
documentation improvements, and pull requests are welcome.

Please read and follow the [Code of Conduct](CODE_OF_CONDUCT.md) in all project
spaces.

## Before starting

- Search existing issues and pull requests before opening a new one.
- For a bug, include reproducible steps, expected and actual behavior, and
  relevant system information.
- Discuss substantial features, behavior changes, and new dependencies in an
  issue before investing in a large implementation.
- Keep changes focused. Separate unrelated cleanup or formatting from a
  functional change.

## Development environment

### Requirements

- Git.
- Rust stable with Cargo. Use the edition and minimum supported Rust toolchain
  declared in `Cargo.toml`.
- Native development libraries required by Slint's Wayland/femtovg backend.
  Package names vary by distribution; install the packages that provide the
  Wayland, XKB, graphics, and pkg-config development files. `cargo build`
  reports missing native libraries when they are not present.
- A graphical desktop session is needed to run the application. Headless CI
  validates build, lint, documentation, tests, dependency policy, and auditing,
  but does not launch the UI.

For Rust component and contributor tooling:

```sh
rustup toolchain install stable --component rustfmt --component clippy
rustup default stable
cargo install cargo-deny cargo-audit cargo-llvm-cov slint-tr-extractor
```

Use a dedicated PO editor or another third-party translation tool listed in
the [Slint translation guide](https://docs.slint.dev/latest/docs/slint/guide/development/translations/#translating-strings).
Check the installed tools:

```sh
rustc --version
cargo --version
cargo fmt --version
cargo clippy --version
cargo deny --version
cargo audit --version
cargo llvm-cov --version
slint-tr-extractor --version
```

### Clone and build

```sh
git clone https://github.com/dsst95/remmon.git
cd remmon
cargo build
cargo test
```

The first build downloads dependencies. Build output is written to `target/`.
Run the desktop application with:

```sh
cargo run
```

If a graphical session or a required native library is unavailable, `cargo
run` cannot validate the UI. In that case, continue to report which host-side
checks you could run.

## Project layout

- `src/main.rs` contains the application entry point, locale selection, and
  top-level application setup.
- `ui/mainWindow.slint` contains the Slint window, menus, callbacks, and UI
  properties.
- `build.rs` configures the Slint compiler and bundles translations from
  `lang/`.
- `lang/` contains translation templates and catalogs for each supported
  locale.
- `Cargo.toml` defines dependencies and the Rust toolchain requirement.
- `.github/workflows/` contains CI and release automation.

Keep Rust logic and Slint UI responsibilities separate where practical. UI
behavior should be connected through callbacks rather than duplicated in the
source and UI descriptions.

## Making changes

Create a topic branch from the current default branch:

```sh
git switch -c describe-your-change
```

Use conventional commit messages. The changelog generator expects commit
subjects such as `feat: add sensor decoding`, `fix: handle empty packets`, or
`docs: update setup instructions`. Small commits are welcome when they preserve
an understandable review history. Do not include generated build output or
unrelated local configuration.

For pull requests, use a conventional commit title as well. This applies to
the pull request title and to the squash commit created when the PR is merged.
Use `!` for breaking changes, for example `feat!: replace the sensor API`.
Common types are:

- `feat`: a user-visible feature.
- `fix`: a bug fix.
- `docs`: documentation changes.
- `perf`: a performance improvement.
- `refactor`: a code change that neither fixes a bug nor adds a feature.
- `test`: tests only.
- `chore`: maintenance work.
- `ci`: CI or release automation.
- `build`: build system or dependency changes.

When changing behavior, add or update tests that exercise the observable
result. Keep unit tests in the Rust module that owns the behavior and isolate
host-side logic from UI or platform state where practical. Run the focused
tests while developing:

```sh
cargo test
```

For changes that require a graphical session or platform-specific behavior,
describe the environment and manual validation performed.

### Rust style

The repository uses `rustfmt` with two-space indentation. Format all Rust
code before submitting:

```sh
cargo fmt --all
```

Do not make broad formatting changes unrelated to your change. Follow existing
Rust naming and error-handling patterns and avoid adding dependencies without
an issue, a clear need, and a license-policy review.

### Slint UI changes

Changes to `ui/*.slint` may affect translation extraction and native
layout behavior. Check the UI in a graphical session at a normal window size
and at a smaller size where practical. Preserve callback names and behavior
unless the change deliberately updates the public interaction contract.

### Translations

The application bundles translations from `lang/` and uses Slint's `@tr(...)`
markup. When adding or changing translatable strings:

1. Extract the template:

   ```sh
   slint-tr-extractor -o lang/remmon.pot slint-project.json
   ```

2. Merge the template into the maintained `.po` catalogs and update each
   translation with the appropriate translated text. Use a dedicated PO editor
   or another third-party tool from the
   [Slint translation guide](https://docs.slint.dev/latest/docs/slint/guide/development/translations/#translating-strings).
3. Rebuild and launch the application, then verify that the locale is selected
   and that translated text fits in the UI.

Do not silently delete translation entries or change catalog metadata without
reviewing their impact. If a locale is incomplete, leave an appropriate
fallback rather than adding machine-generated translations without review.

## Validation

Run the checks relevant to the change from the repository root. The complete
host-side CI-equivalent set is:

```sh
cargo fmt --all -- --check
cargo build --verbose
cargo clippy --all-targets --all-features -- -D warnings
RUSTDOCFLAGS='--deny warnings' cargo doc --all-features
cargo test --verbose
cargo deny check
cargo audit
cargo llvm-cov --all-features --workspace --lcov --output-path lcov.info
```

`cargo fmt --all` applies formatting when the check reports differences.
`cargo clippy --all-targets --all-features -- -D warnings` must be clean,
including warnings in test and build targets.

Dependency policy and vulnerability checks can require network access. Audit
findings should be resolved or clearly documented; do not suppress them solely
to make a check pass.

For UI changes, also run `cargo run` in a graphical session and exercise the
affected interaction. Report the platform, display server, and hardware or
input behavior relevant to manual validation.

## Pull requests

Before opening a pull request:

- Rebase or update your branch from the current default branch.
- Run the applicable validation commands and review the diff.
- Add or update tests and documentation for behavior changes.
- Include translated catalogs and templates when translatable UI text changes.
- Update [README.md](README.md) when setup, supported behavior, or public usage
  changes.
- Complete the pull request template and identify checks that could not run.
- Link the related issue, or explain why no issue is available.

In the pull request description, explain **what** changed, **why** it changed,
and **how** it was validated. Call out platform assumptions, manual UI testing,
or follow-up work clearly. Keep the change reviewable and avoid committing
generated coverage output such as `lcov.info`.

Maintainers may ask for changes before merging. Responsiveness and small
follow-up revisions help keep the review process moving.

## Releases

Release automation is maintained through GitHub Actions. Maintainers publish
versioned tags in the form `vMAJOR.MINOR.PATCH`; pushing such a tag triggers the
release workflow, which creates a GitHub release using the changelog.
Do not create or move release tags unless you are explicitly authorized to do
so.

### Preparing a changelog

Release changelogs are generated with
[`git-cliff`](https://git-cliff.org/). Install it from the repository root:

```sh
cargo install git-cliff
git cliff --version
```

The repository's `cliff.toml` contains the changelog template and commit
classification. To prepare a release entry, create a topic branch from the
current default branch and generate `CHANGELOG.md`:

```sh
git switch master
git pull --ff-only
git switch -c docs/changelog-vMAJOR.MINOR.PATCH
git cliff --tag vMAJOR.MINOR.PATCH --output CHANGELOG.md
```

Review the generated file and adjust the release entry if commit messages are
missing or inaccurate. Adjust the release version in `Cargo.toml`.
Commit the result and open a pull request:

```sh
git add CHANGELOG.md
git commit -m "docs: prepare changelog for vMAJOR.MINOR.PATCH"
git push -u origin docs/changelog-vMAJOR.MINOR.PATCH
```

Open a pull request against `master` and wait for it to be reviewed and merged.
Do not push the changelog commit directly to `master`. After the pull request
is merged, update the local default branch and create the matching release tag
only if you are authorized to publish releases:

```sh
git switch master
git pull --ff-only
git tag vMAJOR.MINOR.PATCH
git push origin vMAJOR.MINOR.PATCH
```

The tag must match the version in `Cargo.toml`. If `CHANGELOG.md` already exists,
use `git cliff --tag vMAJOR.MINOR.PATCH --prepend CHANGELOG.md` for the next
release entry instead of replacing the file.
