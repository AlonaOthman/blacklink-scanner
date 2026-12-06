# Extract-pack (blacklink.extract-pack.v1)

Declarative, offline absolute-URL peels for air-gapped IR. Packs are **detection-as-data**: they recover indicators from page dumps / fixtures and never execute remote content.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Schema

```json
{
  "schema": "blacklink.extract-pack.v1",
  "id": "demo-seo-sinks",
  "description": "...",
  "rules": [
    {
      "id": "rule-id",
      "source_tag": "pack-rule",
      "pattern": "(?i)...(https?://[^\"']{8,300})..."
    }
  ]
}
```

Rules:

1. Each `pattern` is a Rust `regex` pattern.
2. **Capture group 1** must be an absolute `http://`, `https://`, `ws://`, or `wss://` URL (pack apply rejects non-absolute captures).
3. Prefer bounded quantifiers (`{8,300}`) — avoid catastrophic backtracking on large HTML.
4. `source_tag` defaults to `pack-rule` (CLI/GUI/report labels share this id).

## Built-in examples

| Pack | Purpose |
|------|---------|
| `examples/extract-packs/demo-seo-sinks.json` | Minimal SEO sink demo |
| `examples/extract-packs/multi-stack-ir-peels.json` | PHP/Java/.NET/static IR remote I/O peels (#69/#70) |



## Path resolution (#71)

Relative --extract-pack / GUI paths resolve in this order (first existing file wins):

1. As given (absolute or cwd-relative)
2. Current working directory + path
3. Up to 5 parent directories of cwd (repo-root convenience for xamples/...)
4. Executable directory + path
5. Executable parent(s) (covers 	arget/debug / 	arget/release layouts)
6. Executable-adjacent xamples/extract-packs/<basename>

Packs are **never auto-loaded** for every scan — operators must pass paths (CLI/GUI). Built-in multi-stack peels in the binary remain independent of pack files.

## CLI / GUI parity

```bash
# Offline extract (fixture / air-gap sample)
blacklink-scanner extract path/to/dump.html \
  --base-url https://www.example.com/ \
  --extract-pack examples/extract-packs/multi-stack-ir-peels.json

# Live scan
blacklink-scanner scan https://example.com \
  --extract-pack examples/extract-packs/multi-stack-ir-peels.json \
  --i-am-authorized
```

GUI Scan advanced: extract-pack paths field (comma/newline) matches CLI `--extract-pack`.

Packs **complement** built-in extractors (`SERVER_INJECT`, JS sinks, etc.); they do not replace them. Use packs for enterprise handoff of org-specific peels without rebuilding the binary.
