# Contributing to Calcite

Thanks for taking the time to help. Calcite is deliberately small: a static
site, twelve inspectable installers and a signed manifest. Contributions that
keep it small and honest are welcome.

## Ways to contribute

- **Bug reports** — a broken install line, a checksum mismatch, a wrong byte
  count, a page that does not render.
- **Docs** — clearer quickstart, troubleshooting or uninstall steps.
- **Platform notes** — Windows, macOS and Linux edge cases, old shells, proxies.
- **Accessibility and design** — contrast, focus order, keyboard navigation.
- **Translations** — proposed as a discussion first, so the structure stays
  consistent.

## Ground rules

Every contribution must preserve the product promises:

1. **No telemetry.** No analytics, cookies, pixels, beacons or third-party
   scripts.
2. **No client-side network calls.** The site must not call `fetch`,
   `XMLHttpRequest` or `sendBeacon`.
3. **No accounts.** Nothing to sign in to.
4. **Byte honesty.** Any published size or hash must match the real file.
5. **Inspectable installers.** The pasted line stays short and readable.
6. **No secrets.** Never commit tokens, keys, `.env` files, private paths or
   model weights.

## Working locally

The site is plain static HTML, CSS and JavaScript. There is no build step in this
repository and no dependency to install.

```sh
python -m http.server 8000
```

Then open <http://127.0.0.1:8000/>.

Before opening a pull request, verify every installer against its published hash:

```sh
python - <<'PY'
import hashlib, pathlib
root = pathlib.Path(".")
for line in (root / "SHA256SUMS").read_text().splitlines():
    digest, rel = line.split(None, 1)
    actual = hashlib.sha256((root / rel.strip()).read_bytes()).hexdigest()
    assert actual == digest, f"mismatch: {rel}"
print("all installer checksums match")
PY
```

On Windows, the same check in PowerShell:

```powershell
Get-Content SHA256SUMS | ForEach-Object {
  $hash, $file = $_ -split '\s+', 2
  $actual = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
  if ($actual -ne $hash) { throw "MISMATCH $file" }
}
```

## Installers are generated

The files in `install/` are generated from the distribution manifest. Do not
hand-edit them: a hand edit changes the SHA-256 and breaks verification. Open an
issue with the failing command and output, and the generator will be fixed.

## Commit messages

- Use the imperative mood: `Fix Q8 byte count`, not `Fixed`.
- Keep the subject under 72 characters.
- Explain *why* in the body when the change is not obvious.

## Pull requests

- One concern per pull request.
- Link the issue it closes, if any.
- Include the platform you tested on and the exact command you ran.
- Confirm that no telemetry, client network call, secret or weight file was
  added.

## Code of conduct

By participating you agree to the [Code of Conduct](CODE_OF_CONDUCT.md).
