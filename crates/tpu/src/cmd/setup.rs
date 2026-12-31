// Copyright (c) 2026, Michael Grier

//! `tpu setup` — emit (or inject) canonical Copilot-instructions guidance
//! for the `tpu-mcp` server's tools.
//!
//! The output is a self-contained Markdown block, delimited by stable
//! HTML-comment markers, that lists every `tpu_*` MCP tool and explains
//! when Copilot should reach for it instead of PowerShell / shell I/O.
//!
//! Two modes:
//!
//! - **emit** (default) — print the block to stdout. Useful for piping into
//!   a fresh `.github/copilot-instructions.md` or for inspecting what would
//!   be written.
//! - **inject** (`--inject <PATH>`) — idempotently merge the block into an
//!   existing file. If the markers already exist their contents are
//!   replaced; otherwise the block is appended (with a leading blank line
//!   if the file does not already end in one). Either way the file's
//!   encoding and dominant line-ending convention are preserved by routing
//!   the write through [`crate::cmd::write::run`].
//!
//! The injected block is bounded by:
//!
//! ```text
//! <!-- tpu-mcp:setup:begin -->
//! ... generated content ...
//! <!-- tpu-mcp:setup:end -->
//! ```
//!
//! This lets `tpu setup --inject` be re-run safely after upgrading the
//! tool: the block is always rewritten to the current canonical form
//! without disturbing surrounding content.

use std::{fs, path::Path};

use crate::{
    IoMode,
    encoding::{BomPolicy, OutputEncoding},
    mojibake::WritePolicy,
};

/// Begin marker for the managed block.
pub const BEGIN_MARKER: &str = "<!-- tpu-mcp:setup:begin -->";
/// End marker for the managed block.
pub const END_MARKER: &str = "<!-- tpu-mcp:setup:end -->";

