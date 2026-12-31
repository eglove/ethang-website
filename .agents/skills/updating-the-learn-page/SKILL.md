---
name: updating-the-learn-page
description: 'Use this skill when updating the /learn curriculum on ethang.dev: adding, replacing, reordering, or removing a stage or a source, or rewriting the list. Covers the thesis the list is built on, the source preference for master.dev and infinite.academind.com, the data-file invariants the build enforces, and the verification steps. Do not use it for blog posts, tips, or the home page.'
---

# Updating the Learn page

`/learn` is a curated curriculum for people who write software with AI assistance. It is
data, not prose: `content/learn.toml` holds every stage and source, and
`src/pages/learn.rs` renders structure. Changing the curriculum is almost always a change to
the TOML alone.

## The list is open to total rewrite

Nothing in `content/learn.toml` is sacred. Stage names, order, groupings, notes, the number of
stages, and the entries themselves can all be replaced wholesale when a better shape is
available. Do not treat the current file as a baseline to preserve or a diff to minimise.

What must survive a rewrite is the *argument*, in the next section, and the invariants the
build enforces, further down. If a rewrite cannot satisfy them, the rewrite is wrong, not the
invariants.

## The argument the list makes

Read `content/blog/programming-is-not-a-skill/index.mdx` before a substantial edit. The
curriculum is its practical arm, and the shape follows from it:

- **The machine absorbs what is expensive to do and cheap to check.** Writing code and
  hand-checking code are both gone. What remains is expensive to check: deciding what to
  build, specifying it, delegating it, and measuring the result. The list spends its length
  there.
- **Stage 1 is the only stage about writing code, and it stays short.** It exists because you
  cannot judge a diff in a language you cannot read, not because fluency is the goal. Resist
  growing it back into a language curriculum; that is the framing the post argues against.
- **Every stage ends in a check that can fail.** `doneWhen` is a prove-it, not a reading list.
  A stage whose `doneWhen` cannot be falsified is a stage that has not been thought through.
- **A stage needs something you can practise.** A stage of pure reading is a gap. Stage 3 and
  stage 5 were both reading-only and both gained a course to close it.

## Source preference

**Prefer these two catalogs over other sources:**

- <https://master.dev/courses/> — about 190 courses, mostly web development, with a real AI
  engineering track.
- <https://infinite.academind.com/courses> — 17 courses, weighted toward AI literacy, agentic
  development, and cloud certification.

Fetch the catalog page to enumerate what exists rather than guessing at slugs, then fetch the
individual course page to confirm the title, author, length, and what it actually teaches
before writing a note about it.

When a stage needs a course, a follow-along, or something with exercises, look here first and
prefer it over a paid course elsewhere, a generic blog, or a YouTube series.

**Preference is not a rule, and three things outrank it:**

1. **Primary and measurement sources.** A randomized controlled trial, a specification, a
   free book from its author, or a peer-reviewed paper beats a course on the same subject. The
   evidence stages (7, 8, 9) are built from these and should stay that way.
2. **Free and complete.** A free book that covers the ground beats a paid course that covers
   part of it.
3. **Independence.** A vendor describing its own product is not a source for how to use the
   tool, however good the post is. This is why the Anthropic engineering posts were removed.
   A course *about* a tool by an independent teacher is fine; a vendor's own documentation
   presented as curriculum is not.

**What not to add, from both catalogs:**

- Exam preparation. The AWS certification courses are not curriculum.
- Framework and language fluency (React, CSS, Angular, Go, Rust, Flutter, Figma). That is
  stage 1's job, and stage 1 is deliberately short.
- Tool- or vendor-specific courses (`Claude Code`, `Practical Prompt Engineering`,
  `Cursor & Claude Code`). They contradict the independence rule above.
- Harness-building courses (`Harness Engineering & Agent Orchestration`). They target people
  building agent infrastructure, not people judging delivered work.

## The data file

`content/learn.toml` is a list of `[[stages]]`, each with `number`, `slug`, `title`, `lede`,
`doneWhen`, `pairWith`, and `[[stages.groups]]`. A group has an optional `heading` and `blurb`
and a list of `[[stages.groups.entries]]`. An entry has `marker`, `title`, `note`, optional
`by`, optional `url`, and optional `alsoIn` (stage numbers it is cross-listed under).

