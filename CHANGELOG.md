# Changelog

## [6.0.1](https://github.com/MikeGrier/tpu-rs/compare/v6.0.0...v6.0.1) (2026-12-31)


### Bug Fixes

* support SHA-256 Git repositories ([c1d9af3](https://github.com/MikeGrier/tpu-rs/commit/c1d9af3191af5dff98ad12dcfbbe92faf0dae48f))

## [6.0.0](https://github.com/MikeGrier/tpu-rs/compare/v5.0.0...v6.0.0) (2026-09-18)


### ⚠ BREAKING CHANGES

* `tpu::cmd::describe` and `tpu::git::line_ending_counts` are removed. Use `tpu::cmd::count` (or the `tpu_count_file` MCP tool) for file metadata and the terminator census, and `tpu::TextLayout::analyze` for a census over decoded text.
* **replace:** `tpu::cmd::replace::run` and `run_batch` return `ReplaceOutcome` rather than `usize` / `Vec<usize>`, and `ReplaceOptions` gained `changed_lines` and `changed_lines_max`. `TextLayout`'s `has_lf` / `has_crlf` / `has_cr` fields became methods, and the struct now carries `lf` / `crlf` / `cr` counts. `tpu doctor --format` is optional and defers to the global `--message-format`. MCP tool arguments declared as booleans are now rejected when sent as another JSON type instead of silently defaulting to false.

### Features

* **describe:** report the terminator census, not just a label ([3fbb335](https://github.com/MikeGrier/tpu-rs/commit/3fbb335b894e7c6491b77fdc5761ea69a6870b77))
* **replace:** batch ops, line-ending census, and honest previews ([d5e5224](https://github.com/MikeGrier/tpu-rs/commit/d5e5224c6bfc2c00afdbbcf77daee9420010c73b))


### Bug Fixes

* a path below a plain file is absent, not a probe failure ([bbc4b0a](https://github.com/MikeGrier/tpu-rs/commit/bbc4b0a6e9499e21a40e1d3ea4dc8c6bb216c20b))
* **append:** give the diff preview an honest write decision ([d50a695](https://github.com/MikeGrier/tpu-rs/commit/d50a695ba0bcbfb14da634a3f3e12b9f41b114d5))
* **append:** honour the no-op outcome in both callers ([494640c](https://github.com/MikeGrier/tpu-rs/commit/494640cd13767c557f556bf9a40bdee5071d7989))
* **cli:** run the post-write conformance check on every mutating text command ([584e533](https://github.com/MikeGrier/tpu-rs/commit/584e53310888cd9444fe952c5b9477e3b5a118ad))
* **copy:** do not let an unresolved existence probe skip the copy ([87328e9](https://github.com/MikeGrier/tpu-rs/commit/87328e914a5ddc6346ea87ec30f6fbe5c8af9fd3))
* **doctor:** base the exit status on what remains, not on what was found ([b7f7779](https://github.com/MikeGrier/tpu-rs/commit/b7f7779902cfe59663e7addd909c86ed6c30e89c))
* **doctor:** report line endings for encoding-invalid files in human output ([07215db](https://github.com/MikeGrier/tpu-rs/commit/07215db8b096e485e7fa129512d3a3546b895ade))
* **git:** distinguish an explicit -text path from having no EOL policy ([e94fea7](https://github.com/MikeGrier/tpu-rs/commit/e94fea772eda9df44944d2cf651994c12300c4ce))
* **git:** stop pointing the no-policy warning at a repair that cannot run ([05487a2](https://github.com/MikeGrier/tpu-rs/commit/05487a2be892b2f62340489b5162b1af4c1c3b58))
* **mcp:** lock the remaining single-file mutators, correct the locking note ([798fe6d](https://github.com/MikeGrier/tpu-rs/commit/798fe6de3e64300cdfdc8654b506b2bfc19e4bc8))
* **replace:** escape non-ASCII in the CLI changed-line rendering ([ace617b](https://github.com/MikeGrier/tpu-rs/commit/ace617b5ac4ee88f0b39234c75cddc8594e7065f))
* **replace:** make count previews answer the write question ([6dc7aa7](https://github.com/MikeGrier/tpu-rs/commit/6dc7aa7a41d8ab541c265627cdd0b391e3fbbe21))
* **replace:** normalize replacements in apply and reject per-op batch options ([a8debdd](https://github.com/MikeGrier/tpu-rs/commit/a8debdd5d271411d4a677b9f483facf0e65d0a78))
* **replace:** refuse an empty literal pattern in every front end ([e6ace52](https://github.com/MikeGrier/tpu-rs/commit/e6ace52ceec44c8a7546e5cdd798f063dde25fd0))
* **replace:** surface would_write to CLI clients and stop defaulting details in count mode ([1914b00](https://github.com/MikeGrier/tpu-rs/commit/1914b00c91ece88099cb8362c3e0ecb8dd4eb53d))
* restore the eol remedy, warn on CLI replace, and report unresolved over MCP ([e662c95](https://github.com/MikeGrier/tpu-rs/commit/e662c953d0fc69f6d914fbbe9ee5df3ba5634bea))
* stop treating a transient AV error as file absence ([5c468aa](https://github.com/MikeGrier/tpu-rs/commit/5c468aa40b355ad319e8174d6e447809f27b9cf7))


### Code Refactoring

* remove cmd::describe and git::line_ending_counts ([f879583](https://github.com/MikeGrier/tpu-rs/commit/f8795832b584960ebddae80771cf5cb87c255841))

## [5.0.0](https://github.com/MikeGrier/tpu-rs/compare/v4.1.0...v5.0.0) (2026-09-14)


### ⚠ BREAKING CHANGES

* **edit:** the public `tpu::cmd::edit::line_range_to_source_bytes` and `line_range_to_source_bytes_with_encoding` functions have been removed. Line-mode `edit` now resolves line ranges internally via harrier's LineEditor; downstream callers should use `Source::as_line_editor().line_span(..)` instead.

### Features

* **tpu:** rewrite line-mode edit on harrier LineEditor ([5df1b46](https://github.com/MikeGrier/tpu-rs/commit/5df1b46da4a5bc419336707b954d20cbe5ab2470))


### Bug Fixes

* **edit:** BOM prepend keys off source state; coalesce same-anchor inserts ([7bbd265](https://github.com/MikeGrier/tpu-rs/commit/7bbd2653bc3f5141c100d685adb241b636ed4fd4))
* **edit:** correct EOF-append separator on empty files and EditOp coord docs ([864bcd8](https://github.com/MikeGrier/tpu-rs/commit/864bcd89b6aed6712e7991905b27fe63094a7672))
* **edit:** preserve required BOM and re-evaluate text=auto ending in line mode ([085db5c](https://github.com/MikeGrier/tpu-rs/commit/085db5c5945738db43d1a96de9b889d5e5717381))
* **tpu:** normalize edit data endings and fix EOF-append separator edges ([69816a5](https://github.com/MikeGrier/tpu-rs/commit/69816a5fcb9df825454f94680fe54040fc340bcd))
* **tpu:** preserve line terminators in line-mode splice/insert ([fc1f776](https://github.com/MikeGrier/tpu-rs/commit/fc1f7767793c96ae561f9384ad51d1855297f603))


### Documentation

* **edit:** record LineEditor-based line mode; remove line_range_to_source_bytes ([b521de5](https://github.com/MikeGrier/tpu-rs/commit/b521de5e24d2bc2f1145b9c10ee74ca6beca1f68))

## [4.1.0](https://github.com/MikeGrier/tpu-rs/compare/v4.0.2...v4.1.0) (2026-09-10)


### Features

* git-attributes worktree policy, mutation-testing hardening (Milestones 11-12), scope M13 carry-over ([6869a3d](https://github.com/MikeGrier/tpu-rs/commit/6869a3de9450d511701cace53403ddd4fd941e21))
* implement Milestone 13 - tools.rs mutation-testing carry-over ([2e73f58](https://github.com/MikeGrier/tpu-rs/commit/2e73f5861455760e1b9336dd753d6d4b410595d3))


### Bug Fixes

* address additional PR [#72](https://github.com/MikeGrier/tpu-rs/issues/72) review comments (find.rs alloc, replace.rs docs) ([9aebced](https://github.com/MikeGrier/tpu-rs/commit/9aebced73d383dea830dff2f9ae0e3a0a49a6e5a))
* address PR [#72](https://github.com/MikeGrier/tpu-rs/issues/72) review comments (BOM stripping bug, mutants dep) ([eb77075](https://github.com/MikeGrier/tpu-rs/commit/eb770751a6e95fc2cb4b9cb902229bd9ab86c91b))
* pin write_legacy_git_encoding_is_strict to LF to fix CI flakiness ([489f597](https://github.com/MikeGrier/tpu-rs/commit/489f59727045f01d531faf4ef0c904042fa9d63c))
* tpu doctor makes marker suppression and declined peel repairs visible ([63aecd6](https://github.com/MikeGrier/tpu-rs/commit/63aecd609c5fbe295b97c07b79053cb2f0820d39))

## [4.0.2](https://github.com/MikeGrier/tpu-rs/compare/v4.0.1...v4.0.2) (2026-08-29)


### Bug Fixes

* **ci:** re-inject the tpu setup block on release PRs so version bumps stay green ([501bff8](https://github.com/MikeGrier/tpu-rs/commit/501bff829ba0b3b0d5a536a13d07767491e09a23))

## [4.0.1](https://github.com/MikeGrier/tpu-rs/compare/v4.0.0...v4.0.1) (2026-08-29)


### Bug Fixes

* **tpu:** refresh setup guidance for the 2.0.0-4.0.0 behaviour changes ([2a991b5](https://github.com/MikeGrier/tpu-rs/commit/2a991b5daa917d5c58beff821ac00199f3ecc9de))

## [4.0.0](https://github.com/MikeGrier/tpu-rs/compare/v3.0.0...v4.0.0) (2026-08-29)


### ⚠ BREAKING CHANGES

* **tpu:** a `--lines` / `lines` range whose start is past the end of the file is now an error instead of producing empty output. This mostly replaces a process abort (exit 101) with a clean exit 1, but one case flips success into failure: `tpu readex --lines=1` against a zero-line file previously exited 0. End bounds past the last line are still clamped, so `--lines=1-9999` is unaffected.

### Bug Fixes

* **tpu:** honour --bom on empty files in readex ([c90c079](https://github.com/MikeGrier/tpu-rs/commit/c90c079f2bbb133461995ef4ae8733d64c30e783))
* **tpu:** pluralize line counts and make usize::MAX tests target-independent ([e68b347](https://github.com/MikeGrier/tpu-rs/commit/e68b3472b7dcfb304184b9bcf11d88962a596383))
* **tpu:** reject line ranges that start past EOF instead of panicking ([e972962](https://github.com/MikeGrier/tpu-rs/commit/e9729620f12a248f55a8df29583a71158cdcf7b0))

## [3.0.0](https://github.com/MikeGrier/tpu-rs/compare/v2.0.0...v3.0.0) (2026-08-29)


### ⚠ BREAKING CHANGES

* **tpu-mcp:** **tpu-mcp:** `tpu_replace_in_file` no longer expands `\n`, `\r`, `\t`, or `\\` in `replacement`. The text is written verbatim, so `\\` stays two characters and source-level escape sequences survive intact. Previously `\\` silently collapsed to `\`, corrupting Rust/JSON string literals, regex sources, and Windows/UNC paths — a replacement containing `r"\\."` was written as `r"\."`. Pass `expand_escapes: true` to restore the old sed-style decoding; it cannot be combined with `replacement_format`. The `tpu replace` CLI is unchanged and still decodes by default (`--literal-replacement` / `-L` to opt out).

### Features

* **tpu-mcp:** write replace `replacement` verbatim; escape expansion is opt-in ([f538d8e](https://github.com/MikeGrier/tpu-rs/commit/f538d8e6813a18f4361d18a15640edea2cbc8a30))

## [2.0.0](https://github.com/MikeGrier/tpu-rs/compare/v1.3.0...v2.0.0) (2026-08-28)


### ⚠ BREAKING CHANGES

* **tpu-mcp:** a `tpu_replace_in_file` run whose pattern matches zero times now returns `status: "error"` instead of `status: "success"`. The file is left untouched (mtime preserved, no `.bak`). Pass `allow_no_match: true` to restore the previous success-with-`count:0`-and- `warning` behaviour for idempotent re-runs. `count: true` and `dry_run: true` are exempt — they are introspection modes where zero is a legitimate answer — as is a `line_ending` override, which rewrites the file even with zero substitutions.

### Features

* **tpu-mcp:** don't stamp mtime on a no-op replace; error on zero match ([ee93ae2](https://github.com/MikeGrier/tpu-rs/commit/ee93ae2b3e437ef6f563a59d06255899ccb0c4d9))

## [1.3.0](https://github.com/MikeGrier/tpu-rs/compare/v1.2.0...v1.3.0) (2026-08-17)


### Features

* **tpu:** swap globset+walkdir for the globazog globbing engine ([fbbf2f2](https://github.com/MikeGrier/tpu-rs/commit/fbbf2f22306c4d360fb1a69d36d8b1c0d52c930e))


### Bug Fixes

* **tpu:** address PR [#59](https://github.com/MikeGrier/tpu-rs/issues/59) review — actionable walk errors, robust abs-glob rel derivation ([545918a](https://github.com/MikeGrier/tpu-rs/commit/545918a240176fd6a981c467de2862505fca97b7))
* **tpu:** correct walk docs and handle absolute globs in find/doctor ([74fa3b6](https://github.com/MikeGrier/tpu-rs/commit/74fa3b62a44aea02a596e5270ff44d521c80c7a7))


### Performance Improvements

* **tpu:** cache container paths and retire them on ContainerEnd ([f365aec](https://github.com/MikeGrier/tpu-rs/commit/f365aec9c5b34301d212e83147182ad41f73c97f))

## [1.2.0](https://github.com/MikeGrier/tpu-rs/compare/v1.1.0...v1.2.0) (2026-08-13)


### Features

* **tpu-mcp:** cross-process write safety for concurrent edits ([66aa092](https://github.com/MikeGrier/tpu-rs/commit/66aa0920636f4b0db2ecf5c4f3fab286b082966c))


### Bug Fixes

* **tpu-mcp:** race-safe read content_version; robust current_version (PR [#57](https://github.com/MikeGrier/tpu-rs/issues/57) review) ([61af837](https://github.com/MikeGrier/tpu-rs/commit/61af83725e9b33b09bdeebe6837f97e21becbe9c))
* **tpu-mcp:** report content_version from append diff:true path (PR [#57](https://github.com/MikeGrier/tpu-rs/issues/57) review) ([ba64425](https://github.com/MikeGrier/tpu-rs/commit/ba64425d36468cf2248ef4cc75db462e1ae3f583))
* **tpu-mcp:** skip write lock on replace count/dry_run previews; correct CAS guidance (PR [#57](https://github.com/MikeGrier/tpu-rs/issues/57) review) ([44d8ab5](https://github.com/MikeGrier/tpu-rs/commit/44d8ab5862378e33d14f7bbeafdb770bdabc07a9))
* update rust-toolchain action to 1.96.0 to match rust-toolchain.toml ([c4cc762](https://github.com/MikeGrier/tpu-rs/commit/c4cc762e40b1aa7b5c677982ba5dd719187230f5))

## [1.1.0](https://github.com/MikeGrier/tpu-rs/compare/v1.0.0...v1.1.0) (2026-08-13)


### Features

* **tpu-mcp:** add *_format base64/hex channel to bypass JSON-escape hazard ([aacf03b](https://github.com/MikeGrier/tpu-rs/commit/aacf03bf84e8e3ce7176d25b61826ea0b8e40c6d))
* **tpu-mcp:** echo compact diff by default on small replace changes ([6189e48](https://github.com/MikeGrier/tpu-rs/commit/6189e48214fdb54e06220b4af25ce579c37e261d))
* **tpu, tpu-mcp:** report zero-match replace no-ops and pin tool/setup versions for drift detection ([a50b45a](https://github.com/MikeGrier/tpu-rs/commit/a50b45af3217f33d5f5a5fba2b6ddc116c74b896))


### Bug Fixes

* **replace:** bound text_budget_lines by candidate size; guard .bak cleanup on zero-match no-op ([9c565f0](https://github.com/MikeGrier/tpu-rs/commit/9c565f0ac4f9ba7b3dbabe3028ae863c1933dcf2))
* **replace:** correct multi-region hunk-header line numbers; harden zero-match tests ([6f3e3c6](https://github.com/MikeGrier/tpu-rs/commit/6f3e3c67b7ae7e4751cb6e7060100cf6db8f9a41))
* **tools:** sanitize pattern field in invocation header ([b77f54e](https://github.com/MikeGrier/tpu-rs/commit/b77f54e12b9f16467aac81f58cd15fa41068d625))
* **tpu-mcp:** clarify replacement_format CR docs; bound echo line length ([20fbece](https://github.com/MikeGrier/tpu-rs/commit/20fbeced36f49a0069a7a334f656ddf9858c3713))
* **tpu:** avoid full-file diff clone for replace's default echo; fix \r docs ([d691ed5](https://github.com/MikeGrier/tpu-rs/commit/d691ed531f45486a81dd10830d1272520330a098))
* **tpu:** fix line_no/scanned_to desync after a trailing-newline match ([6fddda4](https://github.com/MikeGrier/tpu-rs/commit/6fddda4ab46ef1fade177e58ae7c19748fb9f33c))
* **tpu:** fix new_line_count trailing-newline overcount; bound region text ([16debce](https://github.com/MikeGrier/tpu-rs/commit/16debcecbe9c7ea0bd8168a761e574cc0bec534e))

## [1.0.0](https://github.com/MikeGrier/tpu-rs/compare/v0.6.0...v1.0.0) (2026-08-06)


### ⚠ BREAKING CHANGES

* **tpu:** `--fixed-strings`/`-F` (CLI) and `fixed_strings` (MCP) have been removed from `find` and `replace`. `pattern` is now matched literally by default; pass `--regex`/`-E` or `"regex": true` to opt into regex matching. Existing scripts/tool calls that relied on implicit regex matching (capture groups, anchors, character classes, alternation, etc.) must add `--regex`/`-E` or `"regex": true`.

### Features

* **tpu:** make regex opt-in for `find`/`replace` (was implicit default) ([c0ee92b](https://github.com/MikeGrier/tpu-rs/commit/c0ee92b6c749bc6dccbfc445e3a2bf8cbb532624))


### Bug Fixes

* **tpu-mcp:** qualify conditional \$\$ dollar-sign wording; add \ ambiguity regression tests ([67d4ac9](https://github.com/MikeGrier/tpu-rs/commit/67d4ac9dc85a222096dc365966645aff03b10292))
* **tpu-mcp:** use actual JSON syntax in the fixed_strings migration error message ([e00df51](https://github.com/MikeGrier/tpu-rs/commit/e00df513f5f191bb319a55cf416e454b59dc2963))
* **tpu:** reject removed fixed_strings arg, rename FS-IT tests, clarify find path-required error ([90ee1f5](https://github.com/MikeGrier/tpu-rs/commit/90ee1f5a73a7535ccf9df0e2b8d7b91155954004))

## [0.6.0](https://github.com/MikeGrier/tpu-rs/compare/v0.5.1...v0.6.0) (2026-08-03)


### Features

* **tpu:** add create-only file writes and fix replace literal $ handling ([bfc8199](https://github.com/MikeGrier/tpu-rs/commit/bfc8199f29402ef7c2a895c9b214b90646e9de2d))


### Bug Fixes

* **tpu:** close TOCTOU race in `create` and fix hardcoded path in docs ([5aa3af0](https://github.com/MikeGrier/tpu-rs/commit/5aa3af0fd45db1ade2f9ae9e172385c4e60150c9))

## [0.5.1](https://github.com/MikeGrier/tpu-rs/compare/v0.5.0...v0.5.1) (2026-06-25)


### Bug Fixes

* correct replace --line-ending on UTF-16 and unify atomic writes ([38cb035](https://github.com/MikeGrier/tpu-rs/commit/38cb035de623e22fada3cd376b924a56a7fb38ee))
* step replace_u16_pairs by whole UTF-16 code units ([c801d57](https://github.com/MikeGrier/tpu-rs/commit/c801d570d247997f74e7f03ed4e9a545d17a93f0))

## [0.5.0](https://github.com/MikeGrier/tpu-rs/compare/v0.4.0...v0.5.0) (2026-06-25)


### Features

* **doctor:** git-aware line-ending detection and normalization ([d8d97a1](https://github.com/MikeGrier/tpu-rs/commit/d8d97a19d0b4094e4624b350928a9ad637c6bb87))


### Bug Fixes

* **ci:** install cross-compile target for pinned toolchain (1.95.0) not stable ([bab52be](https://github.com/MikeGrier/tpu-rs/commit/bab52be8cb4cf1e9275ed608eea898bfbb8a7234))
* **doctor:** report encoding-invalid files even with allow-mojibake marker ([1f68e2d](https://github.com/MikeGrier/tpu-rs/commit/1f68e2d5e179b2a97bff6287012399a92409d16a))
* **eol:** gate EOL note to line mode, correct setting name, fix UTF-16 docstring ([3da7840](https://github.com/MikeGrier/tpu-rs/commit/3da784001b39ba837d95fed66b0ca0447e922cb1))
* **git:** report non-conforming EOL as actual; accept file:// git_root in MCP ([e27f883](https://github.com/MikeGrier/tpu-rs/commit/e27f8834128ed6e808018c77550cbb459d81e098))

## [0.4.0](https://github.com/MikeGrier/tpu-rs/compare/v0.3.1...v0.4.0) (2026-06-21)


### Features

* **doctor:** detect U+FFFD replacement-character residue ([e5f20c8](https://github.com/MikeGrier/tpu-rs/commit/e5f20c8ade5d03982e61b5c927dc67b06f4a47d0))
* **tpu-mcp:** switch tool output to NDJSON ([50b496c](https://github.com/MikeGrier/tpu-rs/commit/50b496c653cb7a1b13b1456202c0aa2a3f80604e))


### Bug Fixes

* address Copilot PR review comments ([f5f5d61](https://github.com/MikeGrier/tpu-rs/commit/f5f5d611fb90ed3dc8fcf8069eb6c893ffb4e057))
* collapse multi-line string literal to explicit \\n escape ([e870b9f](https://github.com/MikeGrier/tpu-rs/commit/e870b9f3afb34e70f68687731a64fad8e22a205f))
* **count:** default-flag fold mirrors count::run all-four fallback ([6a76151](https://github.com/MikeGrier/tpu-rs/commit/6a76151777a059d0fdde7f5fc0ea54bf0829fe45))
* **count:** force stats=true and fix patterns schema description ([02b4bce](https://github.com/MikeGrier/tpu-rs/commit/02b4bceaadfb3d49f0cddb78ba01891c43ffa981))
* **extension:** collapse configuration array to single object so gettingStarted link renders ([5db2033](https://github.com/MikeGrier/tpu-rs/commit/5db2033e8b235b0f9fc16732b1b666e5c84ded29))
* fast-path FFFD scan; use Unicode escapes in test ([1052fb4](https://github.com/MikeGrier/tpu-rs/commit/1052fb43d6e7c00659dff93fb2dae7973db73871))
* tpu replace CLI supports --literal-replacement; clarify escaping note ([2342f71](https://github.com/MikeGrier/tpu-rs/commit/2342f71228764b74d1a0a554e766cbbfd91d4e23))
* **tpu-mcp:** fix label alignment and pattern metric isolation in call_count_file ([971db63](https://github.com/MikeGrier/tpu-rs/commit/971db6328e3e84dcce1859fb6a9c595a2d174209))
* **tpu-mcp:** guarantee NDJSON validity after diff output; clarify preview-mode trailers in docs ([9880a6a](https://github.com/MikeGrier/tpu-rs/commit/9880a6aaa8197287f0de86cda2e6fe89f9a87b88))
* **tpu-mcp:** make tpu_count_file emit x-tpu-mcp-result structured JSON ([9da8241](https://github.com/MikeGrier/tpu-rs/commit/9da824128d514324f5dcd57968edddfacb6b34d5))
* **tpu-mcp:** prevent standard-metric / pattern-label collisions in call_count_file ([140f7f9](https://github.com/MikeGrier/tpu-rs/commit/140f7f9840827f120a720ac1da494aa7fe53b148))
* **tpu-mcp:** return Ok(ToolResult) for unknown tools; update call() doc ([4c02b7b](https://github.com/MikeGrier/tpu-rs/commit/4c02b7b578c480cf2dff12cbc5fe8d1301fa79ce))
* **tpu-mcp:** skip blank line in dry_run with no diff; split read vs find in output docs ([6423125](https://github.com/MikeGrier/tpu-rs/commit/6423125a9b731fb3f41965b55949db3a0e230146))
* use .as_str() for context field in json! calls ([54acc1e](https://github.com/MikeGrier/tpu-rs/commit/54acc1e968820168dc71d632a933490d35ff4fcf))
* **worker:** remove redundant type cast on Ok(None) return ([9e211ce](https://github.com/MikeGrier/tpu-rs/commit/9e211ce275e3e40dc6e8b31806bd0791eed9fa91))

## [0.3.1](https://github.com/MikeGrier/tpu-rs/compare/v0.3.0...v0.3.1) (2026-06-12)


### Bug Fixes

* **extension:** split configuration into two blocks for deterministic ordering ([5c6f280](https://github.com/MikeGrier/tpu-rs/commit/5c6f280b6740dce876c69288b583859472c6ed1b))
* **extension:** surface Copilot setup chat in extension settings ([5e3307b](https://github.com/MikeGrier/tpu-rs/commit/5e3307b13b14a461bb20940ece9cd82025a7fc8f))

## [0.3.0](https://github.com/MikeGrier/tpu-rs/compare/v0.2.0...v0.3.0) (2026-06-12)


### Features

* **find:** add explicit glob parameter to filter directory walks ([bb16e6a](https://github.com/MikeGrier/tpu-rs/commit/bb16e6a322d4e8d764cd2f869521a21e5923316b))


### Bug Fixes

* **find:** name both CLI --glob and MCP glob: in directory-error hints ([5e3d595](https://github.com/MikeGrier/tpu-rs/commit/5e3d595b0e88bcca1d79a2c65785694cdf0268f7))

## [0.2.0](https://github.com/MikeGrier/tpu-rs/compare/v0.1.5...v0.2.0) (2026-06-08)


### Features

* force a feature version bump ([#30](https://github.com/MikeGrier/tpu-rs/issues/30)) ([9315ffd](https://github.com/MikeGrier/tpu-rs/commit/9315ffd20aad0ac0ed145d6e895ce07ee3ddffe5))

## [0.1.5](https://github.com/MikeGrier/tpu-rs/compare/v0.1.4...v0.1.5) (2026-05-14)


### Bug Fixes

* trigger release for copy/render/setup changes ([#25](https://github.com/MikeGrier/tpu-rs/issues/25)) ([f69ccb4](https://github.com/MikeGrier/tpu-rs/commit/f69ccb4aa28197f16de7bcc500d2b9a646b4bc4f))

## [0.1.4](https://github.com/MikeGrier/tpu-rs/compare/v0.1.3...v0.1.4) (2026-05-05)


### Bug Fixes

* add workspace-version action path filter; include root Cargo.toml in tpu change detection ([f5403cd](https://github.com/MikeGrier/tpu-rs/commit/f5403cd53b4d43fcc1e0f9712156a9a74f7cd456))
* add workspace-version action path filter; include root Cargo.toml in tpu change detection ([a690d75](https://github.com/MikeGrier/tpu-rs/commit/a690d7555c724fe35621f922585af5d0d879a4a1))
* address PR review feedback on release-please config and workflow messages ([8c03ae7](https://github.com/MikeGrier/tpu-rs/commit/8c03ae7453eac212f5e95be574fac5d1272ac852))
* address PR review feedback on release-please config and workflow messages ([93bf4ac](https://github.com/MikeGrier/tpu-rs/commit/93bf4ac066e5f045057b08e0fe09b988a13cbf1a))
* composite action for version, selective crate publish, update stale tag docs ([902b017](https://github.com/MikeGrier/tpu-rs/commit/902b0177165f4e0183b6c9a3d2e2e8ee12d77824))
* composite action for version, selective crate publish, update stale tag docs ([55113bb](https://github.com/MikeGrier/tpu-rs/commit/55113bbce9a05bf909d3ab4c0d5d6f4ff1e36f23))
* concurrency control, PAT token, and stale tag-format comments in workflows ([6c4b1b3](https://github.com/MikeGrier/tpu-rs/commit/6c4b1b37a8cd97ef00a492c6377742d662b09719))
* concurrency control, PAT token, and stale tag-format comments in workflows ([97c03c7](https://github.com/MikeGrier/tpu-rs/commit/97c03c7f5f1f59622e1ae47cb5f23e57c5e46105))
* correct retry_io doc comment and normalize find glob suggestion ([499daf4](https://github.com/MikeGrier/tpu-rs/commit/499daf4fe8c0d806b4ada57671b8bef9eff3dafa))
* create parent dirs before temp file in write; bump all versions … ([9791819](https://github.com/MikeGrier/tpu-rs/commit/97918193432fe48aec395dd2faa39af2cd6dec6d))
* create parent dirs before temp file in write; bump all versions to 0.1.3 ([2c15d98](https://github.com/MikeGrier/tpu-rs/commit/2c15d9809e49429839f86b34a44d7c80e09f6b42))
* doc precision, named error constants, expand_paths edge cases, tests ([d93ea91](https://github.com/MikeGrier/tpu-rs/commit/d93ea9177bd710f72eb71a2ee47351554969b133))
* fork-safe concurrency (PR number), tag-only version checks, anchored grep ([04e5e88](https://github.com/MikeGrier/tpu-rs/commit/04e5e88914e0161c24dec86224511a89fd1f801d))
* fork-safe concurrency (PR number), tag-only version checks, anchored grep ([4deff34](https://github.com/MikeGrier/tpu-rs/commit/4deff344601a31cd15cc665453bb3244c94b5f33))
* grep || true, targeted Cargo.toml dep check, fork-safe concurrency groups ([5ccb17b](https://github.com/MikeGrier/tpu-rs/commit/5ccb17b01a61d50beec3cacb2e4fd48ee14c20ae))
* grep || true, targeted Cargo.toml dep check, fork-safe concurrency groups ([fbf46b6](https://github.com/MikeGrier/tpu-rs/commit/fbf46b6141c4e28b5580f1dd7e95545ceec58916))
* migration tag fallback, dynamic workspace-key detection, package.json check ([c0b3f7e](https://github.com/MikeGrier/tpu-rs/commit/c0b3f7ee6e970386c37dec3b7469da5e7ef6053a))
* migration tag fallback, dynamic workspace-key detection, package.json check ([d211aba](https://github.com/MikeGrier/tpu-rs/commit/d211aba266361e7ef57bd4f218dc974b5b1077f9))
* POSIX awk, selective-publish version filter, pkg.json check, CI concurrency ([12be8ab](https://github.com/MikeGrier/tpu-rs/commit/12be8abe485001e821b00a7a2d8ea7a3ff11d5c0))
* POSIX awk, selective-publish version filter, pkg.json check, CI concurrency ([2cc5eac](https://github.com/MikeGrier/tpu-rs/commit/2cc5eac81bb42c73819d285aa21a805c143fe56a))
* retry tmp.persist(file) with retry_io in all write paths ([7600e53](https://github.com/MikeGrier/tpu-rs/commit/7600e536786bac9da8944f78e7823b56e4863fee))
* retry transient AV/Defender I/O errors; clear find directory error ([c9f2483](https://github.com/MikeGrier/tpu-rs/commit/c9f248322e053e29c4342844c653e57e5758111b))
* retry transient AV/Defender I/O errors; clear find directory error ([ceebb5c](https://github.com/MikeGrier/tpu-rs/commit/ceebb5ccfbf99fe84703721986c74d04f68ad156))
* use try_exists() instead of exists() in write; add nested-path regression test ([94aab1e](https://github.com/MikeGrier/tpu-rs/commit/94aab1e55febac12f512ab98ef22a7f06dcab73c))