/// The canonical guidance block, *not* including the begin/end markers.
///
/// Updating this string is the contract of every `tpu` release: existing
/// `--inject`ed files are upgraded automatically by re-running
/// `tpu setup --inject`.
pub fn guidance_body() -> &'static str {
    concat!(
        "<!-- tpu-mcp:setup:version=",
        env!("CARGO_PKG_VERSION"),
        " -->\n\n",
        r#"## File I/O — use `tpu_*` MCP tools, never PowerShell or shell

This workspace runs the **tpu-mcp** MCP server which exposes encoding-aware
file primitives as first-class tools. Plain `Get-Content` / `Set-Content` /
`Out-File` / `>` / `cat` / `sed` round-trip files through the active code
page and silently corrupt UTF-8, UTF-16, smart quotes, em-dashes, and
box-drawing characters. Use the MCP tools instead — they detect, preserve,
and round-trip the file's native encoding and line endings safely.

**Rule:** when working in any project that has the tpu-mcp server registered,
ALWAYS prefer the `tpu_*` tools over PowerShell or shell file commands.

### Version check (do this first)

Every `tpu_*` response begins with an `x-tpu-mcp-invocation` header line
that includes a `tpu_version` field — the version of the running `tpu-mcp`
binary answering the call. The `<!-- tpu-mcp:setup:version=X.Y.Z -->` HTML
comment on the very first line of this block records the version of `tpu`
that wrote this guidance.

**If the two versions differ, stop and report the mismatch to the user
before performing any file mutation.** Include both versions in the
message and suggest the remedy:

- **Binary older than guidance** — rebuild / reinstall the `tpu-mcp`
  extension so its bundled binary matches this guidance, then retry. This
  is the case that has historically wasted whole sessions: a defect the
  user reads about as "fixed" is still present in the running binary
  because the extension's bundled `tpu-mcp.exe` was not updated.
- **Binary newer than guidance** — re-run `tpu setup --inject
  <path-to-copilot-instructions.md>` to refresh this block against the
  newer binary, then retry. Tool descriptions, response shapes, or
  recommended workflows may have changed.

This check is cheap (one field on one line, checked once per session) and
catches version-drift bugs before they manifest as silent behavioural
differences.

| MCP tool | Use it for |
|---|---|
| `tpu_read_file` | reading text files (UTF-8, UTF-16, Windows-1252, Shift-JIS, …) |
| `tpu_read_head` / `tpu_read_tail` | first/last N lines or bytes |
| `tpu_read_file_binary` | inspecting raw bytes of binary files |
| `tpu_read_file_escaped` | reading text as a single 7-bit-clean escaped line |
| `tpu_create_file` | creating a NEW file — fails if the path already exists |
| `tpu_write_file` | replacing an existing text file's full contents |
| `tpu_append_file` | appending text to an existing file |
| `tpu_replace_in_file` | literal (default) or regex substitution — pass `regex: true` to opt into regex matching; a run that matches nothing is an error; pass `ops: […]` for several substitutions in one atomic write |
| `tpu_edit_file` | targeted insert/delete/splice at known line numbers |
| `tpu_validate_file` | pre-flight assertion that a file is in the expected state |
| `tpu_count_file` | line / word / char / byte / pattern counts, plus `line_ending` and exact `lf_count` / `crlf_count` / `cr_count` |
| `tpu_find` | encoding-aware grep across files and globs (pass `glob` to filter a directory walk, e.g. `path: "DIR", glob: "**/*.ndjson"`) |
| `tpu_copy_file` | copy a file or recursively copy a tree (resilient: per-entry warnings, never aborts mid-walk by default) |
| `tpu_render_file` | populate a file from a `{{TOKEN}}` template |
| `tpu_stat_file` | verify a write actually persisted (mtime / size) |
| `tpu_doctor` | conformance check: scan files/dirs/globs for mojibake, encoding damage, **and line-ending mismatches**; repair with `fix: "peel" \| "eol" \| "all"` |
| `tpu_setup` | (re)write this guidance block into the active `copilot-instructions.md` |

### When to use each

- **Reads** — always use `tpu_read_file`. Never use PowerShell `Get-Content`
  for code review or content inspection.
- **Line ranges must start inside the file** — a `lines` argument (on
  `tpu_read_file` or `tpu_read_file_escaped`) whose *start* is past the last
  line is an **error** that reports the file's real line count; it is not
  empty output. End bounds are still clamped, so `lines: "1-9999"` remains
  the safe way to say "from here to EOF". Re-anchor using the line count in
  the error rather than probing with another guess.
- **New files** — use `tpu_create_file`, not `tpu_write_file`. It fails when
  the path already exists, so a mistaken path is reported instead of
  silently destroying whatever was there. Reach for `tpu_write_file` only
  when you intend to replace the contents of a file you know exists.
- **Edits** — prefer `tpu_replace_in_file` (literal matching by default,
  no escaping needed) over `tpu_edit_file` when the target text is unique,
  because line numbers can shift between reads. Use `tpu_edit_file` when
  you have just read the file and know exact line offsets. Every text
  payload — `content`, `replacement`, an op's `data` — is written
  **verbatim**: backslashes are never collapsed, so no tpu tool needs
  pre-doubled escapes. (`tpu_replace_in_file` accepts an opt-in
  `expand_escapes: true` for callers that deliberately double-escape.)
- **Line-mode `tpu_edit_file` edits are targeted** — an insert / delete /
  splice at line numbers rewrites only the lines it touches. Every other
  line is preserved byte-for-byte, including its original terminator and
  encoding. Only the edited or inserted lines get a freshly synthesised
  terminator, matching the file's detected convention (or an explicit
  `line_ending`). (One exception: appending past an unterminated final line
  first terminates that line, so the appended text cannot weld onto it.)
  Consequently a `line_ending` on `tpu_edit_file` re-ends only the touched
  lines — it does **not** convert the whole file. To normalise every line
  ending, rewrite the file with `tpu_write_file` or run `tpu_replace_in_file`
  with a `line_ending` (both operate on the whole file).
