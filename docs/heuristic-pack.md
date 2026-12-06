# Heuristic-pack Integrity And Optional HMAC

Schema: `blacklink.heuristic-pack.v1`

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

Optional integrity fields (mirrors `.bltip` enterprise signing):

| Field | Meaning |
|------|---------|
| `payload_sha256` | SHA-256 of canonical body (`schema` + `id` + `description` + `rules`) |
| `signature_alg` | Optional algorithm id (`hmac-sha256`) |
| `signature` | Optional HMAC over the **hex** `payload_sha256` string |

Behavior:

1. **Always on sign**: write `payload_sha256`.
2. **Optional**: when a signing key is provided, attach HMAC-SHA256.
3. **Load soft mode (default)**: unsigned packs load; invalid signature (when a key is provided) fails load.
4. **Enterprise gate**: `--require-heuristic-pack-signature` / GUI checkbox rejects unsigned packs.
5. **Backward compatible**: demo packs without integrity fields remain valid.

Key material:

- File: `--heuristic-pack-signing-key` / `--signing-key` (UTF-8 secret, trimmed)
- Env preferred: `BLACKLINK_HPACK_SIGNING_KEY`
- Env fallback: `BLACKLINK_TIP_SIGNING_KEY` (shared enterprise secret with threat packages)

CLI:

```bash
blacklink-scanner data heuristic-pack sign examples/heuristic-packs/demo-seo-keywords.json -o signed.json --signing-key hpack.key
blacklink-scanner data heuristic-pack verify signed.json --signing-key hpack.key --require-signature
blacklink-scanner scan https://example.com --heuristic-pack signed.json --heuristic-pack-signing-key hpack.key --require-heuristic-pack-signature --i-am-authorized
```
