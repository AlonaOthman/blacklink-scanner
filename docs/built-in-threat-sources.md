# Built-In Threat Data Sources

`blacklink-scanner data update` now uses an internal source manifest instead of a few hard-coded text downloads. The update pipeline records source metadata in the `.bltip` package and normalizes supported formats into URL, domain, IP, and CIDR indicators.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Enabled Sources

| Source | Authority | Format | Use |
| --- | --- | --- | --- |
| abuse.ch URLhaus hostfile | abuse.ch | hostfile | Malware distribution hosts |
| abuse.ch URLhaus online URL list | abuse.ch | URL list | Currently active malware URLs |
| OpenPhish community feed | OpenPhish | URL list | Phishing URLs |
| abuse.ch Feodo Tracker C2 IP blocklist | abuse.ch | IP CSV | Malware C2 IP indicators |
| Emerging Threats compromised IPs | Proofpoint Emerging Threats | IP list | Compromised host IP indicators |
| CINS Score badguys IP list | CINS Score / CI Army | IP list | Poor-reputation attacking IP indicators |
| DShield top attacking subnets | SANS ISC / DShield | tabular subnet list | Recent top attacking/scanning subnets |
| CERT Polska Warning List | CERT Polska | uBlock/adblock list | Malicious domains from CERT Polska |
| Spamhaus DROP | Spamhaus | DROP text list | Network ranges kept for incident triage context |

## Format Handling

- `hostfile`: extracts domains from lines such as `127.0.0.1 bad.example`.
- `url-list`: extracts exact `http://` and `https://` URLs.
- `adblock`: extracts domains from uBlock/adblock patterns such as `||bad.example^`.
- `spamhaus-drop`: stores CIDR/network indicators for triage context.
- `ip-csv`: extracts IP addresses from CSV-style feeds.
- `ip-list`: extracts line-oriented exact IP indicators.
- `dshield-block`: converts DShield start-IP/prefix rows into CIDR indicators.

These sources are selected for the default updater only when they are public, machine-readable, currently reachable, and usable without hard-coded API credentials. Stale, discontinued, Cloudflare-blocked, or contract/API-only feeds are intentionally excluded from the default no-key updater.

## Package Metadata

Each source written into `.bltip` includes:

- name
- URL
- homepage
- authority
- format
- refresh hint
- update time
- entry count

Manual rules are stored with `source = "custom"` and are managed by both CLI and GUI.

## Synchronization Policy

Internet-fed sources are synchronized per source, not appended forever:

- If a source updates successfully, old entries from that same source are removed and replaced with the current feed contents.
- If a source fails to update, its previous entries are kept to avoid accidental data loss during network or upstream outages.
- Manual analyst rules use `source = "custom"` and are never removed by internet source synchronization.
- The package may keep the same indicator from multiple sources so analysts can see provenance; detection matching operates by the indicator type stored in the package.

## DNS And IP/CIDR Matching

During a scan, BlackLink first checks the URL/domain indicator directly. If DNS matching is enabled, the host is resolved with caching, timeout control, and a maximum lookup limit. Resolved IPs are then compared against exact IP and CIDR package entries. Findings keep the original host in the report and include the resolved IP/range in the matched rule text for analyst review.

DNS is also used as a secondary evidence layer. If a public-looking domain resolves to loopback, private, link-local, shared-address, multicast, documentation, or other reserved address space, BlackLink raises a lower-confidence `NetworkAbuse` finding. This is not treated as a threat-intelligence match by itself; it is a review signal for cases such as DNS rebinding, sinkholing, internal pivot links, or external links accidentally pointing at internal infrastructure.

Direct IP targets such as `http://1.1.1.1/` and `https://1.1.1.1/path` are checked as scan targets, not only as extracted page links. Public IP literals are reported as direct-IP URL risk, while private or loopback IP literals are not automatically flagged by the direct-IP heuristic.

Current DNS limits are intentional: the built-in resolver does not yet collect CNAME chains, MX/NS/SOA records, PTR/reverse DNS, TTL changes, or passive-DNS history. Those are useful enterprise extensions, but they require either a DNS-record resolver backend or authorized external intelligence APIs to avoid unstable behavior and noisy findings.

## China-Based Intelligence Sources

Domestic China-based providers such as ThreatBook/微步在线, QAX/奇安信, CNCERT-related sharing channels, and other enterprise intelligence platforms are normally authenticated API or portal products. They are not enabled as default no-key sources because hard-coding them would either fail for users without credentials or violate enterprise access controls. The recommended path is to import their indicators through custom analyst rules, package them into `.bltip`, or add a future enterprise-source adapter with configurable endpoint, token, and field mapping.