- **Verifying line endings — use `tpu_count_file` or `tpu_doctor`, never a
  shell.** Two different questions, two different tools:
  - *"What is actually in the file?"* → `tpu_count_file`. Its stats always
    include `lf_count`, `crlf_count`, and `cr_count` — positive byte
    evidence that a write landed as intended. `line_ending` is `LF`, `CRLF`,
    `CR`, or **`MIXED`** when more than one convention is present; a mixed
    file is never reported as its dominant convention, because a single
    stray CRLF in an LF-only repo is a file git rejects at commit.
  - *"Is this file committable?"* → `tpu_doctor`. It judges the file against
    the repository's own policy (`.gitattributes` / `core.autocrlf` /
    `core.eol`) and answers with a top-level `verdict` of `"clean"` or
    `"issues"`. `verdict` and `total_issues` describe what the scan *found*,
    so a `fix` run that repaired everything still reports `"issues"`; what is
    left afterwards is `total_unresolved`, plus a per-file `unresolved`. Add
    `quiet: true` for just the verdict and the offending
    paths. This is the conformance check — reach for it before falling back
    to PowerShell `ReadAllBytes` and counting `0x0D`. (From a shell, the
    same report comes from `tpu doctor <path> --message-format=json` as one
    structured NDJSON record; the older `--format=json` still prints a
    standalone pretty document. `tpu doctor` exits 1 when anything is
    unresolved and 0 when nothing is, so a `--fix` run that repairs
    everything it finds succeeds and the command works as a commit gate.)
- **`eol_warning` on a mutating tool means the write left a non-conforming
  file** — `tpu_create_file` / `tpu_write_file` / `tpu_replace_in_file` /
  `tpu_edit_file` / `tpu_append_file` / `tpu_render_file` add an
  `eol_warning` field to the status trailer when the resulting file's line
  endings disagree with git's expectation for that path, or are mixed with no
  policy to judge them by.
  The write still succeeded; on a real write, a plain `"status":"success"`
  without this field is what means "committable". Preview modes
  (`count: true`, `dry_run: true`, `tpu_append_file` with `diff: true`)
  write nothing, so they never carry it. For a replace preview, read
  `line_endings.after` instead; `tpu_append_file`'s preview answers only
  `would_write`, so ask `tpu_count_file` or `tpu_doctor` about its line
  endings.
  Repair with `tpu_doctor` and `fix: "eol"`.
