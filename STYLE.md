# House style

Every page in this book follows these rules. Short paragraphs, one idea at a
time, nothing to trip over. `bun run lint` enforces the hard rules; the rest is
craft, checked by reading each step as a person who has written a little Rust
but has never put an application on the web.

This guide is adapted from *Learn Rust with Tests*, *Learn Rust with DSA*,
*AoC-Ready Rust*, and *Cadence*. The voice and the chapter machinery are the
same. The subject is new: HTTP, HTML, SQLite, and async Rust.

## Who this book is for

Readers who can already program in another language: variables, functions,
loops, lists, and enough terminal to run a command. They have never written
Rust, used Git, built a web server, used a database, or written async Rust.
Every page is written for a smart, motivated person meeting this material for
the first time. Comparisons to classes, interfaces, null, exceptions, and
garbage collection are allowed; a specific previous language is never assumed.

## The voice

- **"We" build together; "you" type and decide.** Never "I".
- **Plain words first.** Jargon only when the build needs it, defined right
  where it first appears.
- **Short sentences, short paragraphs** (2–4 sentences). If a paragraph needs a
  fifth sentence, it probably wants to be two paragraphs.
- **Warm, never condescending.** If something looks strange, say so and explain
  it. "This looks like a lot — it's three lines" beats silence.
- Contractions are fine. Light humor is fine. Exclamation marks, rarely.
- Do not use "just", "simply", "obviously", "of course", or "easy". They make a
  stuck reader feel stupid.

## Step anatomy

Every teaching step follows the same shape:

1. **Opening: 2–4 short paragraphs.** What we're adding, why it matters, what
   it will feel like when it works. No lists, no meta ("in this step you will
   learn…"), no time estimates.
2. **New words.** A short list or table of the Rust and web words this step
   introduces, each with a one-line plain-language meaning.
3. **The behavior.** One sentence that states the contract the test will check.
4. **Write the failing test.** The test code, the file it lives in, the exact
   command, and the real failure output.
5. **Make it pass.** The smallest change that satisfies the test, the exact
   command, and the real passing output.
6. **Clean up.** Rename, split, or simplify while the test protects the
   behavior.
7. **If something went wrong.** Real messages and the fix, as plain text.
8. **Save this step.** A short Git sequence: `status`, `add`, `commit`.
9. **Going deeper.** Optional depth at the end, wrapped in
   `<details>…</details>`. Skippable without missing the build.
10. **A one-line closing** that points at what's next — never "step 4".

Target length: **700–1,400 words** for a First Rust step, **700–2,000 words**
for an app or security step. Code blocks and terminal
transcripts are not prose; a code-heavy step can run longer without exceeding
the reader-facing target. Start pages and appendices are shorter.

## Hard rules (enforced by `bun run lint`)

- **No CI vocabulary:** CI, workflow, gate, pipeline. The book does not teach
  continuous integration.
- **No test-state checkpoint vocabulary:** "red test", "green test",
  "checkpoint". A test *fails* or *passes*. "Tag" means a Git tag.
- **No chapter-number cross references** ("chapter 7", "as we saw in step 3").
  Use "later in the book", "in a moment", "as we just saw".
- **No time estimates** and no "you build / answer key" meta blocks.
- **No invented output.** Every command and every line of output comes from a
  real run on the pinned toolchain in `rust-toolchain.toml`.
- **No assumed Rust.** Every Rust, Git, SQL, HTTP, and async word is defined
  where it first appears. "As you know", "recall that", and "obviously" are
  banned.
- **No deprecated crates.** Askama is used through its own `Template` trait;
  `askama_axum` is not part of this book.
- **No JavaScript in the app.** The finished todo app works with JavaScript
  disabled. The book site's own scripts are separate.
- **No custom CSS in the app.** Pico CSS, classless, from a CDN, is the whole
  stylesheet.

## Code presentation

- **File quotes carry a title:** ` ```rust title="src/domain.rs" `. The title
  bar is how the reader knows what file the block belongs to.
- **Quotes are verified.** A file quote carries a marker directly above the
  fence; `bun run verify` checks the lines against the reference app:

  ```
  <!-- verify: src/domain.rs -->
  ```rust title="src/domain.rs"
  ```
  ```

  A block that intentionally shows code not in the final app uses
  `<!-- no-verify: reason -->`.

- **Terminal blocks show the `$` prompt.** Commands are `$`-prefixed; output
  follows on the lines below, exactly as it appeared. One block per step.
- **Git output is real too.** Hashes, branch names, and paths will differ on
  the reader's machine; say so in the sentence after the block. Never invent a
  hash.
- **Elisions are a lone `...` line** inside a block, or `...` inline. Never
  silently drop lines.
- **Keep blocks small** — aim for 25 lines or fewer. Quote the interesting
  part, not the whole file.
- **Every code block is followed by at least one sentence** saying what to look
  at or what should happen next.

## Asides

- `:::tip` — advice that makes life easier.
- `:::note` — context that prevents confusion.
- `:::caution` — something that will bite, with the fix.
- `<details>` — "Going deeper" depth, at step end only.

Use at most a handful per step. If everything is highlighted, nothing is.

## Vocabulary

| Avoid | Prefer |
| --- | --- |
| instantiate, invoke, utilize, leverage | create, call, use |
| prior to, in order to | before, to |
| refactor | clean up the code |
| execute | run |
| repo | repository, project |
| red test, green test | a failing test, a passing test |
| checkpoint | commit, save the state |
| easy, trivial | small, short, gentle, familiar |
| endpoint (first use) | the URL the server answers |
| desugar, monomorphize | (leave it for "Going deeper", and define it) |

## Checklist for every step

- [ ] Opening is plain-language, short, and free of meta
- [ ] Every new Rust or web word is defined at first use
- [ ] The behavior is one sentence before the test
- [ ] The test is written and shown failing before the code
- [ ] One idea per section; headings say what the section does
- [ ] Every code block has a following "what to look at" sentence
- [ ] Errors get their real message and a plain-language fix
- [ ] Git words are defined at first use
- [ ] No banned vocabulary (`bun run lint` is clean)
- [ ] No chapter numbers, no CI talk, no time estimates
- [ ] "Going deeper" is genuinely skippable
- [ ] Length within 700–1,400 (First Rust) or 700–2,000 (app/security)
- [ ] Code still matches the reference app (`bun run verify` is clean)

## Tooling

```
bun run dev          # local site
bun run build        # production build
bun run lint         # prose rules
bun run stats        # prose word counts
bun run verify       # quoted code matches the reference app
bun run app:check    # fmt, clippy, and tests in the reference app
bun run check        # Astro check, lint, verify
bun run links        # internal links in the built site
```