The six markers, and the register each one means:

| marker | means |
| --- | --- |
| `video` | Watch and follow along. Short episodes, high production, low friction. |
| `course` | Structured series with exercises, longer commitment. |
| `book` | Read, with a voice rather than a specification. |
| `lab` | Interactive, you break something on purpose. |
| `paper` | Primary source, dense, worth the effort. |
| `corpus` | Worked examples to read rather than a thing to study. |

## Invariants the build enforces

These fail the build or the test suite. A rewrite must satisfy all of them.

- **Every entry cites an external source.** `every_entry_cites_a_source` in
  `src/pages/learn.rs` fails on an entry with no `url`. A note saying "look it up by title" is
  the shape the drift takes; find the page instead.
- **No entry links back to this site.** `no_entry_links_to_this_site` fails on an `ethang.dev`
  URL. Our own posts are the thing the list makes checkable, not the evidence for it.
- **Markers come from the six above.** An unknown marker has no glyph and fails validation.
- **Slugs and stage numbers are unique.** `alsoIn` must reference a stage that exists.
- **TOML quoting.** Literal strings (`'...'`) cannot contain an apostrophe. Use a
  double-quoted string when the text has one: `note = "... the tool's own ..."`. This is the
  most common way an edit breaks the build.
- **No smart quotes.** Use ASCII `'` and `"`. A curly quote is a new codepoint the subset fonts
  do not carry, and `tests/font_coverage.rs` will fail.

## Procedure

1. Read `content/blog/programming-is-not-a-skill/index.mdx` if the change is more than a
   swapped URL.
2. Read `content/learn.toml` and `src/pages/learn.rs` (at least the constants at the top:
   `INTRO`, `START_HERE`, `MARKERS`).
3. Enumerate the two preferred catalogs. Decide what changes, and say why each added source
   earns its place: what judgment it teaches, or what check it makes possible.
4. Check every URL you are about to add, and every URL already in the file:

   ```text
   curl -s -o NUL -L --max-time 25 -A "Mozilla/5.0 (Windows NT 10.0; Win64; x64) \
     AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0.0.0 Safari/537.36" \
     -w "%{http_code} %{url_effective}" <url>
   ```

   A `403` is usually bot filtering, not a dead link: confirm with `web_fetch` before
   replacing it. A `000` or a `404` is dead. A redirect that lands somewhere unrelated means the
   page moved and the URL should be updated to the destination.

   `python quality/check_learn_links.py` runs the status check over every entry in the file and
   adds a title check: a page whose title shares no words with the entry's title is how a link
   that points at the wrong page shows up, which a status check cannot see. Treat its title
   findings as review cues rather than failures.
5. Edit `content/learn.toml`. Prefer `edit` with hunks over rewriting the file, unless the
   change really is a rewrite, in which case write the whole file deliberately and read it back.
6. If the stage count, the intro, or the start-here pointer changed, update the renderer:
   `INTRO` and `START_HERE` in `src/pages/learn.rs`. Grep for stale counts elsewhere:
   `src/pages/mod.rs` (the home-page note), `static/styles/site.css` (a comment), and the tests.
7. If you introduced a character the site did not previously render, rerun the font subsetter:
   `python quality/subset_fonts.py`.
8. Verify, in this order:

   ```text
   cargo run --release -- build
   cargo test
   python quality/audit.py --skip-build --routes /learn/
   ```

   The build must succeed, all tests must pass, and the route must score 100 across
   Lighthouse with no axe violations. Do not run `cargo run --release -- build` concurrently
   with `cargo test`: the tests read `dist/` and the build rewrites it, which produces
   spurious failures.
9. Read the rendered result, not just the source: `dist/learn/index.md` is the whole page as
   markdown and is the fastest way to see what a reader actually gets.
10. Commit with a conventional commit. The subject says what changed about the curriculum, and
    the body says why each added source earns its place and what was rejected.

## Tests are not the specification

`tests/` may be edited, and a rewrite that changes the stage count will require it. But the
invariants above are the reason the tests exist. If a test fails, decide whether the data or the
test is wrong, and if you change a test, say in the commit why the invariant no longer holds.
Never delete an invariant to make a build go green.

