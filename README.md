# Learn Rust Web with Tests

A book about Rust, tests, and the web. We build a server-rendered todo app one
failing test at a time: axum, Askama, SQLx with SQLite, tokio, and Pico CSS. No
JavaScript, no frontend framework, no custom stylesheet.

Status: **second edition complete** — 29 chapters in seven parts: Rust from
zero, a single-user app, then accounts and security. The book is live at
<https://pratirupm.github.io/learn-rust-web/>.

The site is built with [Astro Starlight](https://starlight.astro.build/) and
Bun. See [VERIFICATION.md](VERIFICATION.md) for the commands and results.

## Development

```console
$ bun install
$ bun dev
```

The dev server runs at <http://localhost:4321/learn-rust-web/>.

## Checks

```console
$ bun run lint         # house style
$ bun run stats        # prose word counts
$ bun run verify       # quoted code matches the reference app
$ bun run checkpoints  # per-step tests pass, and fail on the previous step
$ bun run app:check    # cargo fmt, clippy, tests (single-user)
$ bun run app:auth-check # cargo fmt, clippy, tests (accounts/security)
$ bun run checkpoints  # three sequences: per-step tests fail on the previous step
$ bun run check        # Astro check, prose lint, code verification
$ bun run build        # production site
$ bun run links        # internal links in the built site
```

## Layout

```text
src/content/docs/        the book: start pages, four parts, appendices
src/styles/              fonts and theme
public/fonts/            0xProto woff2 files and OFL license
public/images/           screenshots of the finished app
scripts/                 prose lint, stats, link checker, code verification
reference/todo-web/      the tested single-user app, not published
reference/todo-web-auth/ the tested accounts/security app, not published
reference/checkpoints/   generated per-step snapshots, not published
scripts/                 prose lint, stats, link checker, code verification, checkpoints
STYLE.md                 house style for every page
CODE-STYLE.md            Rust web conventions
rust-toolchain.toml      pinned Rust toolchain
```

## Reference app

`reference/todo-web/` is the final state of the app. Every titled code block in
the book is checked against it by `bun run verify`. The app is not linked from
the site and is not part of the reader's path.

```console
$ cd reference/todo-web
$ cargo test
$ cargo run
```
