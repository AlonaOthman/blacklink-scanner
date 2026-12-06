# Detection Engineering Notes (BlackLink)

Living notes for raising multi-stack blacklink discovery to security-tool quality.
Aligned with common IR/scanner design patterns (pipeline stages, evidence-first findings,
detection-as-data, fixture-driven regression).

**Resources & latency (GUI F1 / `src/resource.rs`):** ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.

## Design principles (priority order)

1. **Core/Shell separation**  
   Crawl/Extract/Detect/Enrich/Report live in core. CLI and GUI are thin shells over the same
   `ScanService` + config/profile model. New detection knobs must ship on both shells.

2. **Pipeline stages with provenance**  
   `Target → Discover → Collect → Extract → Analyze → Enrich → Report → Action`  
   Every extracted URL keeps `source_tag` + `visible` so analysts can trust why it was found.

3. **Evidence-first findings**  
   Findings bind: page URL, source tag, visibility, matched rule, severity, confidence,
   explanations, optional redirect verification. Reports are views over the same model.

4. **Detection-as-data where possible**  
   Intel (`.bltip`), allowlists, profiles remain data-driven. Heuristics stay code but emit
   stable rule names for triage/baseline.

5. **Fixture-driven depth**  
   Offline HTML/JS fixtures for PHP/JSP/static injection beat live-only QA. Add a fixture
   whenever a real incident sample is sanitized.

6. **Safe defaults**  
   Rate limits, private-redirect blocking, authorization acknowledgement, robots policy.
   Aggressive crawl/render remains explicit.

## Blacklink discovery layers

