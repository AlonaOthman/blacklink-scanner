# Security Policy — BlackLink Scanner

BlackLink is a **defensive incident-response (IR)** tool for authorized malicious-link / blacklink analysis.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Supported use

- Scan only assets you are **authorized** to test (written approval / engagement scope).
- Prefer offline extract + Detection-as-Data packs for air-gapped samples.
- Local API defaults to **loopback only**; do not expose it on untrusted networks without a token and explicit non-loopback flag.

## Authorization gates

| Surface | Gate |
|---------|------|
| CLI scan / batch | `--i-am-authorized` (recorded in `policy_audit`) |
| GUI Scan | Authorization checkbox (same policy field) |
| Monitor jobs | `--i-am-authorized` / GUI requires Scan checkbox first |
| Local API | JSON `i_am_authorized=true` on `POST /scan` and monitor execution |

Unauthorized use against third-party systems is out of scope and prohibited.

## What this project does **not** do

- Generate exploits, PoCs, weaponized payloads, or offensive modules
- Mutate host firewall / proxy / security policy as a product feature
- Auto-load unsigned remote code packs
- Bypass WAF / anti-bot challenges (protection state may be recorded, not defeated)

Full engineering policy: [docs/SECURE-SDLC.md](docs/SECURE-SDLC.md).

## Reporting security issues

If you believe you found a vulnerability **in BlackLink itself** (for example path traversal in package import, command injection in a CLI flag, or auth-gate bypass):

1. Do **not** open a public issue with exploit detail.
2. Prefer a private report to the maintainers / security contact for your deployment.
3. Include: version (`blacklink-scanner --version`), OS, minimal reproduction, impact, and whether credentials/tokens were involved.

We prioritize: auth-gate integrity, loopback API binding, package integrity (hash/HMAC), and resource exhaustion via unbounded buffers.

## Supply chain & integrity

- Threat packages (`.bltip`) and heuristic-packs support `payload_sha256` and optional HMAC.
- Prefer signed packs in enterprise deployments (`--require-heuristic-pack-signature` where applicable).
- Do not commit signing keys; use env `BLACKLINK_TIP_SIGNING_KEY` / `BLACKLINK_HPACK_SIGNING_KEY` or key files.

## Safe defaults (operators)

- Respect `robots.txt` unless you intentionally pass `--ignore-robots` on authorized scope.
- Private redirect follow is blocked by default.
- Live matrix scripts default to **DryRun**; live runs require `-IAmAuthorized` and explicit `-DryRun:$false`.
- Export handoff: SARIF `packAudit` / `.blcase` for colleague review without re-scanning.

## Related docs

- [docs/SECURE-SDLC.md](docs/SECURE-SDLC.md) — always-on SDLC rules
- [docs/ENGINEERING-HYGIENE.md](docs/ENGINEERING-HYGIENE.md) — offline gates and modularity
- [ARCHITECTURE.md](ARCHITECTURE.md) — Core/Shell and SOC quick path
- [README.md](README.md) — operator quick start
