# Security Policy

## Reporting a Vulnerability

Do not open public GitHub issues for security vulnerabilities. Report them privately via [GitHub Security Advisories](https://github.com/Liteykin/typhon/security/advisories/new).

Include reproduction steps, target OS/architecture, and the output of `typhon --version`.

## Security Model

- **Zero external crate dependencies:** Every crate from parser to code generator lives in this repository (`Cargo.lock` contains only workspace crates).
- **Memory safety:** `unsafe_code = "deny"` and `unsafe_op_in_unsafe_fn = "deny"` are enforced workspace-wide; the minimal required `unsafe` blocks are isolated and documented with `SAFETY` invariants.
- **Release integrity & provenance:**
  - Every release publishes `SHA256SUMS` and GitHub SLSA build provenance attestations (`actions/attest`).
  - `scripts/install.sh` enforces HTTPS (`--no-insecure --proto =https`), verifies SHA-256 digests before unpacking, and replaces binaries atomically.
  - Verify downloads independently with `gh attestation verify typhon-*.tar.gz --repo Liteykin/typhon`.
- **Cache isolation:** `typhon run` authenticates `.typhon_cache` entries with a per-user secret key stored in `~/.cache/typhon` (or `%LOCALAPPDATA%\typhon`) and ignores cached binaries produced by other users or untrusted archives.
