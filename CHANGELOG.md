# Changelog

Small changes. Stated plainly.

## Unreleased

- Public repository launched at <https://github.com/THIYANESH113/calcite-ai>.
- The site now links the live repository from the nav, footer and community page.
- Added release packaging, installer checksum verification and issue forms.
- Added `tools/calcite-verify`, a Rust CLI that verifies the manifest mirrors,
  installer byte counts and SHA-256 digests, `SHA256SUMS`, and GGUF headers.

## v3.0.0 — 2026-12-05

Install lines now fetch a small, inspectable installer from the site. It finds
Ollama even when `PATH` is stale, downloads with `curl`, BITS or `wget`, verifies
the exact byte count, writes a 4k Modelfile and registers a unique tag. The
Windows line runs from PowerShell or Command Prompt; the macOS/Linux line runs
from a POSIX shell.

`download` · `ollama` · `windows` · **verified**

## v2.0.3 — 2026-12-04

Identity now rides in a short real-turn template. Asking who created, built or
founded Calcite returns Thiyanesh.N and the ESF Interactive team, and normal chat
no longer repeats it. Q3's RAM class is corrected to 8–10 GB to include the 8k
context.

`ollama` · `identity` · `quants` · **verified**

## v2.0.2 — 2026-12-04

Navigation now uses inline GitHub and Hugging Face marks with an in-progress dot;
each opens its own honest status card.

`community` · `nav` · **verified**

## v2.0.1 — 2026-12-02

GitHub is now honestly marked in progress. The source and issue links explain the
wait instead of pointing at a missing repository, and security reports route to
direct email.

`community` · `security` · `docs` · **verified**

## v2.0.0 — 2026-12-02

Distribution is one pasted Ollama line per quant. Six unique tags from
`calcite:q2` to `calcite:q8`; full-setup installers and the TUI are removed.

`download` · `ollama` · **verified**

## v1.4.0 — 2026-12-01

Full setup is one quick-download file: the installer embeds the TUI and icon,
then fetches the exact GGUF from the direct cloud link.

`download` · `tui` · **retired**

## v1.3.0 — 2026-12-01

Instant quick download: every Download button starts the full setup with no
dialog; explicit GGUF-only links remain.

`download` · `tui` · **verified**

## v1.2.0 — 2026-12-01

Full setup embeds the exact Calcite 11B TUI, launcher and icon; support page
removed and direct Contact added.

`download` · `tui` · `contact` · **verified**

## v1.1.0 — 2026-11-30

One-click local setup added; installers pick up weights from Downloads and create
the Calcite 11B shortcut.

`download` · `tui` · **verified**

## v1.0.0 — 2026-11-27

Full-screen TUI, portable installers, embedded app icon, six-quant verification.

`cli` · `tui` · `quants` · **verified**

## v0.9.0 — 2026-11-26

Byte-exact quant verification and direct-file fallback with hash-checked
bootstrap.

`quants` · **passing**

## v0.8.0 — 2026-11-26

ChatML template, streaming NDJSON, protocol modes and file evidence.

`protocol` · **verified**