- **Several substitutions to one file — use `ops`, never a shell loop.**
  `tpu_replace_in_file` takes an `ops` array instead of a top-level
  `pattern`/`replacement`; each entry accepts the same fields plus an
  optional `label`. This is the tool for a bulk rename or a mechanical
  refactor, and it is the case that most often tempts an agent into
  PowerShell — don't go there. The ops run **in order against the evolving
  buffer** (a later op sees earlier ops' output) and land as **one** atomic
  write: one `.bak`, one mtime bump, one `content_version` — when the
  resulting bytes differ, which an identity substitution's do not. If any op
  matches
  zero times without its own `allow_no_match: true`, the **whole batch** is
  refused and the file is left untouched, so a batch can never leave a
  half-transformed file. `count: true` and `dry_run: true` are exempt — they
  write nothing, so zero is a legitimate answer and the preview succeeds with
  the tally. That refusal is *unconditional* for a real write:
  unlike the single-op form, a `line_ending` override does **not** exempt it,
  because converting terminators says nothing about whether your patterns
  were right. The response carries the per-op tally as
  `"ops":[{"label":"…","count":N},…]` next to the total `count` — that tally
  *is* the verification, so no follow-up probe is needed. There is no
  changed-region echo in batch mode (a region's line numbers would refer to
  an intermediate buffer); pass `diff: true` for a whole-file old/new diff.
  The CLI takes the identical array: `tpu replace FILE --ops ops.json`
  (or `--ops -` for stdin) parses the same objects with the same code, so a
  batch moves between the two unchanged. Every per-op field (`label`,
  `pattern`, `replacement`, `regex`, `multiline`, `allow_no_match`, the
  `*_format` channels) is **rejected** at the top level alongside `ops`,
  because applying none of them silently is how a batch quietly does the
  wrong thing.
- **Verifying a replace — read the response, don't re-read the file.**
  Every `tpu_replace_in_file` reply (including `count: true` and
  `dry_run: true`) carries `"line_endings"` with a **before and after**
  terminator census: `{"uniformity":"uniform"|"mixed"|"none","dominant":…,
  "line_count":N,"lf":N,"crlf":N,"cr":N}` for each. It costs nothing — the
  census is taken during the decode the substitution already performs.
  - `"normalized": true` means the write collapsed a **mixed** file onto one
    convention. A replace rewrites the *whole* file, so every terminator is
    re-emitted in the target convention even when your substitution had
    nothing to do with line endings. This is the single most common source
    of "why did my diff touch every line" — now it says so.
  - `count: true` also reports `"would_write"` — whether the bytes on disk
    would actually change. Ask it rather than inferring from `count`: a
    `line_ending` override rewrites a file with zero substitutions, and an
    identity substitution changes nothing with a non-zero one.
  - Pass `changed_line_details: true` for `changed_line_details`: one entry
    per differing line with `old_line`/`new_line` (null for a pure
    insertion/deletion) and `old_text`/`new_text`. Positions name real lines
    of the real before/after files, so this works for a batch too. Capped by
    `changed_line_details_max` (default 50), with
    `changed_line_details_truncated: true` when the cap is hit. Asking for it
    and finding nothing gives an empty array, not a missing key. Batch mode
    turns this on by default because it has no changed-region echo — unless
    `diff: true` asked for a whole-file diff instead, and never under
    `count: true`, which performs no substitution and so has nothing to
    image; asking for details there explicitly is an error, not an empty
    answer. (Not to be confused with the integer `changed_lines` already in
    the trailer, which is only the size estimate that gates the echo.)
- **A match is not a write** — the status trailer carries `"wrote"`. An
  identity substitution matches and reports a non-zero `count`, but produces
  byte-identical output, which the write path skips: no `.bak`, no mtime
  bump. The changed-region echo still shows the match (it describes what
  matched, not what changed), so `wrote: false` is what tells you the file is
  untouched.
- **An empty literal pattern is refused** — it would match at every byte
  position and splice the replacement between every character of the file,
  reporting a large and entirely plausible count. Pass `regex: true` if an
  empty pattern is genuinely what you want. Patterns are matched against an
  LF-normalised view and are themselves normalised, so a pattern containing a
  literal CRLF matches a CRLF file — you never need to account for line
  endings in a pattern.
- **A replace that matches nothing is an error** — `tpu_replace_in_file`
  returns `{"status":"error"}` when `pattern` matches zero times, and leaves
  the file completely untouched (mtime preserved, no `.bak`). This is
  deliberate: a silent success on a mis-anchored pattern is
  indistinguishable from a real edit. Re-read the file and re-anchor the
  pattern instead of retrying blind. Pass `allow_no_match: true` only for a
  genuinely idempotent re-run — the response then carries `count: 0` and a
  `warning`. `count: true` and `dry_run: true` are exempt (zero is a
  legitimate answer for an introspection mode), as is a `line_ending`
  override, which rewrites the file even with zero substitutions. (That
  override exemption is single-op only — see the `ops` bullet above.) A real
  write always reports `count`, so no follow-up `count: true` call is needed
  to confirm how many substitutions landed.
- **Writes that should be guarded** — pass `validate: [{ "selector":
  "line-contains:N", "value": "..." }]` to refuse the write if the file is
  not in the expected state.
- **Globs / recursion** — `tpu_find` and `tpu_copy_file` accept glob
  patterns and tolerate inaccessible directories by emitting warning
  records (configurable via the `on_error` argument). To search a directory
  tree with `tpu_find`, pass the directory as `path` and the filename
  pattern as `glob` (e.g. `path: "q:/src/foo/.scratch", glob: "**/*.ndjson"`)
  — this is the `find DIR -name PAT` shape and is the only way to recurse
  into an absolute directory.
- **Dependency-free templating** — `tpu_render_file` substitutes
  `{{NAME}}`-style tokens. Use `\{{` to emit literal braces.

### Escape-sequence hazard (JSON transport)

MCP arguments travel as JSON strings. In JSON, `\n` **is** a real newline —
a literal backslash-n in the file requires `\\n` on the wire. Under-escaping
is easy for an agent to do because it "sees" the target source text, not
the JSON transport, and the damage is invisible: the string is already
decoded to a real newline *before* `tpu_write_file` / `tpu_append_file` /
`tpu_replace_in_file` / `tpu_edit_file` ever runs, so no flag on the tool
call can distinguish "intended literal `\n`" from "intended real newline" —
no server-side option can undo a JSON decode that already happened.

tpu does not add a second layer of its own: every text payload is written
verbatim, so a correctly JSON-escaped string always lands byte-for-byte.
(`tpu_replace_in_file`'s `expand_escapes: true` is the sole exception, and
it is opt-in — leave it off unless you deliberately double-escaped.) The
residual hazard is purely in getting the JSON escaping right.

**The fix**: when a payload (`content`, `pattern`, `replacement`, or an
edit op's `data`) contains backslash escapes, embedded quotes, or anything
not certain to be JSON-escaped correctly, set the matching `*_format`
argument (`content_format`, `pattern_format`, `replacement_format`, or an
op's `data_format`) to `"base64"` and send the exact bytes base64-encoded.
Base64's alphabet has no backslashes, so there is no escaping decision to
get wrong — this makes the whole class of bug impossible rather than just
less likely. `"hex"` works the same way; avoid `"encoded"` for this purpose
since it is itself a backslash-escape codec and re-introduces the hazard.

**Safety net**: `tpu_replace_in_file` also echoes a compact changed-region
preview of every small real write by default (no `diff:true` needed — see
`echo_max_lines`), so a corruption like this is visible immediately in the
same turn instead of requiring a follow-up read. This echo is cheap
regardless of file size (it never clones the whole file); pass `diff:true`
for a full old/new unified diff instead.

### Concurrent edits — don't silently clobber (`content_version` / `if_match`)

Copilot may issue several tool calls against the same file in quick
succession. A blind `tpu_write_file` (or a `tpu_edit_file` at line numbers)
whose payload was computed from an earlier read can silently overwrite an
edit that landed in between — a lost update.

Every read (`tpu_read_file`, `tpu_read_head`, `tpu_read_tail`, `tpu_read_file_escaped`)
reports a `"content_version"` on its invocation-header line (a content digest
that changes whenever the file's bytes change), and every successful write
stamp reports the new `"content_version"`. A read MAY omit the token when the
file changed while it was being read (so it can't be guaranteed to describe
the bytes returned) — treat a missing token as "re-read before relying on a
version".

When you mutate a file based on content you previously read, pass that token
as `if_match` on `tpu_write_file` / `tpu_edit_file` / `tpu_replace_in_file` /
`tpu_append_file`. If the file changed since you read it, the call is
REFUSED with `{"status":"conflict",...}` (surfaced as an MCP error,
`isError: true`) and the file is left unchanged, instead of clobbering the
other edit; then re-read, rebuild your change against the current content,
and retry with the new `content_version`.

Prefer a narrow `tpu_replace_in_file` over a full-file `tpu_write_file` when
you can: a replace operates on the file's current bytes, so it is far less
prone to lost updates in the first place.

### Tool output format

Every tool response uses a **mixed format**: a JSON invocation header,
a content-type-dependent body, and (for most tools) a JSON status trailer.
Not every line is JSON — read tools and `find` return raw content
between the header and trailer.

- **Line 1** — invocation header:
  `{"reason":"x-tpu-mcp-invocation","tool":"tpu_NAME","args":{...}}`
  Large `content`/`replacement`/`template` fields appear as `"<N bytes>"` placeholders.
- **Mutating tools** (write, replace, edit, append) — normal write:
  `{"status":"success","file":"...","mtime_epoch_ms":N,"size":N,"content_version":"..."}`
  (`content_version` is the digest of the just-written file — pass it as
  `if_match` on your next edit of this file; see "Concurrent edits" above).
  A `tpu_replace_in_file` whose `pattern` matched zero times is instead an
  error trailer naming the count, with the file left untouched — see
  "A replace that matches nothing is an error" above.
  Any of the six text-writing tools (`tpu_create_file` / `tpu_write_file` /
  `tpu_replace_in_file` / `tpu_edit_file` / `tpu_append_file` /
  `tpu_render_file`) may also carry `"eol_warning":"..."` — the write landed,
  but the resulting file's line endings do not conform (see the `eol_warning`
  bullet above).
  A `tpu_replace_in_file` batch (`ops`) additionally reports
  `"ops":[{"label":…,"count":N},…]` in every mode — real write, `count:true`,
  and `dry_run:true` alike — and omits the changed-region echo.
  Every `tpu_replace_in_file` reply also carries `"line_endings"`
  (before/after census plus `normalized`), and `"changed_line_details"` when
  asked for — see "Verifying a replace" above.
  Preview modes do not stamp the file and return a reduced trailer:
  `diff:true` adds unified diff lines before the status (full stamp still present for write/replace/edit).
  `dry_run:true` (replace only): optional diff lines, then `{"status":"success","changed":true|false,"would_write":true|false}`
  — the two are the same value; prefer `would_write`, which is the name every
  preview mode uses.
  `count:true` (replace only): `{"status":"success","count":N,"would_write":true|false}`.
  `append diff:true`: diff lines when the text differs, then `{"status":"success","file":"...","changed":true|false,"would_write":true|false}`
  — both are the byte-level answer, so a `line_ending` override that rewrites
  every terminator reports true even though the diff (taken in LF space) is
  empty.
  `tpu_replace_in_file` on a real write additionally reports `"changed_lines":N` in the status —
  the sum, over every match, of `(old span line count) + (new text line count)`; this is a
  cheap per-match total, NOT a deduplicated count of unique file lines, so two matches on the
  same line each contribute their own share and can push N above the file's actual line count —
  and, as long as N is at most `echo_max_lines` (default 5), automatically prepends a
  compact changed-region preview (unified-diff-style hunk headers, new lines only — no
  full-file diff) even without `diff:true`; a larger change instead adds
  `"diff_omitted":true` (pass `diff:true` for a full old/new unified diff regardless of size).
- **Structured tools** (count_file, stat_file, copy_file, render_file,
  setup+target, doctor) — result line
  `{"reason":"x-tpu-mcp-result",...}` followed by `{"status":"success"}`.
- **Read tools** (tpu_read_file, tpu_read_head, tpu_read_tail, tpu_read_file_escaped) — header then raw content; no JSON trailer on success.
  The header line usually carries a `"content_version"` token for this file (see "Concurrent edits" above); pass it as `if_match` when you later edit the file. It may be absent if the file changed mid-read — re-read to get a usable token.
  **Exception** — `tpu_read_file_binary` with a non-empty `hash` arg acts like a structured tool:
  `{"reason":"x-tpu-mcp-result","encoding":"bytes-base64","content":"<base64>","hashes":[...]}` followed by `{"status":"success"}`.
  Without `hash`, `tpu_read_file_binary` returns header + 7-bit-clean escaped bytes (no trailer).
- **Find tool** (find) — header, then matching lines as plain text, then `{"status":"success","warnings":[...]}` trailer.
- **Errors** — `{"status":"error","message":"..."}` as the final line;
  `isError: true` in the MCP wrapper.

### When a file looks corrupted (mojibake)

Symptoms: `Ã©` where `é` should be, `â€"` where `—` should be, `â"€` instead
of `─`, stray `Â ` before numbers, `ð\u009f...` blobs instead of emoji.
This is *mojibake* — text that was decoded in the wrong encoding and then
re-encoded as UTF-8. It is almost always caused by a non-tpu writer round-
tripping the file through the OS code page (PowerShell `Get-Content` /
`Set-Content` / `Out-File` / `>` / `Add-Content`, a misconfigured editor,
a generator that assumed ASCII).

Workflow:

1. **Diagnose**: call `tpu_doctor` with the suspect file (or the
   surrounding directory / glob). It returns a JSON report listing every
   flagged file, its detected encoding, per-pattern match counts, exact
   line/column locations, and whether a one-layer "peel" repair would
   strictly improve the file (`peel_suggested: true`).
2. **Identify the offender**: when a file is corrupted in a git repo, run
   `git log -p -- <file>` (or `git blame -- <file>`) to find the
   introducing commit. The commit reveals which tool wrote the damage so
   you can stop the leak at the source rather than only repairing
   downstream.
3. **Repair (conservative)**: call `tpu_doctor` again with
   `fix: "peel"`. Only files whose peel produces *strictly fewer* mojibake
   matches are rewritten; the prior content is preserved at `<file>.bak`.
   Re-run `tpu_doctor` after the repair to confirm the report is clean.
   When a flagged file's peel is declined (`peel_suggested: false` despite
   having `mojibake_matches`), `peel_declined_reason` explains why — e.g.
   the peel would itself produce invalid UTF-8, or would not reduce (or
   would increase) the match count, typically because other legitimate
   multi-byte UTF-8 text elsewhere in the file would be corrupted by a
   whole-file reverse-decode. That file needs manual repair; don't treat
   the unset `repaired` flag as a tool failure.
4. **Don't paper over it**: if a file legitimately contains mojibake
   digraphs (test fixtures, regex sources, documentation about mojibake),
   add the line `encoding-check: allow-mojibake` (typically inside a
   comment) — `tpu_doctor` and the write-time guard will honour the
   opt-out (it is never counted toward `total_issues` or exit-code
   failures). This is **not** silent, though: if the file would otherwise
   have been flagged, it still appears in `tpu_doctor`'s `files` array with
   `mojibake_marker_suppressed` (and/or `replacement_char_marker_suppressed`)
   set to the count that was hidden, and the top-level
   `total_marker_suppressed` reports how many files that applied to across
   the whole scan. The marker covers mojibake and replacement-character
   diagnostics only — a git line-ending mismatch is a separate concern and
   is still reported for a marked file. A file with the marker but genuinely
   nothing to suppress
   is omitted entirely, same as any other clean file. If you see a nonzero
   `total_marker_suppressed`, don't assume the marker was placed
   correctly — a file that merely *discusses* the marker string in prose
   (rather than opting out real, adjacent corruption) will also suppress
   whatever mojibake happens to be nearby, since the marker is a
   whole-file substring match, not scoped to a region.

The write-time guard in `tpu_write_file` / `tpu_append_file` /
`tpu_replace_in_file` / `tpu_edit_file` already refuses to *introduce* new
mojibake (pre-existing damage passes through). If you genuinely intend to
write curated mojibake fixtures, pass `allow_mojibake: true`.

### Git worktree encoding and line endings

For files in a Git worktree, TPU automatically discovers the nearest repository
and resolves `.gitattributes` with gitoxide. Both SHA-1 and SHA-256 Git
repositories are supported. `working-tree-encoding` controls decoding, strict
re-encoding, and BOM policy. `text`/`eol` attributes and
`core.autocrlf` / `core.eol` determine a definite working-tree line ending when
Git provides one.

Discovery and open repository handles are cached per tool operation, so a glob
rooted above multiple repositories opens each worktree at most once. Caches are
refreshed between operations so repository and configuration changes are
observed. `git_root` remains a legacy read-advisory hint; encoding and mutation
policy use nearest-repository discovery.

Policy is resolved independently for each path as it is processed. Multi-file
operations do not snapshot or lock `.gitattributes` for their full duration.
Concurrent attribute edits may therefore cause paths resolved before and after
the edit to use different policies; resolution failures remain per-file errors
rather than silent defaults.

1. **Read**: text tools decode using `working-tree-encoding`;
   `tpu_read_file`, `tpu_read_head`, and `tpu_read_tail` also prefix a `note:`
   when on-disk endings disagree with Git's expectation.
2. **Write**: text mutations strictly re-encode in the declared worktree
   encoding, enforce its BOM rules, and normalise all endings when Git supplies
   a definite convention. An explicit `line_ending` takes precedence.
   **Exception:** line-mode `tpu_edit_file` is *targeted* — it rewrites only the
   lines it touches and preserves every other line's original terminator, so it
   re-ends only edited / inserted / appended lines rather than the whole file
   (see the `tpu_edit_file` bullet above). It still enforces the required BOM.
3. **Report / repair with doctor**: `tpu_doctor` lists mismatches with an
   `eol_mismatch` object, whose `actual` names the *offending* ending rather
   than the dominant one — a mostly-LF file with a few CRLFs is still flagged.
   `fix: "eol"` normalises endings only; `fix: "all"` also peels mojibake.
   Repairs are atomic, retain a `<file>.bak`, and support UTF-16. Each file
   reports `mojibake_repaired`, `eol_repaired`, and their union `any_repaired`,
   so a successful EOL fix is never misread as a no-op from the legacy
   mojibake-only `repaired` field.

### File encoding

When you must fall back to PowerShell, never round-trip non-ASCII files
through `Get-Content` / `Set-Content` — read and write via
`[System.IO.File]::ReadAllBytes` / `WriteAllBytes` and validate with
`tools/check-encoding.ps1` afterwards.
"#,
    )
}

