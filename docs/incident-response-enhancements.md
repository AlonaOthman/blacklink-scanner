# Incident Response Enhancements

This project now enriches every scan with an incident-response assessment, not just a list of suspicious links.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Sources Applied

- NIST SP 800-61 Rev.3: treat incident response as a lifecycle connected to risk management, evidence, recovery, and learning.
- CISA Cybersecurity Incident and Vulnerability Response Playbooks: emphasize identification, coordination, remediation, recovery, and tracked follow-up.
- SANS Incident Handler's Handbook: keep the practical flow of preparation, identification, containment, eradication, recovery, and lessons learned.

## Implemented

- `incident_response` is embedded in JSON and GUI scan reports.
- Terminal output now shows priority, confidence, verdict, actions, and IOC domains.
- HTML reports include an Incident Response panel with actions, evidence, and IOC domains.
- CLI supports `--ir-output <file>` to write a Markdown worksheet for ticketing or handoff.
- `--format all` now writes a Markdown incident worksheet beside JSON and HTML reports.

## Next Useful Directions

- Add source-page snapshots and SHA-256 hashes for evidence preservation.
- Add IOC export formats: plain text, CSV, STIX-like JSON, and SIEM-friendly newline JSON.
- Add baseline/diff mode to compare two scans and highlight newly added external links.
- Add a local allowlist for known business domains to reduce noise.
- Add severity tuning rules based on asset criticality and internet exposure.
- Add optional log correlation imports for web access logs, CMS audit logs, and CDN logs.
- Add a "case folder" export that bundles report, worksheet, IOC files, raw page source, and screenshots.
