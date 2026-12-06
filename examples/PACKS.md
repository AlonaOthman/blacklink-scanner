# BlackLink Detection Packs

Detection-as-Data: prefer declarative packs over new multi-stack peel code.

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Extract packs (`examples/extract-packs/`)

| Pack | Purpose |
|------|---------|
| multi-stack-ir-peels.json | Large enterprise multi-stack absolute-URL peels |
| web-compromise-sinks.json | Common web compromise carriers |
| cms-seo-inject-sinks.json | CMS/SEO injection carriers |
| supply-chain-script-sinks.json | Supply-chain / third-party script carriers |
| redirect-obfuscation-sinks.json | Redirect/obfuscation carriers (meta/JS/base/form/data-*) |
| websocket-worker-sinks.json | WebSocket/Worker/EventSource/sendBeacon/XHR/TURN peels |
| tracking-beacon-sinks.json | Tracking pixel/beacon/analytics carriers |
| mail-phish-sinks.json | Mail/phishing carriers (login forms, OAuth, click-track, unsub) |
| media-embed-sinks.json | Media/embed carriers (iframe/video/audio/source/poster/object) |
| remote-access-sinks.json | Remote-access / VPN / bastion / RDP gateway carriers |
| k8s-service-mesh-sinks.json | Kubernetes / service-mesh / ingress admin carriers |
| message-queue-sinks.json | Message-queue / broker admin UI carriers |
| secrets-manager-sinks.json | Vault / secrets-manager admin carriers |
| db-admin-sinks.json | Database admin / query UI carriers |
| demo-seo-sinks.json | Small demo for offline extract CLI |

Schema: `blacklink.extract-pack.v1` — capture group 1 = absolute URL.

## Heuristic packs (`examples/heuristic-packs/`)

| Pack | Purpose |
|------|---------|
| ir-url-indicators.json | Phishing lures, webshell paths, DDNS, bare IP, shorteners |
| malware-delivery-paths.json | Malware delivery path shapes |
| oa-erp-exposure.json | OA/ERP/admin exposure (Seeyon/Tongda/Yonyou/Fanwei, phpMyAdmin, Jenkins, k8s) |
| cloud-console-exposure.json | Cloud/console surfaces (AWS/Azure/GCP, Grafana, Nacos, VPN, MinIO) |
| dev-debug-exposure.json | Swagger/Actuator/GraphQL/phpinfo/.git/Kibana/RabbitMQ |
| ci-cd-registry-exposure.json | CI/CD + registry (GitLab, Harbor, Nexus, Artifactory, Sonar, ArgoCD) |
| secret-config-exposure.json | Secrets/config leaks (.env, id_rsa, wp-config, SQL dumps, AWS keys) |
| identity-sso-exposure.json | Identity/SSO (Keycloak, Authentik, Authelia, Casdoor/Dex, SAML, OIDC) |
| backup-storage-exposure.json | Backup/storage/NAS/object-store console exposure |
| observability-ui-exposure.json | Prometheus/Grafana/Kibana/Jaeger/Alertmanager UI exposure |
| mq-broker-exposure.json | RabbitMQ/Kafka/NATS/EMQX/ActiveMQ/Flower broker UI exposure |
| vault-secrets-exposure.json | Vault/OpenBao/Infisical/Doppler/cloud secrets-manager exposure |
| db-console-exposure.json | phpMyAdmin/Adminer/pgAdmin/Mongo/Redis/CloudBeaver UI exposure |
| demo-seo-keywords.json | Small demo SEO keywords |

Schema: `blacklink.heuristic-pack.v1` — contains / regex / host_suffix / host_exact.

## GUI pack catalog (v3)

Dashboard · Intel · Scan Advanced use a shared **pack catalog picker** (`src/gui/pages/pack_catalog.rs`):
combo selectors instead of unbounded button rows as pack count grows.

**Scenario presets** (one click, pairs extract + heuristic):

| Scenario | Extract | Heuristic |
|----------|---------|-----------|
| IR baseline | web-compromise-sinks | ir-url-indicators |
| Supply-chain/CI | supply-chain-script-sinks | ci-cd-registry-exposure |
| Cloud/redirect | redirect-obfuscation-sinks | cloud-console-exposure |
| Secrets/identity | mail-phish-sinks | secret-config-exposure |
| Media/debug | media-embed-sinks | dev-debug-exposure |
| Remote/backup | remote-access-sinks | backup-storage-exposure |
| K8s/observability | k8s-service-mesh-sinks | observability-ui-exposure |
| Message queue | message-queue-sinks | mq-broker-exposure |
| Secrets/vault | secrets-manager-sinks | vault-secrets-exposure |
| DB console | db-admin-sinks | db-console-exposure |

Dashboard and Intel both expose **Scenario launch** chips (shared helper) for the non-baseline playbooks; IR baseline remains the primary CTA.

## CLI / GUI

```text
scan --extract-pack examples/extract-packs/db-admin-sinks.json \
     --heuristic-pack examples/heuristic-packs/db-console-exposure.json \
     --i-am-authorized <URL>
```

SOC scenario fixture: `examples/fixtures/static/pack-soc-scenario-sinks.html` (DB/Vault/K8s/MQ packs).

## Offline gates

```powershell
cargo check --offline
cargo test --offline --lib contracts::
pwsh -File scripts/check-file-sizes.ps1
pwsh -File scripts/offline-pack-smoke.ps1
pwsh -File scripts/live-auth-matrix.ps1   # DryRun default
```

Focused extract-pack smoke (no network):

```powershell
pwsh -File scripts/offline-pack-smoke.ps1
# Faster without 1000+ rule multi-stack pack:
pwsh -File scripts/offline-pack-smoke.ps1 -SkipMultiStack
```

## Pipeline handoff (SARIF)

When packs are applied during scan, SARIF includes Detection-as-Data audit under:

- `runs[0].properties.packAudit` / `runs[0].invocations[0].properties.packAudit`
- `runs[0].properties.packFindingCount`
- per-result `properties.packRule` when evidence has `pack-rule` source tags

```powershell
blacklink-scanner scan <URL> --i-am-authorized `
  --extract-pack examples/extract-packs/web-compromise-sinks.json `
  --heuristic-pack examples/heuristic-packs/ir-url-indicators.json `
  --format sarif -o reports/out.sarif
```
