# Calcite 11B downloads

Calcite is distributed as one pasted line per quant. The line downloads a small,
inspectable installer from this repository, then the installer downloads the
exact GGUF, verifies its byte count, registers a unique Ollama tag, removes its
temporary GGUF, and opens a chat.

No token. No account. No bundled runtime. Ollama must already be installed.

## Pick a quant

| Quant | Ollama tag | File | Exact bytes | Installer |
|---|---|---|---|---|
| Q2_K | `calcite:q2` | `calcite-11b-Q2_K.gguf` | 4,163,732,160 | [Windows](https://calcite-ai.site/install/install-windows-q2.ps1) · [POSIX](https://calcite-ai.site/install/install-posix-q2.sh) |
| Q3_K_M | `calcite:q3` | `calcite-11b-Q3_K_M.gguf` | 5,404,336,832 | [Windows](https://calcite-ai.site/install/install-windows-q3.ps1) · [POSIX](https://calcite-ai.site/install/install-posix-q3.sh) |
| Q4_K_M | `calcite:q4` | `calcite-11b-Q4_K_M.gguf` | 6,723,322,560 | [Windows](https://calcite-ai.site/install/install-windows-q4.ps1) · [POSIX](https://calcite-ai.site/install/install-posix-q4.sh) |
| Q5_K_M | `calcite:q5` | `calcite-11b-Q5_K_M.gguf` | 7,906,247,360 | [Windows](https://calcite-ai.site/install/install-windows-q5.ps1) · [POSIX](https://calcite-ai.site/install/install-posix-q5.sh) |
| Q6_K | `calcite:q6` | `calcite-11b-Q6_K.gguf` | 9,163,104,960 | [Windows](https://calcite-ai.site/install/install-windows-q6.ps1) · [POSIX](https://calcite-ai.site/install/install-posix-q6.sh) |
| Q8_0 | `calcite:q8` | `calcite-11b-Q8_0.gguf` | 11,867,693,760 | [Windows](https://calcite-ai.site/install/install-windows-q8.ps1) · [POSIX](https://calcite-ai.site/install/install-posix-q8.sh) |

The generated installer checksums live in `dist/manifest.json`. The website
serves the same commands from `download.html`.

## What the line does

1. Checks for `ollama` and prints the official download link if it is missing.
2. Downloads the small installer for the chosen quant and platform.
3. Downloads the byte-exact GGUF (`curl`, BITS, or `Invoke-WebRequest` on
   Windows; `curl` or `wget` on macOS/Linux).
4. Compares the file size with the published byte count. A mismatch fails
   before Ollama sees the file.
5. Writes a Modelfile with a 4,096-token context and the real-turn identity
   template.
6. Runs `ollama create <tag> -f <Modelfile>`, then removes the temporary GGUF.
7. Opens `ollama run <tag>` unless `-NoRun` / `CALCITE_NO_RUN=1` is set.

## Verify before running

```text
https://calcite-ai.site/dist/manifest.json
```

Each installer's SHA-256 is recorded in that manifest. Every GGUF is verified
by exact byte count at install time.