| Layer | Goal | Status |
|------|------|--------|
| HTML attrs / meta / forms / events | Broad surface | Strong |
| Hidden UX (display:none, 0 font, offscreen, transparent) | SEO spam | Extended + ancestor inheritance |
| Comment + raw/escaped URLs | Injected dumps | Extended |
| JS string literals + redirects | SPA / inline | Strong |
| JS deobfuscation (fromCharCode/atob/hex/concat/write) | Obfuscated SEO/malware | Landed |
| PHP/JSP/ASP body dumps (`echo`/`print`/`base64_decode`) | Server inject | Landed |
| Same-site JS bundle follow | Wrong CT / `.js.php` | Existing |
| JSON / ld+json embedded scripts | CMS/SEO dumps | Landed (`json-embedded`) |
| Offline extract CLI | Air-gapped fixtures | Landed (`extract`) |
| Discovery metrics (robots/sitemap seeds) | Seed quality observability | Landed (`DiscoveryStats`) |
| Occurrence visibility in evidence | Analyst trust of hidden SEO links | Landed (GUI + HTML/terminal/IR) |
| Multipass entity/base64 peel | Nested obfuscation recovery | Landed (budgeted) |
| Percent-encoded absolute URLs | Comment/JS dump carriers | Landed (`percent-encoded`) |
| `data:text/html` iframe/src payloads | Nested HTML blacklinks | Landed (`data-html`) |
| `<noscript>` crawler fallbacks | Injector dual-path | Landed (`noscript`) |
| SVG / xlink:href carriers | Hidden SEO SVG spam | Landed (`svg-xlink`) |
| Placement triage filters (hidden/injection) | Analyst queue focus | Landed (CLI+GUI+SARIF) |
| CMS markers (googleoff/WP/Joomla/chr/rot13) | Compromised CMS footers | Landed (`cms-injection`) |
| Hybrid JSON/text-plain wrong CT pages | Misconfigured inject dumps | Landed (spider accept + extract) |
| Duty queue priority sort | Open+inject/hidden first | Landed (GUI+CLI findings) |
| Budgeted multipass JS peel | Nested atob/URI/reverse | Landed (≤4 passes, size caps) |
| Min-severity duty filter | Analyst queue focus | Landed (CLI+GUI) |
| Optional headless render + `js-rendered` provenance | DOM after JS; static vs dump-dom URL set diff | Landed (`--render-js`, metrics + retag) |
| Intel + DNS/CIDR + redirect verify | Confirmation | Existing |
| Placement heuristics (hidden external without intel) | Catch novel domains | Landed |
| Server redirects (header Location / wp_redirect / sendRedirect / Response.Redirect) | PHP/JSP/ASP IR dumps | Landed (`server-injection`) |
| JS network sinks (fetch/XHR/sendBeacon/WebSocket/Image.src) | Beacon / injector callbacks | Landed (obfuscation expand) |
| Golden-file extract matrix | Per-stack regression | Landed |
| PHP remote include / file_get_contents / curl_init / assert(base64) | Webshell C2 leftovers | Landed |
| CSS content:url / behavior:url | SEO CSS carriers | Landed |
| JS template literals + dynamic import | Modern injector syntax | Landed |
| ASP AddHeader/AppendHeader + JSTL c:redirect | Java/.NET IR dumps | Landed |
| Golden JSON specs (`examples/fixtures/golden/*.json`) | Declarative extract regression | Landed |
| DOM inject peels (href/src/setAttribute/innerHTML/insertAdjacentHTML) | Runtime SEO injectors | Landed |
| Exact-URL golden assertions (`must_contain_urls`) | Stronger extract regression | Landed |
| Composite IR fixture (`php/ir-composite.html`) | Multi-carrier sanitized page | Landed |
| ES importmap + modulepreload | Static SPA package/preload hijack | Landed (importmap / modulepreload) |
| DOM createElement link/a/iframe + document.write | Modern SEO injector shells | Landed (#86 NET_SINKS) |
| Extra cloak (inset(100%)/scale3d/webkit-fill/opacity .001) | Hidden placement depth | Landed (#86) |
| Double-escaped / spaced HTML entities (`&amp;#…`) | Nested SEO entity blacklinks | Landed (#87) |
| Localized evidence chips (CLI/GUI/report) | Provenance readability parity | Landed (#87) |
| Evidence timeline source_tag localization | CLI/GUI/report IR readability | Landed (#88) |
| PHP multi-carrier composite corpus depth | Offline IR fixture quality | Landed (#88 composite+hybrid golden) |
| Python aiohttp ClientSession peels | Multi-lang webshell remote I/O | Landed (wired #85) |

| SPA webpack/Vite/Next publicPath + remote chunks | Compromised SPA static | Landed (`js-chunk`) |
| WP webshell / SEO leftovers (file_put_contents, wp_remote_*, shell curl/wget, create_function, update_option) | Compromised WP / webshell IR dumps | Landed |
| Java URL + RestTemplate string carriers | JSP/Spring remote pull leftovers | Landed |
| Classic ASP WinHTTP / MSXML `.Open` | Classic ASP remote pull leftovers | Landed |
| PHP stream/Soap/Laravel Http/Guzzle/curl_setopt_array | Webshell HTTP client leftovers | Landed |
| ASP.NET WebClient / WebRequest / HttpClient async | .NET remote pull leftovers | Landed |
| Java Apache HttpGet/Post + URI.create + fluent Request | Java remote pull leftovers | Landed |
| WP Requests:: / SplFileObject remote open | Compromised WP remote I/O dumps | Landed |
| PowerShell Invoke-WebRequest / BitsTransfer dumps | ASPX/hosted PS download leftovers | Landed |
| Evidence snippet on occurrences (CLI/GUI/SARIF) | Analyst provenance density | Landed |
| Offline extract `--source-tag` filter | Air-gapped triage parity with case/GUI | Landed |
| External `<base href>` hijack (`base-hijack`) | SEO/malware relative URL rewrite | Landed |
| Apache/nginx RewriteRule/Redirect/return dumps | Server redirect leftovers | Landed |
| Joomla JUri/JHttp/JFactory::getURI | CMS remote HTTP dumps | Landed |
| Findings keyboard C/Y IOC copy | Analyst workspace speed (CLI iocs parity) | Landed |
| Cloaking micro-box / zero iframe / filter:opacity / visibility:collapse | Blackhat SEO hide depth | Landed |
| Drupal `httpClient()->get|request` leftovers | Compromised Drupal remote I/O | Landed |
| Findings D/U copy selected domain/URL | Analyst workspace speed (CLI domains/urls parity) | Landed |
| SPA History/router absolute sinks (`spa-router`) | Compromised SPA client redirects | Landed |
| `rel=alternate` / `amphtml` SEO carriers | hreflang/AMP/RSS hijack surface | Landed |
| Findings duty strip (open/hidden/inject counts) | Analyst queue situational awareness | Landed |
| i18n key table seed (`src/i18n.rs`) | Phase 2 string externalization start | Landed |
| Meta robots/googlebot URL dumps (`robots-meta`) | SEO directive pollution / IR leftovers | Landed |
| Declarative extract-pack v1 (`--extract-pack`) | Detection-as-data offline peels | Landed |
| Live scan/batch/GUI extract-pack + policy_audit | Crawl-time pack peels parity with offline extract | Landed |
| Service Worker / Worker / importScripts (`sw-worker`) | Persistent SEO malware loaders | Landed |
| Multi-lang remote I/O dumps (Py/Go/Node/Ruby) | Webshell C2 leftovers beyond PHP/Java | Landed |
| JSON-LD image/thumbnail/contentUrl keys | Schema SEO hijack surface | Landed |
| Bare CSS `@import` outside style blocks | IR dump / mis-rendered CSS peels | Landed |
| Golden `must_source_tags_all` | Stronger provenance regression | Landed |
| Robots/sitemap seed quality score + blocked/offsite counters | Seed expansion observability for IR reproducibility | Landed |
| Evidence density (tag mix / pages / hidden-inject counts) | Analyst provenance situational awareness | Landed |
| Sanitized IR corpus (`ir-seo-campaign` / `ir-webshell-stack` / `ir-obfuscated-loader`) | Multi-carrier real-world-style regression | Landed |
| Findings duty C/H severity counts | Analyst queue risk density | Landed |


| Named heuristic modules (master + enable/disable + policy_audit) | Selective IR tuning / plugin boundary | Landed (`heuristics.rs`, CLI/GUI parity) |

| Magento / Shopify / ThinkPHP / PrestaShop / OpenCart server peels | E-commerce CMS IR leftovers | Landed (`ir-magento/shopify/thinkphp-ecommerce` fixtures) |

| Declarative heuristic-pack v1 (`--heuristic-pack`) | Detection-as-data URL heuristics | Landed (`heuristic_pack.rs`) |
| Spring/Java mall peels + deep static SEO corpus | Multi-stack IR depth | Landed (ir-spring-mall, ir-seo-deep-carriers) |
| Local loopback API (pi) | Phase 5 internal automation shell | Landed (src/api.rs) |
| Heuristic-pack HMAC (`data heuristic-pack sign/verify`) | Supply-chain integrity for detection-as-data | Landed |

| CN CMS (Discuz/Dede/PHPCMS) webshell remote I/O | Multi-stack IR depth | Landed |

| PHP strrev / php://filter / implode join + Java Runtime/Jsoup + static location.href/window.open | Multi-stack blacklink IR depth | Landed (#69) |

| Declarative multi-stack extract-pack (`multi-stack-ir-peels.json`) | Enterprise detection-as-data handoff for PHP/Java/.NET/static peels | Landed (#70) |

| Extract-pack discoverability + path resolve (
eatures/GUI/CLI) | Operator findability + enterprise handoff ergonomics | Landed (#71) |

| GUI non-blocking Local API health/monitor tick | Enterprise desktop fluidity (no UI-thread TCP/scan) | Landed (#72) |

| Entity / array_map / WebClient / URLClassLoader peels | Multi-stack blacklink IR depth beyond #69 | Landed (#73) |

| Secure SDLC + `resource.rs` + take_results recycle | Enterprise footprint / modular maintainability | Landed (#74) |

| Modular `text_re_cache` split from `parser/text.rs` | Maintainability (large-file policy) | Landed (#75) |
| PHP pack C*/H* + chr(0xHH) + convert_uudecode | Multi-stack webshell/SEO rebuild depth | Landed (#76) |
| Java Base64.getDecoder / DatatypeConverter peels | JSP/Spring dump recovery | Landed (#76) |
| Extract input/link hard caps + peel match budget | Enterprise RSS on extract path | Landed (#76) |
| SERVER_INJECT prefilter without bare http(s) always-hit | Enterprise scale clean-page skip | Landed (#77) |
| PHP sprintf/vsprintf + \xHH + chunk_split peels | Multi-stack rebuild depth | Landed (#77) |
| Java StringBuilder/StringBuffer append peels | JSP dump recovery | Landed (#77) |
| reclaim_string on entity-decoded inject body | Stronger recycle mid-extract | Landed (#77) |
| Modular `text_server.rs` server/CMS peels split | Maintainability large-file policy | Landed (#78) |
| CMS platform peels (Shopify/Magento/ThinkPHP/Presta/Woo) | Multi-stack CMS IR corpus depth | Landed (#78) |
| Multi-lang remote I/O peels + prefilter (Py/Node/Go/Ruby/Laravel) | Webshell C2 leftovers beyond PHP/Java | Landed (#79) |
| MAX_SERVER_INJECT_CAPTURES_PER_PAGE inject matrix cap | Enterprise RSS on inject-heavy dumps | Landed (#79) |
| Zero-width URL steganography strip + peel | Static SEO scanner-evasion recovery | Landed (#80) |
| Modern CSS cloak (content-visibility / blend / sr-only) | Hidden placement evidence quality | Landed (#80) |

| Template engines (Thymeleaf/Vue/Angular/Twig/Blade/FreeMarker/Velocity/JSTL) + AMP tags | Multi-stack IR template/SPA bind leftovers | Landed (#82) |

| HTML5 template nested SEO spam + EventSource beacons | Deferred inject / SSE C2 leftovers | Landed (#83) |

| ASP.NET Server.Transfer/Html.Raw/ScriptManager/ResolveUrl peels | .NET IR dump blacklink leftovers | Landed (#84) |
| Double-escaped/spaced HTML entity URL peels + localized chips | SEO entity evasion + analyst UX | Landed (#87) |
| Evidence timeline source_tag localization + PHP multi-carrier composite | IR composite depth + zh timeline | Landed (#88) |
| Java/JSP multi-carrier IR composite (Spring/JSP/JSTL + client injectors) | Parity with PHP composite for Java stack IR dumps | Landed (#89) |
| ASP.NET multi-carrier IR composite (WebClient/HttpClient/WinHTTP/PS + client injectors) | Parity with PHP/Java composite for .NET stack IR dumps | Landed (#90) |
| Static multi-carrier IR composite + shared timeline preview density | Static stack IR depth + CLI/GUI/report UX parity | Landed (#91) |

## Next detection slices (ordered)




11. ~~Case pack `.blcase` import/export (platformization)~~ (Landed: blacklink.case-pack.v1 + CLI/GUI)
12. ~~Further CMS IR corpus (Magento/Shopify/ThinkPHP sanitized)~~ (Landed deeper #78 platform peels; keep expanding samples)
13. ~~External heuristic pack loading (signed JSON) on top of named module boundary~~ (Landed: heuristic-pack.v1 + optional HMAC (payload_sha256 + hmac-sha256))

1. ~~HTML entity / nested base64 multi-pass budget with size caps~~ (Landed multipass expand)
2. ~~JSON/HTML hybrid and `text/plain` dynamic pages seed quality~~ (Landed: URL-rich accept path)
3. ~~Sitemap/robots seed expansion quality metrics in report~~ (Landed: DiscoveryStats score + blocked/offsite/locs)
4. ~~Optional deeper JS render budget + DOM snapshot extract parity CLI/GUI~~ (Landed: `js-rendered` retag + render metrics)
5. ~~Corpus of sanitized real incident fixtures under `examples/fixtures/`~~ (seed fixtures landed; expand with real IR samples)
6. ~~Golden-file extract tests per stack (php/jsp/static/asp)~~ (Landed: `golden_extract_matrix_per_stack` + expanded multi-stack fixtures)
7. ~~Parent-style visibility inheritance for nested hide containers~~ (Landed: `check_element_visibility`)
8. ~~Expand real IR sanitized corpus beyond synthetic fixtures~~ (Landed further: ir-seo-campaign / ir-webshell-stack / ir-obfuscated-loader; continue expanding)
9. ~~True gzip inflate after base64 for gzinflate/gzuncompress payloads~~ (Landed: flate2 peels + size/path guards)
10. ~~SPA framework router hooks / webpack chunk URL recovery~~ (Landed: `js-chunk` publicPath/chunk/System/Next/Vite peels + fixtures)

## CLI/GUI parity rule

Any user-facing detection behavior (heuristic on/off, private redirect, render-js, depth,
profiles) must be controllable from CLI and visible/toggleable in GUI advanced scan settings.
No GUI-only or CLI-only detection path.

## Non-goals

- Exploit payload generation
- Full browser fingerprint emulation as default
- Claiming 100% blackhat SEO coverage