/// Return the full managed block (markers + body), terminated by a single LF.
pub fn full_block() -> String {
    format!(
        "{BEGIN_MARKER}\n{}\n{END_MARKER}\n",
        guidance_body().trim_end()
    )
}

/// Inject (or re-inject) the managed block into `target_file`.
///
/// On success returns `(updated, replaced)` where `updated` is whether the
/// file's content changed and `replaced` is whether an existing block was
/// replaced (vs. a fresh append).
pub fn inject(
    target_file: &Path,
    io_mode: IoMode,
) -> Result<(bool, bool), Box<dyn std::error::Error>> {
    let block = full_block();

    if !target_file.exists() {
        // Fresh file: write the block as-is via tpu's normal write path so
        // it picks up UTF-8 / LF defaults. Create the parent directory if
        // needed (e.g. ".github/").
        if let Some(parent) = target_file.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| {
                    format!("setup: cannot create parent {}: {e}", parent.display())
                })?;
            }
        }
        crate::cmd::write::run(
            target_file,
            &block,
            OutputEncoding::Preserve,
            BomPolicy::default(),
            None,
            None,
            io_mode,
            WritePolicy::default(),
        )?;
        return Ok((true, false));
    }

    // Existing file: load LF-normalised text, splice or append the block.
    let existing = crate::read_text_file(target_file, io_mode)?.text;

    // Search for END_MARKER only within the span starting at BEGIN, so an
    // occurrence of END_MARKER inside the block's prose (e.g. inside a table
    // row describing the `tpu setup` command) doesn't trick the injector into
    // treating it as the closing boundary.
    let begin_opt = existing.find(BEGIN_MARKER);
    let end_opt = begin_opt
        .and_then(|b| existing[b..].find(END_MARKER).map(|rel| b + rel))
        .or_else(|| existing.find(END_MARKER));
    let (new_text, replaced) = match (begin_opt, end_opt) {
        (Some(b), Some(e)) if e > b => {
            // Replace from begin..(end + END_MARKER.len()).
            let end = e + END_MARKER.len();
            let mut out = String::with_capacity(existing.len() + block.len());
            out.push_str(&existing[..b]);
            out.push_str(block.trim_end());
            out.push_str(&existing[end..]);
            (out, true)
        }
        (Some(b), Some(e)) => {
            // End marker appears before begin marker — unbalanced.
            return Err(format!(
                "setup: {END_MARKER} (offset {e}) appears before {BEGIN_MARKER} \
                 (offset {b}) in {}; cannot safely inject",
                target_file.display()
            )
            .into());
        }
        (Some(_), None) => {
            return Err(format!(
                "setup: {BEGIN_MARKER} found without a matching {END_MARKER} in {}; \
                 cannot safely inject",
                target_file.display()
            )
            .into());
        }
        (None, Some(_)) => {
            return Err(format!(
                "setup: {END_MARKER} found without a matching {BEGIN_MARKER} in {}; \
                 cannot safely inject",
                target_file.display()
            )
            .into());
        }
        (None, None) => {
            // Append, ensuring exactly one blank line of separation.
            let mut out = existing.clone();
            if !out.is_empty() && !out.ends_with("\n\n") {
                if !out.ends_with('\n') {
                    out.push('\n');
                }
                out.push('\n');
            }
            out.push_str(&block);
            (out, false)
        }
    };

    if new_text == existing {
        return Ok((false, replaced));
    }

    crate::cmd::write::run(
        target_file,
        &new_text,
        OutputEncoding::Preserve,
        BomPolicy::default(),
        None,
        None,
        io_mode,
        WritePolicy::default(),
    )?;
    Ok((true, replaced))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_contains_markers_and_known_tools() {
        let b = full_block();
        assert!(b.contains(BEGIN_MARKER));
        assert!(b.contains(END_MARKER));
        for tool in &[
            "tpu_read_file",
            "tpu_write_file",
            "tpu_replace_in_file",
            "tpu_copy_file",
            "tpu_render_file",
            "tpu_setup",
            "tpu_doctor",
        ] {
            assert!(b.contains(tool), "guidance must mention {tool}");
        }
    }

    #[test]
    fn block_includes_mojibake_recovery_guidance() {
        let b = full_block();
        // The mojibake-recovery section should reach the user's
        // copilot-instructions.md: section header, the doctor verb, the
        // peel-fix knob, and the opt-out marker must all be present.
        for token in &[
            "When a file looks corrupted",
            "tpu_doctor",
            "fix: \"peel\"",
            "encoding-check: allow-mojibake",
        ] {
            assert!(
                b.contains(token),
                "guidance must mention mojibake-recovery token {token:?}"
            );
        }
    }
}
