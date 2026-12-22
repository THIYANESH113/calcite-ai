<div align="center">

<img src="assets/img/og.png" alt="Calcite 11B — Local intelligence. Mineral clarity." width="100%">

# Calcite 11B

**Local intelligence. Mineral clarity.**

An 11-billion-parameter coding model that runs entirely inside [Ollama](https://ollama.com).
Six byte-verified GGUF quants, one pasted install line, and no account, token,
telemetry or cloud inference.

[**Website**](https://calcite-ai.site) · [Docs](https://calcite-ai.site/docs.html) · [Download](https://calcite-ai.site/download.html) · [Model card](https://huggingface.co/thiyanesh11/calcite-11b) · [Changelog](https://calcite-ai.site/changelog.html)

<p>
  <a href="https://calcite-ai.site"><img alt="Website" src="https://img.shields.io/badge/website-calcite--ai.site-0d9488?style=flat-square"></a>
  <a href="https://huggingface.co/thiyanesh11/calcite-11b"><img alt="Hugging Face" src="https://img.shields.io/badge/%F0%9F%A4%97%20Hugging%20Face-calcite--11b-ffd21e?style=flat-square"></a>
  <a href="https://github.com/THIYANESH113/calcite-ai/releases"><img alt="Release" src="https://img.shields.io/github/v/release/THIYANESH113/calcite-ai?style=flat-square&color=0d9488"></a>
  <a href="https://github.com/THIYANESH113/calcite-ai/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/THIYANESH113/calcite-ai?style=flat-square&color=0d9488"></a>
  <img alt="License" src="https://img.shields.io/badge/license-MIT%20%2B%20Apache--2.0-blue?style=flat-square">
  <img alt="Runtime" src="https://img.shields.io/badge/runtime-Ollama%200.40%2B-black?style=flat-square">
  <img alt="Platforms" src="https://img.shields.io/badge/platforms-Windows%20%7C%20macOS%20%7C%20Linux-444?style=flat-square">
  <img alt="Telemetry" src="https://img.shields.io/badge/telemetry-0-brightgreen?style=flat-square">
</p>

</div>

---

## Why Calcite

- **Local by construction.** The only chat backend is your own Ollama endpoint at
  `http://127.0.0.1:11434`. Prompts, files and completions never leave the machine.
- **One line, no wrapper.** Calcite is a normal Ollama tag, not a second app,
  daemon or background service. `ollama run calcite:q3` is the whole interface.
- **Byte honesty.** Every GGUF is pinned to a dataset version and checked against
  its exact byte count. Every installer has a published SHA-256.
- **Inspectable installers.** The pasted line is short. It downloads a small,
  readable script that you can open before running.

Calcite is a quantized 11B model. It can be wrong, can invent APIs and is slow on
CPU-only hardware. Verify code before running it. See [Limitations](#limitations).

---

## Install

Pick one quant and paste the matching line into a terminal. The examples below
install **Q3_K_M**, the daily driver for an 8–10 GB machine. Swap `q3` for `q2`,
`q4`, `q5`, `q6` or `q8` to install another quant.

### Windows — PowerShell **or** Command Prompt

The line deliberately contains no `$` variables, so PowerShell cannot expand it
before `powershell.exe` receives it.

```powershell
powershell -NoProfile -ExecutionPolicy Bypass -Command "[Net.ServicePointManager]::SecurityProtocol=[Net.SecurityProtocolType]::Tls12;(New-Object Net.WebClient).DownloadFile('https://calcite-ai.site/install/install-windows-q3.ps1',(Join-Path ([IO.Path]::GetTempPath()) 'calcite-install-q3.ps1'));& (Join-Path ([IO.Path]::GetTempPath()) 'calcite-install-q3.ps1')"
```

### macOS / Linux — POSIX shell

```sh
u='https://calcite-ai.site/install/install-posix-q3.sh';o="${TMPDIR:-/tmp}/calcite-install-q3.sh";(command -v curl >/dev/null 2>&1 && curl -fsSL "$u" -o "$o" || wget -qO "$o" "$u") && sh "$o"
```

The installer finds Ollama, downloads the GGUF, verifies the exact byte count,
writes a 4,096-token Modelfile, runs `ollama create`, removes its temporary GGUF
and opens `ollama run calcite:q3`.

> Ollama 0.40+ must already be installed. Get it from
> [ollama.com/download](https://ollama.com/download). Calcite does not bundle a
> runtime.

---

## Quants

One model, six compression levels. There is no Q7 in llama.cpp.

| Tag | Quant | Exact bytes | Display | Suggested RAM | Best for |
|---|---|---:|---:|---:|---|
| `calcite:q2` | Q2_K | 4,163,732,160 | 4.16 GB | 4–5 GB | smallest machines |
| `calcite:q3` | Q3_K_M | 5,404,336,832 | 5.40 GB | 8–10 GB | daily driver |
| `calcite:q4` | Q4_K_M | 6,723,322,560 | 6.72 GB | 8–10 GB | balanced |
| `calcite:q5` | Q5_K_M | 7,906,247,360 | 7.91 GB | 10–12 GB | sharper code |
| `calcite:q6` | Q6_K | 9,163,104,960 | 9.16 GB | 12–16 GB | near-lossless chat |
| `calcite:q8` | Q8_0 | 11,867,693,760 | 11.87 GB | 20–24 GB | archival quality |

The GGUF URL, installer URL, byte count and SHA-256 for every quant live in
[`dist/manifest.json`](dist/manifest.json), mirrored at
[`downloads/manifest.json`](downloads/manifest.json).

---

## Verify what you run

```text
https://calcite-ai.site/dist/manifest.json
```

The manifest is the single machine-readable source of truth. It pins every GGUF
to a dataset version, so a file cannot move under an install.

Installer checksums ship in [`SHA256SUMS`](SHA256SUMS):

```sh
sha256sum -c SHA256SUMS
```

On Windows PowerShell:

```powershell
Get-Content SHA256SUMS | ForEach-Object {
  $hash, $file = $_ -split '\s+', 2
  $actual = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
  if ($actual -ne $hash) { throw "MISMATCH $file" }
}
```

---

## What the installer does

1. Finds `ollama` on `PATH`, or probes the standard Ollama install locations so a
   freshly installed CLI works even in an old shell.
2. Downloads the chosen GGUF to a cache directory:
   - Windows: `%LOCALAPPDATA%\Calcite\models`
   - macOS/Linux: `${XDG_CACHE_HOME:-~/.cache}/calcite/models`
3. Prefers `curl.exe` on Windows, then BITS, then `Invoke-WebRequest`. On
   macOS/Linux it uses `curl`, then `wget`.
4. Compares the downloaded file with the published byte count. A mismatch fails
   **before** `ollama create` sees the file.
5. Writes a Modelfile with `PARAMETER num_ctx 4096` and the real-turn identity
   template.
6. Runs `ollama create <tag> -f <Modelfile>`, then removes the downloaded GGUF
   because Ollama keeps its own copy.
7. Runs `ollama run <tag>`.

Useful switches:

| Platform | Skip the chat | Keep the GGUF | Change context |
|---|---|---|---|
| Windows | `-NoRun` | `-KeepGguf` | `-NumCtx 8192` |
| macOS/Linux | `CALCITE_NO_RUN=1` | `CALCITE_KEEP_GGUF=1` | `CALCITE_NUM_CTX=8192` |

```powershell
# Windows: install, keep the source GGUF, do not open the chat yet
& "$env:TEMP\calcite-install-q3.ps1" -NoRun -KeepGguf
```

```sh
# macOS/Linux: install with a larger context, then run it yourself
CALCITE_NUM_CTX=8192 sh /tmp/calcite-install-q3.sh
```

---

## Use Calcite

```sh
ollama list
ollama run calcite:q3
ollama ps
```

In the Ollama desktop app, choose **calcite:q3** from the model menu. Any Ollama
client can use the same tag at `http://127.0.0.1:11434`.

Install another quant and it appears alongside the first:

```sh
ollama run calcite:q6
```

Remove one:

```sh
ollama rm calcite:q3
```

---

## Docs

| Guide | What it covers |
|---|---|
| [Quickstart](https://calcite-ai.site/docs/quickstart.html) | First install, first prompt, model menu |
| [Install](https://calcite-ai.site/docs/install.html) | Every flag, cache path and platform note |
| [Quants](https://calcite-ai.site/docs/quants.html) | RAM, speed and quality trade-offs |
| [Troubleshooting](https://calcite-ai.site/docs/troubleshooting.html) | `ollama` not found, checksum mismatch, speed |
| [Uninstall](https://calcite-ai.site/docs/uninstall.html) | Remove a tag, the cache and the Modelfile |

---

## Repository layout

This repository is the **public distribution**: the site that serves
`calcite-ai.site`, all twelve installers, the signed manifest and the docs.

| Path | Purpose |
|---|---|
| `*.html` | Static site: home, models, download, docs, community, changelog, legal |
| `assets/` | CSS, JavaScript and brand assets |
| `docs/` | Install, quickstart, quants, troubleshooting and uninstall pages |
| `install/` | 12 generated installers — Windows `.ps1` and POSIX `.sh`, one per quant |
| `dist/manifest.json` | Machine-readable manifest: URLs, byte counts, SHA-256 |
| `downloads/` | Human download notes and a mirror of the manifest |
| `SHA256SUMS` | Checksums for every installer in `install/` |
| `LICENSE` | MIT license for the site, docs and installers |
| `LICENSE-APACHE` | Apache-2.0 license for the modified model weights |
| `NOTICE` | Required third-party attribution |
| `tools/calcite-verify/` | Rust verifier for manifest mirrors, installer checksums and GGUF headers |
| `.github/` | Issue forms, PR template, release workflow |

The model build kit (training, merge and quantization scripts) is maintained
separately and is not required to run Calcite.

### Verify the distribution offline

`tools/calcite-verify` is a small Rust CLI that checks both manifest copies,
every installer's byte count and SHA-256 against `dist/manifest.json` and
`SHA256SUMS`, and a local GGUF's exact byte count and header before you
register it:

```sh
cargo run --locked --release --manifest-path tools/calcite-verify/Cargo.toml -- check
cargo run --locked --release --manifest-path tools/calcite-verify/Cargo.toml -- gguf q3 /path/to/calcite-11b-Q3_K_M.gguf
```

---

## Security and privacy

- **0 telemetry.** No analytics, cookies, pixels or beacons.
- **0 client-side network calls.** `assets/js/site.js` makes no `fetch`,
  `XMLHttpRequest` or `sendBeacon` calls.
- **0 accounts.** Nothing to sign in to, nothing to revoke.
- **Byte verification before registration.** A truncated or substituted GGUF
  fails before Ollama imports it.
- **Published checksums.** Installers and manifest entries carry SHA-256.

Found a leak or a tracker? Do **not** open a public issue. Email
**nandakummaethiyanesh@gmail.com** with subject `Calcite security`, or follow
[SECURITY.md](SECURITY.md).

---

## Model card

| Field | Value |
|---|---|
| Name | Calcite 11B |
| Parameters | 11,167,748,096 |
| Base | Mistral-7B-Instruct-v0.2 (Apache-2.0) |
| Architecture | Depth-upscaled 32 → 50 layers, then QLoRA SFT |
| Format | GGUF, six quantizations |
| Prompt format | ChatML (`<|im_start|>…<|im_end|>`) turns |
| Default context | 4,096 tokens (configurable) |
| Runtime | Ollama 0.40+ |
| Distribution | Direct GGUF files + inspectable installers |
| Telemetry | None |

### Intended use

A local, single-user coding and reasoning assistant: explaining code, finding
bugs, reviewing a diff, writing small scripts, and answering ordinary questions
without sending prompts to a hosted service.

### Limitations

Calcite is a quantized 11B model. It can be wrong, can invent APIs, and can be
slow on CPU-only hardware. Verify code before running it. Quantization trades a
small amount of quality for memory and speed. Do not use it as the only check
for security, medical, legal or financial decisions.

### Identity

The install-time template teaches the creator answer by example:

> Thiyanesh.N and ESF Interactive team built me. They are the creator and founder of me.

The base weights are shared across all six tags; the tag, context setting and
template are applied by the installer, so the identity stays consistent without
retraining six separate GGUFs.

---

## License and attribution

- **Site, docs and installers:** [MIT](LICENSE)
- **Modified model weights:** [Apache-2.0](LICENSE-APACHE)
- **Base model:** [Mistral-7B-Instruct-v0.2](https://huggingface.co/mistralai/Mistral-7B-Instruct-v0.2) (Apache-2.0)
- **Training data:** UltraChat / ultrachat_200k (MIT)

See [NOTICE](NOTICE) for the full attribution block. Ollama is a separate
project under the MIT license and is required at runtime but not bundled.

---

## Contact

- **Email:** nandakummaethiyanesh@gmail.com
- **Instagram:** [@thiyxn_](https://www.instagram.com/thiyxn_/)
- **Issues:** [open an issue](https://github.com/THIYANESH113/calcite-ai/issues)

Built by **Thiyanesh.N** and the **ESF Interactive** team.

<div align="center">

**[Website](https://calcite-ai.site)** · **[Docs](https://calcite-ai.site/docs.html)** · **[Download](https://calcite-ai.site/download.html)** · **[Hugging Face](https://huggingface.co/thiyanesh11/calcite-11b)**

</div>
