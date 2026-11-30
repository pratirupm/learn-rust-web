# Verification

What was actually run for this edition, on 2026-11-30.

Toolchain:

- `rustc 1.99.1 (58cf8f9c2 2026-10-13)`
- `cargo 1.99.1 (5f94df478 2026-08-27)`
- `bun 1.4.4`
- Astro 7.4.13, Starlight 0.43.2 (site dependencies)

## Reference app

From `reference/todo-web/`:

```console
$ cargo fmt --check          # exit 0
$ cargo clippy --all-targets -- -D warnings   # exit 0
$ cargo test                 # 28 tests, all pass
$ cargo build --release      # exit 0
```

The 28 tests are 9 unit tests (5 domain, 4 database), 7 in-process router
tests, and 12 end-to-end tests over a real socket.

## Book checks

From the book root:

```console
$ bun run check
Result (13 files): 0 errors, 0 warnings, 0 hints
23 pages checked: 0 error(s), 0 warning(s)
82 code block(s) checked: 0 problem(s)

$ bun run stats
23 pages, 12,961 prose words, 0 outside 500–2,000

$ bun run build
24 page(s) built

$ bun run links
All 892 internal links resolve.
```

`bun run verify` compares every marked Rust/HTML/TOML/Markdown fence against
`reference/todo-web/`, ignoring layout whitespace but preserving string
contents. A block that intentionally shows an intermediate state is marked
`no-verify` with a reason.

## Checkpoint progression

`bun run checkpoints` rebuilds `reference/checkpoints/00…12`, runs `cargo test`
in every checkpoint, then copies each step's test into the previous checkpoint
and expects a failure.

```console
$ bun run checkpoints
Checkpoint tests

00: ok — 0 test(s) passed
01: ok — 3 test(s) passed
02: ok — 2 test(s) passed
03: ok — 11 test(s) passed
04: ok — 10 test(s) passed
05: ok — 10 test(s) passed
06: ok — 11 test(s) passed
07: ok — 10 test(s) passed
08: ok — 10 test(s) passed
09: ok — 10 test(s) passed
10: ok — 10 test(s) passed
11: ok — 10 test(s) passed
12: ok — 28 test(s) passed

New-test progression

step 01 on checkpoint 00: failed as expected
...
step 11 on checkpoint 10: failed as expected

step 12: ship checkpoint — full reference suite, no new behavior test to fail first.

All 12 behaviors fail on the previous checkpoint and pass on their own.
```

Checkpoint 00 is a bare library, so the first test fails to compile. Checkpoints
01–11 carry the final module code but register only the routes that exist at
that step; the template base gains Pico at step 11. This keeps the snapshots
small while making the behavior gate exact. Checkpoint 12 is the complete
reference app and runs its 28-test suite. The count in each earlier checkpoint
includes the unit tests carried by the modules already present.

The checkpoints are behavior snapshots, not byte-for-byte historical copies of
every file at that moment. The final reference app remains the source of truth
for the book's code quotes.

## Deployment

- Repository: <https://github.com/pratirupm/learn-rust-web>
- Live site: <https://pratirupm.github.io/learn-rust-web/>
- Workflow run `46374911224`: verify 2m50s, build 16s, deploy 10s — all jobs
  passed.
- Live checks: home and a chapter return `200`; the title and page heading are
  present; CSS and 0xProto load from `/learn-rust-web/`; the page has no
  horizontal overflow; the chapter renders 15 code blocks.

## Visual and interaction pass

Rendered in Playwright at 1440×900 and 390×844, light and dark:

- Landing page: hero, four cards, no dev-toolbar overlay, no horizontal
  overflow.
- Chapter page (`from the outside`): sidebar, right-hand table of contents,
  terminal blocks, code blocks, and the test matrix table.
- Mobile: header fits the site title, the contents menu opens, the page has no
  horizontal overflow, and wide tables scroll inside their own frame.
- The “Start here” action navigates to `/learn-rust-web/start/who-this-is-for/`.
- Focusable controls are native links, buttons, and inputs; no custom clickable
  `div`s.
- Images carry alt text; the app screenshots are described.
- Code blocks expose a copy button and an accessible label through the site's
  `a11y.js` repairs.

A DOM audit of the landing, a chapter, and the setup page found:

- exactly one `h1` per page
- `lang="en"` on the document
- no unlabeled images, inputs, links, or buttons
- no duplicate ids

Screenshots from the pass: `/var/home/pm/Documents/lriod/book-qa/` (landing,
chapter, mobile, dark). They are QA artifacts, not part of the published site.

## What was not tested

- A custom domain. The deployment uses the GitHub Pages project URL above.
- Every page at every viewport. Representative landing, setup-adjacent, and
  code-heavy pages were rendered.
- A screen-reader walkthrough with real assistive technology. The HTML, labels,
  and focus order were checked, not announced speech.
- External links. The book links to the Rust Book, rustup, Pico, and the
  companion book; those hosts can change.

## Reproduce

```console
$ bun install
$ bun run check
$ bun run stats
$ bun run build
$ bun run links
$ cd reference/todo-web
$ cargo fmt --check
$ cargo clippy --all-targets -- -D warnings
$ cargo test
```
