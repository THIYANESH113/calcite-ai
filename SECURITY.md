# Security Policy

Calcite makes a small, specific promise: **it runs locally and collects nothing.**
That promise is a security boundary, and we treat breaks in it as vulnerabilities.

## Supported versions

| Version | Supported |
|---|---|
| `3.x` | ✅ |
| `< 3.0` | ❌ |

Only the current published installers in [`install/`](install) are supported.
Older tags may still run, but they are not patched.

## Report a vulnerability

**Do not open a public issue for an unpatched vulnerability.**

Email **nandakummaethiyanesh@gmail.com** with the subject `Calcite security` and
include:

- the installer or page involved, and the exact command you ran;
- the output you got and the output you expected;
- the platform and Ollama version;
- any relevant checksum or manifest entry.

You will get an acknowledgement within **48 hours** and a status update within
**5 business days**.

## In scope

- A network call in the site or installers that is not to the published domain.
- A telemetry, cookie, analytics or beacon path.
- A checksum or byte-count check that can be bypassed.
- A path traversal or arbitrary-write issue in an installer.
- A hosted download that does not match its published SHA-256.
- A secret, token or private path exposed in the repository.

## Out of scope

- Model output that is wrong, biased, unsafe or hallucinated. Calcite is a
  quantized 11B model; verify its code before running it.
- Issues that require an already-compromised machine.
- Missing hardening headers on a host we do not control.
- Denial of service against a third-party host.
- Reports generated only by an automated scanner without a reproducible case.

## Disclosure

We will credit reporters who want credit. Please give us a reasonable window to
ship a fix before publishing details.

## Verify what you download

```text
https://calcite-ai.site/dist/manifest.json
```

```sh
sha256sum -c SHA256SUMS
```
