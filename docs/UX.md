## App shell SRP split (v3 #2128)

- `app.rs`: workspace types + thin update orchestration.
- `app_init.rs`: cold-start construction / prefs / rule bootstrap.
- `app_update.rs`: background `ScanUpdate` drain + live repaint policy.
- GUI file-size WARN cleared under `src/gui/**` (maintainability over empty residual reaffirm).

## History/Settings SRP split (v3 #2127)

- History: `history.rs` orchestrates; `history_list.rs` KPI+rows; `history_active.rs` ③ handoff/notes.
- Settings: `settings.rs` daily path; `settings_advanced.rs` Safety/Profile/Local API/Monitor under More.
- File-size WARN cleared for those surfaces; platform quality over empty residual reaffirm.

# UX Guide — BlackLink Analyst Workspace

> Living guide. See also `docs/REDESIGN-v3.md` for the v3 product plan.

## Principles

1. **Keyboard-first** — nav `1–7`, help `F1`, log `L`, findings triage `F/B/S/O`, queue `N/J` `P/K`.
2. **One-screen decisions** — Dashboard answers “what now?” in ~30s (posture + KPI + priority queue + next actions).
3. **Evidence-first findings** — left queue, right evidence; progressive disclosure for timelines.
4. **Calm SOC palette** — dark theme, severity semantics, no playful chrome.
5. **CLI parity** — every major GUI action has a CLI twin (hints on Dashboard / empty states).
6. **Fixed shell geometry** — design canvas (1180×760); nav/status/log widths stable; optional design zoom.
7. **Resource-aware chrome** — F1 / Settings / free-evidence surface `src/resource.rs` policy: ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 · progress every ~8 · free evidence memory · compact layout lowers draw load.





## Inventory full-console calm (v3 #170)

- **Inventory (full):** same thin search + ② Findings toolbar as simple; decision-only host KPIs; bulk allow/export always under **More (allow · ③ export)**; short empty onboarding.

## Dashboard/Settings full-console calm (v3 #169)

- **Dashboard (full):** non-zero/decision KPIs only; continuous monitor collapsed unless jobs exist; packs + pipeline under **More (packs · scan pipeline)**; short empty onboarding.
- **Settings (full):** Daily path recovery CTAs always; density/zoom under fold; safety/profile/API/monitor always under **More settings (optional)** (same progressive disclosure as guided simple).

## History/Intel full-console calm (v3 #168)

- **History (full):** shorter header; CLI under **CLI parity (optional)**; empty state three lines; `.blcase` import collapsed.
- **Intel (full):** same optional skip strip as simple; KPI chips only when decision-relevant; monitor handoff collapsed; short helpers.

## Full-console calm (v3 #167)

- Full mode still exposes SOC density, but primary chrome is quieter:
  - Scan: rule-library / allowlist / language under **More tools (rules / allowlist)** (collapsed).
  - Sidebar: language + log under **Display** (collapsed; `L` still works).
  - Findings empty: three short path lines (long CLI map lives in F1).
  - F1 full title **Full console · shortcuts** with a short daily loop + key map.
- Guided simple remains the default first-run path.

## Live hand-feel checklist (v3 #163)

- Operator walkthrough lives in `docs/GUI-HANDFEEL-CHECKLIST.md` (guided simple ①②③).
- Simple empty states on Findings / Scan / Dashboard stay one-path, one CTA.
- Full-console helpers remain denser; use Settings to leave Guided simple.

## Hand-feel code audit (v3 #171)

- Checklist `docs/GUI-HANDFEEL-CHECKLIST.md` marked **code-audited** against `src/gui/**` (2026-07-21).
- All guided-simple and full-console calm items verified in code; live desktop walkthrough remains optional.
- Default cold start remains Guided simple + quiet log panel + post-scan jump to Findings.

## Progressive unlock (v3 #172)

- Guided simple cold start emphasizes Home · ① Scan · ② Findings only.
- **More tools** always lists Settings; Hosts / Rules / History unlock after first report, scan-in-progress, active case, or history rows.
- Status-bar ②③ stay muted until unlock; keys 4–6 tip-and-stay; Settings (7 / Ctrl+,) always open.



## Scan step-rail (v3 #173)

- Guided Scan cold start shows a live **1 Auth → 2 URL → 3 Scan** rail above the form.
- Checking authorization moves focus to the URL field and accents an empty URL box.
- First unlock of Hosts/Rules/History posts a one-shot status/log via `maybe_note_guided_unlock()`.



## Findings triage progress (v3 #174)

- Guided Findings shows **Progress done/total · open N** with a bar while open items remain.
- Sticky F/B/S bar includes remaining open count; each triage updates the status bar with remaining work or ③ Export handoff when clear.



## Scan live-progress calm (v3 #175)

- Guided simple hides peel-budget pipeline pills during scan.
- Live progress card shows stage, elapsed, pages/links/queue, optional hits, current URL, and stop hint.
- Sidebar scanning micro-line: `Scanning · pN · qN`.



## Export open-in-folder (v3 #176)

- After ③ SARIF export, guided handoff shows **Copy path** and **Open folder**.
- Open folder reveals the file in Explorer / Finder / xdg-open parent dir.



## Scan failure recovery (v3 #177)

- Empty/invalid URL or missing authorization surfaces a guided recovery card (not only a log line).
- Worker scan failures return to Scan with **Retry scan** / **Edit URL** / **Dismiss**.



## Clean-scan findings (v3 #178)

- When a report exists with **zero findings**, guided Findings shows a calm **① Clean** card.
- Primary actions: **③ Export SARIF record**, **① Scan next**, History — not the empty-queue onboarding.



## Clean-scan auto-jump (v3 #179)

- With post-scan jump enabled, a **clean** report opens Findings clean completion card (not stuck on Scan only).
- Home wording distinguishes **clean** vs **triaged-clear**; Export SARIF record is the primary ③ for clean.



## Welcome language (v3 #180)

- First-run welcome includes **中文 / English** before ① Start Scan; preference persists in `gui-prefs.json`.
- Post-scan jump pref copy includes clean-scan completion (not only open findings).



## Findings handoff + Advanced intro folds (v3 #249)

- Findings clean/export-fail tips start collapsed; primary export CTAs stay strong.
- Scan Advanced intro notes collapsed; topic cards remain default closed.
- Evidence density/timeline CLI notes + Settings log shortcuts under optional folds.

## Intel/pack/scan CLI tip folds (v3 #248)

- Intel overview long CLI maps under **CLI parity (optional)** (Update rules stays strong).
- Pack catalog + Scan readiness scenario CLI tips start collapsed.
- Findings full export/bulk notes nested under optional folds inside their topics.

## Findings/Inventory/History tip folds (v3 #247)

- Full Findings: keyboard maps live under **Keyboard tips (optional)**; empty state leads with Select first open.

- Full Inventory: allow/export notes start collapsed; **Export JSON** stays sole strong.

- History compare: short purpose always; CLI parity collapsed.

## History handoff SARIF-first calm (v3 #246)

- Full History active handoff leads with **③ Export SARIF** (formats under **···**).
- Case pack path tools + long CLI/API copy start collapsed; Import remains under **···** inside the pack fold.

## Findings filters / Settings Safety collapse (v3 #245)

- Full Findings filter topics: **Status & placement** also default collapsed; CLI filter notes optional.
- Settings **Safety defaults** nested under More starts collapsed (expand when changing private-redirect policy).

## Intel pack secondary calm (v3 #244)

- Full Intel packs: **Dashboard apply** / **Fill SEO demo** under **···** (no peer small-button wall).
- Scenario CLI + supply-chain tips start collapsed under **Scenario CLI tips (optional)**.

## History pack / Intel pop-out calm (v3 #243)

- Full History case pack: **Export .blcase** sole strong; Import under **···**.
- Intel package tab: **Update rules** sole strong; Pop out under **···** (full only).

## Log panel full parity (v3 #242)

- Full **Analyst log** no longer shows peer Copy/Clear small buttons.
- Simple and full share one quiet chrome: title · count · **···** tools; faint L-close helper.
- Empty-state copy still points at ① Scan / intel actions.

## Log panel quieting (v3 #181)

- Guided simple log ring is shorter (~120 lines) with **Copy** recent lines for handoff.
- Empty log copy points back to ① Scan; L / Settings still toggles the panel.



## Cold-start Scan single-step focus (v3 #182)

- On guided simple **first open** (no report, not scanning, no error/nudge), the Scan card shows **only the current step**.
- **1 Auth**: checkbox + accent; URL/Scan controls and More options stay hidden with a short next-step hint.
- **2 URL**: compact authorized row (Change to revoke); paste URL; Scan button available.
- **3 Scan**: full path restored; **More options** reappears collapsed.
- After any scan work / error recovery / post-scan nudge, the full guided card returns so operators are not blocked.


## First-open chrome quieting (v3 #183)

- Before the first scan/case unlock, guided simple chrome collapses to a single next action.
- Sidebar: only **① Start Scan** is primary; Home/Findings stay out of the way; **Settings & more** holds Settings (and locked secondary tools).
- Status bar path: **① Scan now** is strong + clickable; ②③ remain as a faint map (not competing click targets).
- Status message names the Scan recipe (`authorize → paste URL → Scan`) instead of generic Ready.


## Home/Findings empty-state quieting (v3 #184)

- Cold **Home** (no report, no history): one recipe line + one **① Go to Scan** button; F1/History stay hidden until history exists.
- Helper copy says ②/③ appear after a scan (not a full loop lecture on first open).
- Cold **Findings** empty: header **Finish ① Scan first**; empty card primary is only **① Go to Scan** (auth focus); History/Intel secondary rows stay hidden until there is a case or history.


## Settings cold-path quieting (v3 #185)

- Cold simple Settings is recovery, not a second console: subtitle **① Scan first**.
- Daily path card shows only **① Go to Scan** until unlock; ②/③ recovery returns after first work.
- **More settings** stays collapsed and is labeled **after first scan** while cold (safety/API/monitor).


## History/Hosts cold empty quieting (v3 #186)

- Cold **History** (no cases, no report): header **Finish ① Scan first**; empty card primary only **① Go to Scan**; no refresh/count, no import/.blcase, no monitor Settings chrome.
- Cold **Hosts** empty: same single CTA; History secondary appears only after cases exist.
- After the first scan/case, full History library + import fold and Hosts secondary tools return.


## Intel cold optional quieting (v3 #187)

- Cold simple **Rules & lists** (no report): not a second control panel — subtitle **Optional · finish ① Scan first**.
- Skip strip shows only **① Go to Scan**; ②/Packs shortcuts wait until after a scan.
- Primary card **Now · ① Scan** states rules are optional; full tabs live under **Rule tools (optional · advanced)** collapsed by default.


## Cold-open hand-feel re-audit (v3 #188)

- Re-verified progressive disclosure across shell / Scan / Home / Findings / Settings / History / Hosts / Rules (#182–#187).
- Welcome adds one muted line: **Now only ①** (authorize → URL → Scan) so the loop map does not look like three immediate tasks.
- After welcome dismiss, status bar carries the same Scan recipe.
- Settings cold Appearance keeps the guided-simple toggle primary; jump-after-scan + log panel live under **More appearance**.


## Empty peel-gate close (v3 #189)

- Specialized peel prefilter no longer always-invokes peels that only used `html.contains` early returns.
- Generator harvests those needles (normalized for lowercase page view), so clean marketing pages skip entity/hex peels too.
- Detection unchanged: peels still re-apply full internal gates when invoked.


## SERVER_INJECT matrix prefilter (v3 #190)

- SERVER_INJECT hot path folds the entity-decoded body once (`decoded_low`) and gates patterns with lowercase-only tokens.
- No change to analyst-facing ①②③ daily loop; latency/RSS improvement under the hood.
- Host FP gate refined so real multi-label DNS like `json.bad.example` is not dropped as JS `json.*` noise.


## SERVER_INJECT apply-mask (v3 #191)

- Matrix pattern prefilter no longer clones the full entity-decoded page for lowercase gating.
- Analyst ①②③ path unchanged; lower peak RSS on inject-heavy IR pages.


## Pure cold Scan chrome (v3 #192)

- First-open guided simple Scan never shows **More options** (depth/packs/expert) until after the first scan or error.
- Step rail remains 1 Auth → 2 URL → 3 Scan only — answers “界面东西太多、不知道怎么用”.
- Full console still available by turning off Guided simple in Settings.


## Scan console module split (v3 #193)

- Input panel (cold ① auth→URL→Scan) lives in `scan_input.rs`; results/recovery in `scan.rs`.
- No analyst-facing change — pure maintainability / filesize hygiene under ENGINEERING-HYGIENE.


## History module split (v3 #194)

- Case open/list helpers live in `history_cases.rs`; History page UI stays in `history.rs`.
- No analyst-facing change — clears the last GUI page filesize WARN under ENGINEERING-HYGIENE.


## Findings ③ export success calm (v3 #195)

- After SARIF export in guided simple, show **one primary next step** (① Scan next) plus Open folder.
- Copy path / re-export / History stay under a collapsed **More (path)** fold — no button wall.
- During open triage, the queue no longer repeats a “N in left queue” line under the Open/All strip.


## Inventory Hosts calm (v3 #196)

- Hosts page case strip is provenance-only in guided simple (no second ②/③ row above the list).
- **② Open Findings** appears on the toolbar only when open hosts remain.
- Bulk export prefers one strong ③ JSON action; CSV stays secondary.


## Home / Settings daily-path calm (v3 #197)

- Home ③ exported uses the same calm success row as Findings (① next + Open folder; path under More).
- Settings Daily path shows only the **relevant** next step (② when open work, ③ when ready to export).
- Home / F1 / re-show welcome stay under a collapsed **More links** fold after first unlock.


## History / Intel calm (v3 #198)

- History ③ handoff success uses the shared calm export row; pre-export shows ② or ③ by remaining open work.
- History simple pipeline keeps one strong SARIF export; other formats stay under a fold.
- Intel guided simple always keeps rule tools collapsed until the operator expands them (not a second daily console).


## Scan strip / status residual (v3 #199)

- After ③ export success in guided simple, the status-bar **Open** pill hides (①→②→③ already shows **Exported**).
- Scan simple case strip reuses the shared export-success row (① next + Open folder; path under More).
- Clean-scan Scan strip stays on ①/③ language; History sits under a collapsed **More (history)** fold.


## Findings / Home History fold (v3 #200)

- Findings clean and open=0 handoff rows keep only ③/① on the primary line; History sits under **More (history)**.
- Home after first case folds F1/History under **More (help · history)** so ① remains the sole primary CTA.
- Home open=0 export handoff also folds History — same recovery pattern as Scan strip (#199).


## Post-scan nudge single primary (v3 #201)

- After scan in guided simple, the completion banner exposes **one strong CTA**:
  - open work → **② Open Findings** (③ Export is small)
  - triaged open=0 → **③ Export SARIF** (② review is small)
  - clean → **② Open completion** (③ Export is small)
- Avoids the “② and ③ both scream at once” wall that confuses first-time operators.


## Findings simple triage fold (v3 #202)

- On guided simple Findings, the sticky triage bar shows only **F / B / S** as primary actions.
- Reopen and copy domain/URL stay under a collapsed **More (reopen · copy)** fold (keys O/D/U still work).
- Reduces “too many buttons while triaging” density after first open.


## Findings / Inventory empty History fold (v3 #203)

- On guided simple empty Findings or Hosts (after at least one case exists), **Open History** sits under **More (history)**.
- Pure cold empty still shows only **① Go to Scan** (no secondary chrome).
- Keeps recovery available without competing with the daily ① primary CTA.


## Monitor handoff / scan error calm (v3 #204)

- Intel guided simple monitor handoff: one strong **Open continuous monitoring**; Dashboard/History under More.
- Settings simple monitor: one strong **Go to Scan (auth)**; History handoff under More.
- Scan failure recovery: **Retry** is the only strong action; Edit URL and Dismiss stay small.


## Hosts allow + monitor posture calm (v3 #205)

- Guided simple Hosts rows prioritize **② View findings**; per-host Allow sits under **More (allow)**.
- Full-console Dashboard monitor posture uses one strong CTA (authorize or manage); refresh/tick/History stay under More.


## Scan profile fold + cold help + export-ready pill (v3 #216)

- Scan simple More options: current profile label only; change profile under a nested fold.
- Cold guided simple sidebar hides **?** until first work (F1 still available).
- Status open pill at open=0 reads **Export ready** / 可导出 instead of a longer Open 0 phrase.


## History export ② fold + filter Clear + auth Change (v3 #215)

- History simple after successful export: ② Open findings sits under **More** (① Scan next stays primary via shared success row).
- Findings search Clear appears only when search text is non-empty.
- Scan simple authorized: Change auth under **More**; quiet authorized label on the primary line.
- Settings simple monitor **Add job** is size-15 primary.


## Intel skip + monitor auth + welcome More (v3 #214)

- Intel unlocked simple strip: only **① Go to Scan** is strong; Findings/Packs under **More**.
- Settings monitor: strong auth CTA only when unauthorized; authorized simple stays pill-only.
- Welcome: only **① Start Scan** is strong; Full console / Skip under **More**.


## Scan failure More + History open + profile fold (v3 #213)

- Scan failure recovery: only **Retry** is strong; Edit URL / Dismiss under **More**.
- History simple: Open is size-15 when the case still has open findings.
- Settings simple profile: current label visible; switcher under **More (change profile)**.
- Hosts Clear appears only when search or Suspicious-only is active.


## Post-scan nudge More + Scan rail / FBS / API (v3 #212)

- Post-scan nudge: one strong next step; secondary export/review and Dismiss under **More**.
- Scan step rail only bolds the current step; Scan button is size-15 primary.
- Findings simple F/B/S buttons are size-15.
- Settings simple local API: **Start** is primary; Probe health under **More**.


## Scan strip clean primary + status/log chrome (v3 #211)

- Scan simple clean strip: strong **① Scan next**; ③ export and History under **More**.
- Status-bar ①→②→③ path: only the active step is strong.
- Log side panel (simple + full): Copy/Clear under **···** only; count stays visible (v3 #211/#219/#242).


## Home open path + History handoff pack fold (v3 #210)

- Home while open>0: only **② Open Findings** is strong; **① Scan again** sits under **More (rescan)**.
- History guided-simple handoff exports: **③ Export SARIF** first; other formats under More; path/.blcase under **More (case pack)**.
- Empty-state primary buttons are strong (cold Findings/History/Hosts).
- Inventory simple bulk: **③ Export JSON** only; CSV under **More (CSV)**.


## Findings/Home/History ③ handoff single primary (v3 #209)

- Guided simple Findings clean / open=0 / export-failed cards: only **③ Export/Retry** is strong; rescan + History sit under **More**.
- Home clean/export-ready and export-failed: only **③** is strong; ①/②/History under More.
- History active handoff: one strong CTA (open→② else ③); the alternate action is folded.
- Intel packs simple: **Go to Scan** only; Open Findings under More options.


## Export success + Intel/Hosts residual (v3 #208)

- Guided simple ③ export success: only **① Scan next** is strong; Open folder / Copy path sit under **More (folder · path)**.
- Intel cold optional: skip strip no longer duplicates strong ① (the Now card owns it).
- Hosts simple: toolbar no longer adds a second strong ②; per-row **② View findings** is enough.


## Settings daily-path single primary + History refresh (v3 #207)

- Guided simple Settings Daily path keeps **one** strong CTA by state (open→②, export-ready→③, else ①); the alternate ① is small when ②/③ lead.
- Guided simple History list shows count/active only; **Refresh** sits under **More (refresh)**.
- Home KPI History is informational (count only); open History via path-card **More**.



## Settings monitor ops + History delete (v3 #206)

- Guided simple Settings monitor: **Add job** is the strong action; refresh/tick sit under **More (refresh · tick)**.
- Guided simple History list: **Delete** is folded under **More (delete)** so Open remains the only obvious row action.

## Inventory simple hosts (v3 #162)

- Simple Hosts page: thin search toolbar + **② Open Findings**.
- Bulk allow / **③ export** stay under **More**; empty state points to **① Scan**.
- Zero external/open host KPIs stay quiet; red-border tip only when open hosts exist.


## F1 / nav re-parity (v3 #161)

- Simple **F1** is a short ①②③ daily map (not a second SOC manual).
- Sidebar brand reads **① → ② → ③**; `?` opens Daily path / shortcuts.
- README / CONTRIBUTING / `help_zh/gui.txt` match non-zero Home KPIs and optional More tools.


## Intel simple optional page (v3 #160)

- Rules & lists is explicitly optional: thin **① Go to Scan** strip at top.
- Zero-value KPI chips stay hidden; stale/custom only when they matter.
- No second ① CTA inside ops; scenario packs remain optional progressive disclosure.


## History simple list (v3 #159)

- Simple History is a record list: refresh + **Open** (② when open>0).
- Empty state points only to **① Scan**; import pack stays folded.
- Monitor filters appear only when monitor-origin cases exist.
- ③ handoff stays on the active case card; advanced exports under note fold.


## Status-bar simple density (v3 #158)

- Status map stays **①→②→③**; Open pill appears when there is work or a finished report.
- API / Mon chips appear only after the operator starts them (no idle placeholders).
- Hover tips stay short so the strip remains a recovery map, not a second help page.


## Welcome + Settings simple (v3 #157)

- First-run welcome is one path line + **① Start Scan** (Full console / Skip secondary).
- Simple Settings Daily path is jump CTAs only; no long sidebar/status essays.
- Safety / profile / API / monitor stay under **More settings (optional)**.


## Scan result post-nudge (v3 #156)

- After scan in simple mode, **one** next-step card owns the page (② Findings or ③ Export).
- Heading / case strip / summary / clean banner stay hidden while the nudge is open.
- Suspicious preview is optional and closed by default under the nudge; dismiss restores details.


## Home simple first-run (v3 #155)

- Simple Home has no separate posture strip; the **What to do now** card is the map.
- KPI chips appear only for non-zero Open / High+ or when History has cases.
- First-run copy is one sentence + primary **① Go to Scan**; status-bar ①②③ remains recovery.


## Case-context simple Findings (v3 #154)

- On **② Findings**, simple case strip is provenance-only (case / monitor).
- No second open-count pill and no competing export CTA during triage.
- **③ Export** remains on the page handoff (#148); Scan still shows ②/③ next steps.


## Findings simple active triage (v3 #153)

- Active triage strip: **Open / All** only; search and SOC filters under **More filters**.
- Decision bar prioritizes **F / B / S**; reopen and copy stay secondary.
- Summary keeps domain + severity/status + recommendation; rule/threat-type stay full-mode.
- open=0 path from #148 unchanged: **③ Export** primary, list optional.


## Scan simple More-options (v3 #152)

- Simple Scan **More options** is optional: profile chips + depth + one **Load IR packs** action.
- Full readiness / scenario catalog / concurrency / advanced stays under nested **Expert options**.
- Daily path stays three controls: authorize → URL → Scan; fold stays closed by default.


## Residual simple CTAs (v3 #151)

- Empty Findings / History / Inventory primary CTAs use **① Go to New Scan**.
- Status-bar open pill + Settings post-scan jump speak **② Findings** / **③ Export**.
- Scan simple preview overflow points to **② Findings** (full list).
- Full-mode denser labels (`打开发现队列`) stay on analyst console only.


## Onboarding wording (v3 #141)

- Prefer **daily path ① Scan → ② Findings → ③ Export** over generic “three steps”.
- Welcome / Dashboard empty / Scan helpers / Settings re-show welcome all use that map.
- Scan substeps (auth → URL → start) remain the internals of ① only.

## Intel simple skip (v3 #140)

- **Rules & lists (simple):** not on the critical daily path — card says skip to ① Scan; CTAs ① / ②; helper matches status bar ①→②→③.
- Packs/allowlist remain optional progressive disclosure for analysts.

## History / Inventory ①②③ (v3 #139)

- **History (simple):** empty state and header use the same daily path as the status bar — finish ① Scan first; Open jumps to ② Findings triage; ③ Export lives in the handoff fold after open=0.
- **Inventory (simple):** empty state points back to ① Scan (or History); suspicious hosts route to ② F/B/S before allowlist; ③ Export stays on the export handoff surface.
- Analyst (non-simple) CLI maps are unchanged.

## Surfaces

| Page | Key | Primary job |
|------|-----|-------------|
| Dashboard | 1 | Posture, priority open findings, pipeline, next actions |
| Scan | 2 | Authorized scan with profile |
| Findings | 3 | Dense queue cards + sticky triage + evidence timeline |
| Inventory | 4 | Risk-bordered host cards + bulk allowlist / export |
| Intel | 5 | KPI posture + package/custom/allow tabs |
| History | 6 | Active-case cards + compare / export-pack parity |
| Settings | 7 | Density, safety defaults, language, API/monitor |

## Inventory simple quieting (v3 #150)

- Inventory is a secondary surface: red-border hosts jump to **② Findings** first.
- Allowlist / inventory file export stay under **More** as **③** handoff helpers.
- Zero open-host KPI is hidden in simple mode when the set is clean.

## History / case-context handoff (v3 #149)

- Simple History handoff buttons match status-bar **①②③** (Open findings / Export / Scan next).
- Zero open totals stay hidden on the simple KPI strip.
- Shared case-context strip uses the same next-step language across Scan / Findings / Inventory.

## Findings quiet done-state (v3 #148)

- When open=0 in simple mode, the page leads with **③ export handoff** only.
- Queue tools / evidence stay under **Review triaged list (optional)** so done state is not noisy.
- Active triage still uses Open-first filter and F/B/S auto-advance.

## Scan form calm (v3 #147)

- Guided simple Scan keeps one primary card: **1 authorize → 2 URL → 3 Scan**.
- Helper text is single-shot (no repeated substep captions under the button).
- Result area uses **① Scanning… / ① Done · result** headings; details stay under **More details**.

## Home first-run calm (v3 #146)

- Empty simple Home focuses on one **What to do now · ① Scan** card (no zero-value KPI strip).
- After a report, compact Open / High+ KPIs return; History appears when the case library is non-empty.
- Full SOC unlock hint is deferred until after a successful ③ export handoff.

## F1 / docs map parity (v3 #145)

- Simple F1 help matches status-bar ①②③ and simplified sidebar (Home / ① Scan / ② Findings).
- Settings/Hosts/Rules/History are documented under **More tools** (keys 4–7 still work).
- CLI `help_zh/gui.txt`, README, and CONTRIBUTING onboarding map updated to the same language.

## Settings simple trim (v3 #144)

- Guided simple Settings keeps **Daily path · Language · Appearance** on the main surface.
- **More settings** folds Safety / Profile / Local API / Continuous monitoring.
- Daily path helper text matches the simplified left nav from #143.

## Simple nav density (v3 #143)

- Guided simple left nav shows only **Home · ① Scan · ② Findings**.
- **More tools** holds Hosts / Rules / History / Settings (keys 4–7 still work).
- Status bar remains the ①②③ orientation strip; no duplicate key legend in the nav footer.

## Chrome modules (v3 #142)

- `chrome.rs` — nav / status strip / log / central router shell
- `chrome_shortcuts.rs` — global keyboard map (F1, L, nav digits, Findings F/B/S/…)
- `chrome_path.rs` — guided simple status-bar ① Scan → ② Findings → ③ Export

## Chrome (v3)

- `src/gui/pages/chrome.rs` — global shortcuts, left nav, status strip, log panel, central router
- `src/gui/app.rs` — `App` state + `eframe::App::update` orchestration (thin)
- `src/gui/theme.rs` / `widgets.rs` — palette, density, KPI/pills/empty states

## Density

- Settings → compact mode for SOC large screens / dense lists
- Status bar shows semantic level (Info / Success / Warning / Error / Busy)

## Empty states

Empty Dashboard / Findings should onboard: authorize → scan → triage → inventory → export SARIF.

## Accessibility (v3)

- Selected nav shows a left accent bar; selection/active widgets use a 2px accent stroke.
- Shortcut digits appear on nav labels; hover shows `Shortcut: N`.
- Prefer compact density only when the display remains legible for the analyst.

## Settings a11y (v3 Phase D)

- Section cards group Language / Appearance / Safety / Profile / Local API / Monitor.
- Helper captions use muted high-contrast text under each control.
- API token field is password-masked; tab order follows visual top-down card order.
- Global chrome focus stroke + nav accent remain the primary keyboard visibility cues.

## Scan form a11y (v3 Phase D+)

- Primary path is a single **Authorization & target** card: auth checkbox → multiline URL → Scan/Stop.
- Scan is disabled until authorization is acknowledged (Stop remains available while scanning).
- Advanced remains collapsed by default with a one-line summary of what is hidden.
- Pack signing key fields use password masking (same pattern as Settings API token).

## Findings sticky triage (v3 Phase D+)

- Sticky triage actions sit in an elevated frame with stronger border for focus visibility.
- Hover text documents CLI wire statuses (`confirmed` / `false_positive` / `suppressed` / `open`).
- Helper line points to bulk path: left checkboxes + Shift+F/B/S.

## Scan advanced section cards (v3 Phase D++++)

- Advanced expands into topic cards: Render JS · DNS · External/SSRF guard · Baseline/Allowlist · Detection packs · Heuristics.
- Pack path fields keep CLI parity; quick-fill buttons insert recommended `examples/extract-packs/*` and `examples/heuristic-packs/*` paths.
- Pack signing key remains password-masked; helper text documents Detection-as-Data preference over peel depth growth.
- Collapsed caption summarizes cards without opening the dense control surface.

## Findings filter section cards (v3 Phase D+++++)

- Findings toolbar grouped into cards: Status & placement · Source tags · Severity & search · Export & IOC · Bulk triage.
- Helper captions document CLI parity (`case findings` / `case iocs` / bulk-triage) and Detection-as-Data `pack-rule` tag.
- Source-tag clear button; keyboard F/B/S/O and Shift bulk still apply.
## Dashboard Detection-as-Data (v3 Phase D++++++)

- Next actions include **IR pack scan**: loads `web-compromise-sinks` extract + `ir-url-indicators` heuristic packs, Incident profile, opens Scan advanced.
- Dedicated **Detection-as-Data packs** card: apply IR recommended / multi-stack extract / clear / jump to Scan advanced; shows configured path pills.
- Empty-state onboarding and offline CLI hints document pack-first authorized scan path.
## Intel Detection-as-Data packs tab (v3 Phase D+++++++)

- Intel tabs: Overview · Package · **Packs** · Custom · Allowlist.
- Overview uses section cards for threat-package health, Detection-as-Data packs, and custom/allow ops.
- Packs tab edits extract/heuristic paths + masked signing key + require-signature (scan parity).
- Quick actions: apply IR recommended / multi-stack / SEO demo / clear / open Scan advanced / Dashboard.
## History handoff section cards (v3 Phase D++++++++)

- History groups: Case library · Case list · Active case handoff · Case compare · Import case pack.
- KPI strip for cases / open total / findings total when library is non-empty.
- Per-case quick compare L/R; shared `.blcase` import helper for empty and active states.
- Empty onboarding documents scan → import → triage → export handoff path with CLI parity.
## Inventory section cards (v3 Phase D+++++++++)

- Inventory groups: Asset posture · Filter & export · Bulk actions · Host list.
- Empty onboarding covers scan/history → triage jump → bulk `.blallow` path with CLI parity.
- Host risk borders unchanged (open / has findings / external-only); bulk allow + copy retained.
## Detection pack expansion (v3 Phase D++++++++++)

- New extract pack: `examples/extract-packs/cms-seo-inject-sinks.json` (WP/Joomla/hidden SEO inject peels).
- New heuristic pack: `examples/heuristic-packs/malware-delivery-paths.json` (drop paths, fake updates, double extensions).
- Dashboard / Intel / Scan advanced quick-fill buttons updated; see `examples/PACKS.md`.
## Findings evidence density cards (v3 Phase D+++++++++++)

- Right-pane evidence uses section cards: Finding summary · Evidence density · Evidence timeline.
- Density shown as occ/hidden/inject/pages/files pills; tag mix retained.
- Timeline keeps injection→hidden→visible order with preview/expand; **raw snippets** and verification details are collapsed by default for SOC density.
## Report memory reclaim (v3 Phase D++++++++++++)

- Findings → Export & IOC card: **Reclaim report memory** runs `ScanReport::reclaim_heavy_buffers` (does not drop findings).
- Caps: snippets, redirect chains, occurrences/finding, explanations, report errors, observed external links.
- Auto-reclaim still runs at scan finish (service + GUI); button is for long triage sessions with large reports.
## Peel budget visualization (v3 Phase D+++++++++++++)

- Pipeline strip shows **page peels N[/skip M]** (last extract) and **scan peels … · pX[/stopY]** (session totals).
- Stats are cross-thread atomics (crawler workers → GUI main thread); session resets at each scan start.
- Hover text explains link-inventory budget stops; yellow pill when skips occurred.
## Pack expansion: supply-chain + OA/ERP (v3 Phase D++++++++++++++)

- Extract: `examples/extract-packs/supply-chain-script-sinks.json`
- Heuristic: `examples/heuristic-packs/oa-erp-exposure.json`
- Quick-fill on Dashboard / Intel Packs / Scan advanced; catalog in `examples/PACKS.md`.
## Pack expansion: redirect + cloud console (v3 Phase D+++++++++++++++)

- Extract: `redirect-obfuscation-sinks.json`
- Heuristic: `cloud-console-exposure.json`
- Quick-fill on Dashboard / Intel / Scan advanced; catalog `examples/PACKS.md`.
## Detection packs (Phase D++++++++++++++++)
- Extract: websocket-worker-sinks.json (realtime/worker carriers)
- Heuristic: dev-debug-exposure.json (dev/debug surface exposure)
- Quick-fill on Dashboard / Intel / Scan advanced; catalog xamples/PACKS.md.

## Detection packs (Phase D+++++++++++++++++)
- Extract: 	racking-beacon-sinks.json (pixel/beacon/analytics carriers)
- Heuristic: ci-cd-registry-exposure.json (CI/CD + artifact registry surfaces)
- Quick-fill on Dashboard / Intel / Scan advanced; catalog xamples/PACKS.md.

## Detection packs (Phase D++++++++++++++++++)
- Extract: mail-phish-sinks.json (mail/phishing login & OAuth carriers)
- Heuristic: secret-config-exposure.json (secret/config file exposure paths)
- Quick-fill on Dashboard / Intel / Scan advanced; catalog xamples/PACKS.md.

## Pack catalog picker (Phase D+++++++++++++++++++)
- Shared Detection-as-Data catalog on Dashboard / Intel Packs / Scan advanced.
- Combo selectors for extract + heuristic packs; IR recommended + clear still one click.
- Avoids unbounded horizontal button growth as packs expand.
- New packs: media-embed-sinks, identity-sso-exposure.

## Pack scenarios (Phase D++++++++++++++++++++)
- Catalog picker includes **Scenario…** presets that pair extract + heuristic packs for common IR playbooks:
  - IR baseline · Supply-chain/CI · Cloud/redirect · Secrets/identity · Media/debug
- F1 keyboard map documents pack catalog + scenario flow and CLI --extract-pack / --heuristic-pack parity.

## Scan readiness + scenario launch (Phase D+++++++++++++++++++++)
- Scan console shows a **Detection-as-Data readiness** card above depth controls: authorization, extract/heuristic pack status, active scenario pill, and catalog picker.
- Dashboard **Next actions** can launch SOC scenarios into Scan (Incident profile + advanced packs expanded).
- Analyst path: authorize → scenario/pack → URL → scan → triage.

## Pack audit after scan (Phase D++++++++++++++++++++++)
- Scan result summary shows **Pack audit** (extract/heuristic pack stems, signature require, integrity).
- Terminal and IR reports expose extract_packs / heuristic_packs for evidence-first handoff.
- Completes Detection-as-Data loop: configure packs → scan → see packs in audit/export.

## HTML pack audit + Pack pill (Phase D+++++++++++++++++++++++)
- HTML reports include a **Pack audit** panel when extract/heuristic packs were applied.
- Findings detail shows a **Pack** pill for Detection-as-Data (`pack-rule`) evidence hits.
- Completes export parity with Scan/terminal/IR pack audit visibility.

## Offline pack smoke + queue Pack pill (Phase D++++++++++++++++++++++++)
- Findings **queue** left-card also shows **Pack** pill for `pack-rule` (scan list ↔ detail parity).
- `pwsh -File scripts/offline-pack-smoke.ps1` gates extract-pack recovery without network.
- Enterprise smoke offline section includes `v3-extract-pack-*` cases.

## SARIF pack audit + Scan export (Phase D+++++++++++++++++++++++++)
- Scan result actions include **Export SARIF** alongside HTML/JSON/IR (Findings already had SARIF).
- SARIF 2.1 runs expose `properties.packAudit` (extract/heuristic pack paths + signature posture) and `packFindingCount`.
- Findings with `pack-rule` evidence set `properties.packRule` and rule tags `detection-as-data` / `pack-rule` for CI pipelines.
- CLI parity: `blacklink-scanner scan ... --format sarif`.

## Dashboard export handoff + keyboard SARIF (Phase D++++++++++++++++++++++++++)
- Dashboard **Next actions** shows **Export handoff** (SARIF / HTML / JSON / IR) when a report is loaded.
- **Ctrl+Shift+E** globally exports SARIF with packAudit (logs if no report); documented in F1 help.
- Completes keyboard-first SOC path: scan → Dashboard triage snapshot → pipeline export without page hop.

## History pipeline export + status feedback (Phase D+++++++++++++++++++++++++++)
- History **Active case handoff** includes **Pipeline export** (SARIF / HTML / JSON / IR) from the case DB without opening Findings.
- Fulfills History onboarding copy: export `.blcase` / SARIF for colleague handoff.
- Export actions update the semantic status bar (Success / Error / Warning) in addition to the log panel.

## CLI case export pipeline parity (Phase D++++++++++++++++++++++++++++)
- `blacklink-scanner case export <ID> -o report.sarif|.html|.md|.json|.blcase` mirrors GUI History pipeline export.
- Shared `CaseStore::export_by_path` keeps CLI/GUI artifact formats aligned for SOC handoff.
- Inventory page exports also use the semantic status bar (Success/Error/Warning).

## case_cmd modularize + remote/backup packs (Phase D+++++++++++++++++++++++++++++)
- CLI `case` command sources split into `query` / `lifecycle` modules for maintainability (ENGINEERING-HYGIENE file-size).
- New Detection-as-Data scenario **Remote/backup**: remote-access extract + backup-storage heuristic packs.
- Dashboard scenario launch and pack catalog picker include the new SOC playbook.

## API case export pipeline parity (Phase D++++++++++++++++++++++++++++++)
- Loopback API exposes `GET /api/v1/cases/{id}/export?format=sarif|html|md|json|blcase` for SOC automation handoff.
- Same artifact formats as CLI `case export -o` and GUI History **Pipeline export** via `CaseStore::export_bytes`.
- Successful exports return downloadable bodies with `Content-Disposition` and `X-BlackLink-Export-Format`.

## API module split + Settings/F1 export docs (Phase D+++++++++++++++++++++++++++++++)
- Local API sources split into maintainable modules (`http` / `route` / `client`) under `src/api/`.
- Settings **Local API** helper and F1 help document the export endpoint alongside health/scan/triage.
- Analysts can discover CLI ↔ GUI ↔ API pipeline export without leaving the desktop shell.

## Data CLI modularize + K8s/observability packs (v3 Phase D++++++++++++++++++++++++++++++++)
- CLI `data` subcommands live under `src/cli/data/` (package / heuristic-pack / custom-allow-enterprise).
- Pack catalog scenario **K8s/observability** pairs k8s-service-mesh extract + observability-ui heuristic for control-plane IR.

## Args modularize + message-queue packs (v3 Phase D+++++++++++++++++++++++++++++++)
- CLI clap types live under `src/cli/args/` (mode/api/monitor/case/profile/data/extract/scan).
- Pack catalog scenario **Message queue** pairs message-queue extract + mq-broker heuristic for broker/UI IR.

## Case store modularize (v3 Phase D++++++++++++++++++++++++++++++++)
- Shared case/history core lives under `src/case_store/` (types / SQLite store / blcase IO).
- CLI History, GUI exports, and API case export continue to share `CaseStore::export_bytes`.

## Detector/HTML modularize + secrets packs (v3 Phase D+++++++++++++++++++++++++++++++++++)
- Detector gating helpers live in `src/detector/flags.rs`; HTML i18n labels in `src/report/html_labels.rs`.
- Pack catalog scenario **Secrets/vault** pairs secrets-manager extract + vault-secrets heuristic for credential-plane IR.

## Heuristic-pack modularize + DB console packs (v3 Phase D++++++++++++++++++++++++++++++++++++)
- Heuristic-pack engine lives under `src/detector/heuristic_pack/` (types / sign / compile / parse).
- Pack catalog scenario **DB console** pairs db-admin extract + db-console heuristic for database-UI IR.

## SOC scenario launch UX parity (v3 Phase D+++++++++++++++++++++++++++++++++++++)
- Dashboard **Scenario launch** exposes the full SOC playbook set (IR baseline remains primary; plus supply-chain/cloud/identity/media/remote-backup/k8s/mq/vault/db-console).
- F1 onboarding and Scan readiness helper text stay aligned with pack-catalog scenarios so analysts do not need to hunt Advanced settings for newer packs.
- CLI `features` lists the same Detection-as-Data extract/heuristic packs used by GUI scenarios.

## Intel scenario-launch parity (v3 Phase D++++++++++++++++++++++++++++++++++++++)
- Intel **Packs** tab reuses the same **Scenario launch** chips as Dashboard (shared helper), so analysts can start a SOC playbook without bouncing pages first.
- `examples/PACKS.md` is the offline catalog of record for extract/heuristic packs and the 10 scenario pairs.

## CLI scan help SOC scenarios + Findings/History handoff (Phase D+++++++++++++++++++++++++++++++++++++++)
- `blacklink-scanner scan --help` lists Detection-as-Data playbook examples (DB console, Vault, K8s/observability, message queue) with `--i-am-authorized`, matching GUI Scenario launch / `examples/PACKS.md`.
- Findings empty state steers authorize → scenario/packs → scan → pack-rule triage → SARIF packAudit export.
- Findings export helper points at History `case export` / API packAudit path for pipeline handoff without reopening the queue.
- History empty + pipeline cards document `.blcase` and SARIF packAudit parity (`case export --format sarif`, API `/api/v1/cases/{id}/export`).

## Shell onboarding parity (Phase D++++++++++++++++++++++++++++++++++++++++)
- F1 keyboard map documents SARIF packAudit export, pack-rule triage filter, and points analysts to `scan --help` SOC scenario examples plus `examples/PACKS.md`.
- Dashboard first-run empty state and offline CLI hints cover Scenario launch chips and additional DB/Vault pack pairs (not only IR baseline).
- Scan and Inventory empty states keep the authorize → scenario → triage → History/API packAudit export loop visible without hunting Advanced settings.

## Export handoff parity (Phase D+++++++++++++++++++++++++++++++++++++++++)
- CLI `case --help` and `features` document the SOC export map: scan/case SARIF packAudit, GUI Dashboard/Scan/Findings/History, and API `/cases/{id}/export`.
- Dashboard Export handoff and Scan result actions point analysts at the same path when a report is loaded, and at History/CLI/API when it is not.
- Preferred IR handoff: triage → export SARIF (packAudit) or `.blcase` for colleague import.

## SOC offline pack smoke (Phase D++++++++++++++++++++++++++++++++++++++++++)
- `examples/fixtures/static/pack-soc-scenario-sinks.html` exercises DB console, Vault/secrets, K8s/mesh, and message-queue extract-packs offline.
- `pwsh -File scripts/offline-pack-smoke.ps1` is the fast Detection-as-Data gate (includes SOC packs + `case`/`scan --help` handoff text).
- README quality gates list offline-pack-smoke alongside offline-smoke, file-size, and live-auth DryRun.

## Monitor/API auth + export handoff (Phase D+++++++++++++++++++++++++++++++++++++++++++)
- Settings **Continuous monitoring** requires Scan-page authorization (same gate as CLI `--i-am-authorized` / API `i_am_authorized`).
- Successful monitor runs autosave cases; analysts export SARIF packAudit via History pipeline, `case export`, or `GET /api/v1/cases/{id}/export`.
- `monitor --help` and `api --help` document the full monitor API map and export handoff path for SOC operators.

## F1/GUI/profile monitor + pack handoff (Phase D++++++++++++++++++++++++++++++++++++++++++++)
- F1 keyboard map documents Settings continuous monitoring (authorize on Scan → add job → export last_case_id) and monitor API endpoints.
- `gui --help` and `profile --help` align profile selection with Detection-as-Data packs, authorization, and SARIF packAudit handoff.
- Analyst path stays: authorize → profile/scenario packs → scan or monitor → triage → export.

## help_text modularize (Phase D+++++++++++++++++++++++++++++++++++++++++++++)
- CLI localized help sources live under `src/cli/help_text/` (routing + feature/scan/gui-case/data/tools modules) so analyst-facing help can grow without tripping the file-size WARN gate.

## Root help + README CLI SOC map (Phase D++++++++++++++++++++++++++++++++++++++++++++++)
- `blacklink-scanner --help` surfaces the full SOC command map (scan/extract/profile/case/monitor/api/gui) and a 4-step quick path: authorized scan → triage/export → monitor → local API.
- README CLI examples start from authorized IR + Detection-as-Data packs and handoff via `case export` / monitor / API, not bare unauthenticated scans.

## Engineering hygiene + architecture map (Phase D+++++++++++++++++++++++++++++++++++++++++++++++)
- Platform slices close with the offline gate ladder in `docs/ENGINEERING-HYGIENE.md` (check/contracts/catalog/file-size/offline-pack-smoke; live-auth DryRun).
- `ARCHITECTURE.md` CLI surface and SOC quick path match root help / README: authorize → packs → scan|monitor → triage → SARIF packAudit export.

## SECURITY + CONTRIBUTING gate map (Phase D++++++++++++++++++++++++++++++++++++++++++++++++)
- Operators: root `SECURITY.md` documents authorization gates (CLI/GUI/monitor/API) and non-goals (no exploits, no host policy mutation).
- Contributors/agents: `CONTRIBUTING.md` + `AGENTS.md` share the offline gate ladder and SOC path so platform slices stay consistent with root help/README.

## Local API + monitor export docs (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++)
- Operators and automation use `docs/local-api.md` for loopback API: authorized scan, optional Detection-as-Data packs, triage, and `GET /cases/{id}/export?format=sarif` packAudit handoff.
- Continuous monitoring docs describe the same case-export path after tick/run (`last_case_id`), matching GUI History pipeline export and CLI `case export`.

## Settings monitor UX parity (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++)
- Settings **Continuous monitoring** shows authorization posture (Scan checkbox), jumps to Scan for auth and History for packAudit export, and documents the CLI/API case-export path under the job list.
- Matches `docs/monitor.md` GUI steps: authorize → add job → tick → History pipeline / `case export`.

## Dashboard/History monitor handoff (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++)
- Dashboard **Next actions** includes **Continuous monitoring** → Settings (authorize on Scan first).
- Without a loaded report, Dashboard shows **Monitor & history handoff** instead of only export buttons.
- History empty state documents monitor → tick → pipeline export and links **Open continuous monitoring (Settings)**.
- Pipeline export helper notes monitor `last_case_id` parity with scan-written cases (SARIF packAudit).
- F1 / `features` help map the same Settings ↔ History loop as `docs/monitor.md`.

## Scan/Inventory/Findings monitor empty-state parity (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Scan empty + readiness helper document authorize → Settings continuous monitoring → History packAudit export.
- Inventory and Findings empty states add **Continuous monitoring** navigation and monitor CLI hints (`monitor add` / `monitor tick`).
- Completes shell-wide monitor handoff: Dashboard/History (#82) + Scan/Inventory/Findings (#83) + Settings (#81).

## Dashboard continuous monitoring posture (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Dashboard shows a **Continuous monitoring posture** card under the KPI strip: jobs / active / unauthorized / with-case (+ error when present).
- Inline job previews and actions: manage (Settings), refresh, run due tick, History handoff, Scan authorize when jobs lack `i_am_authorized`.
- Intel overview includes **Continuous monitoring handoff** linking Settings / Dashboard / History with CLI `monitor add` / `case export` parity.

## Status bar monitor micro-posture (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Global bottom status strip shows **Mon:active/total** (cached ≤5s from monitor SQLite).
- Color: muted (none) · info (jobs but idle) · success (active) · warning (unauthorized jobs).
- Click jumps to Settings continuous monitoring; pairs with Dashboard posture card (#84).

## History monitor case provenance (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Continuous monitoring ticks stamp the autosaved case note as `monitor:<job_id>` (optional `| job note`).
- History case list shows a **Mon** badge and a **Monitor origin** KPI; hover reveals the job id.
- Analyst notes that are not monitor stamps are preserved (no clobber).

## CLI/API case list monitor origin (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- `case list` shows Origin=Mon|Scan derived from `monitor:<job_id>` notes (same as History Mon badge).
- Local API `GET /api/v1/cases` includes `monitor_origin`, `monitor_job_id`, and `monitor_origin_count` for automation parity.

## History/Dashboard monitor-origin filter (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- History **Monitor origin only** filters `note=monitor:<job_id>` cases; **Open latest monitor case** jumps to Findings.
- Dashboard continuous monitoring posture can open the latest monitor case or History with the filter pre-enabled.
- CLI: `case list --monitor-only` matches the same provenance wire format.

## Findings active case context (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Findings shows an **Active case context** bar when a report is loaded: case id, optional **Mon** badge (`monitor:<job_id>`), open/total counts, note preview.
- Export SARIF/HTML from the bar (case-bound or in-memory report); History handoff can pre-enable monitor-origin filter.
- Unbound reports can **Open latest monitor case**. Status bar **API** chip opens Settings when the local API is running.

## Inventory active case context (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Inventory reuses the **Active case context** bar (case id / Mon badge / open counts) via `case_context.rs`.
- Surface-specific actions: inventory JSON/CSV export, jump Findings, optional case SARIF; History handoff + open latest monitor case on empty.
- Findings keeps SARIF/HTML export on the same shared strip.

## Scan active case context (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Scan result reuses the **Active case context** bar (case id / Mon badge / open counts / note) via `case_context.rs`.
- Surface actions: **Open in Findings**, SARIF packAudit, HTML/JSON/IR (case-bound when `active_case_id` set), History handoff, Continuous monitoring (Mon), Open latest monitor case when unbound.
- Summary grid remains below the bar; the old horizontal export-only row is removed to avoid double export clutter.

## Status bar API health (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Status strip always shows **API:--** (off), **API:…** (probing), **API:ok**, or **API:err** with semantic colors.
- When the local API is running, a background health probe (GET `/api/v1/health`) refreshes at most every 5s (same cadence as Mon counters); hover shows the last probe summary.
- Click the chip to open Settings (start / token / Probe health). Manual Settings probe updates the same bar state.

## Guided simple mode (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Default on**: first-time users see daily path ① Scan (authorize → URL → Scan).
- Profile chips, pipeline strip, Detection-as-Data readiness, depth knobs, and advanced packs sit under **More options** (or full console when simple mode is off).
- Settings → **Guided simple mode**; Dashboard empty state uses the short path; status bar hides Pages/Links counters; log side panel starts closed.
- Analysts turn simple mode off for SOC density (profiles, packs, CLI parity hints, full tool strip).

## First-run welcome wizard (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- On first GUI launch (or until dismissed), a centered **Welcome** modal explains authorize → URL → Scan.
- Actions: **Start guided scan** (keep simple mode), **Use full console** (simple off), or **Skip** / Esc.
- Preference file: `<exe-dir>/cases/gui-prefs.json` stores `welcome_seen`, `ui_simple`, `show_log_panel`.
- Settings can **Show welcome wizard again** without clearing the case DB. Startup page remains **New Scan**.

## Simple-mode empty states & plain nav (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- When **Guided simple mode** is on, Findings / Inventory / Scan empty surfaces use short plain-language steps (scan first → triage / hosts) instead of multi-line SOC/CLI maps.
- Full analyst empty-state copy (pack-rule, monitor handoff, CLI samples) remains when simple mode is off.
- Side nav labels stay short (Home / Scan / Findings / Hosts / Rules); workspace subtitle shows “simple mode” when active.

## History/Intel simple-mode copy (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- History empty state uses short plain language when simple mode is on; full case/monitor/CLI map remains when off.
- History case-library CLI helper and continuous-monitoring empty CTA hide under simple mode.
- Intel renames to **Rules & lists** in simple mode with a “skip and just scan” tip; tab labels stay shorter.

## Dashboard simple home (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In **Guided simple mode**, Dashboard becomes **Home**: posture strip, three KPIs (Open / High+ / History), and a single **What to do now** card.
- States: no report → Go to Scan; open findings → top hosts + Open Findings / Export SARIF; clean report → export or new scan.
- Full SOC layout (six KPIs, continuous monitoring posture, scenario launch chips, Detection-as-Data pack card, pipeline, CLI hints) remains when simple mode is off.

## Findings triage progressive disclosure (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In simple mode, Findings keeps **Status** chips + **Search**, with F/B/S/O keyboard tip.
- Source tags, export/IOC, and bulk triage move under **More filters & export** (collapsed).
- Full analyst filter toolbar remains when guided simple mode is off.

## Settings progressive disclosure (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In simple mode, Settings keeps language, guided simple toggle, density/log, and safety on the primary surface.
- **Default profile**, **Local API**, and **Continuous monitoring** live under **More settings** (collapsed).
- Full mode still shows all section cards top-down; CLI sample lines appear only when simple mode is off.

## Status bar quieting + README quick-start (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In simple mode the status strip keeps the status message and hit count; **API** and **Mon** chips appear only when the local API is running / failed or monitor jobs exist.
- Full mode still always shows Pages/Links counters and API/Mon chips.
- README **Quick start (GUI)** documents the default guided path and points Settings at full SOC density.

## Findings evidence progressive disclosure (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In **Guided simple mode**, the Findings right pane keeps sticky triage (F/B/S/O + copy D/U) with a short plain tip.
- **Finding summary** stays essential (domain, severity, status, threat, rule, recommendation); fingerprint monospace and Pack pill hide.
- **Evidence density** card is full-mode only (occ/hidden/inject/pages/tag mix + CLI parity helper).
- **Evidence timeline** previews 3 steps by default, uses plain helper copy, and hides the CLI `case evidence` footer; expand still available.
- Full analyst evidence stack (density metrics, injection→hidden→visible order, CLI footers) remains when simple mode is off.

## Inventory progressive disclosure (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In **Guided simple mode**, Inventory keeps **Find hosts** (search + Suspicious only + Open Findings) as the primary path.
- **Bulk allowlist / export** live under collapsed **More actions**; plain border-color helper replaces CLI inventory sample.
- Host cards: natural-language counts, one sample URL, View findings / Allow host; Copy sample URL is full-mode only.
- Full mode still shows Filter & export + Bulk actions cards with schema/CLI helpers and three sample URLs.

## History progressive disclosure (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In **Guided simple mode**, History keeps a short path: refresh + count, 3 KPIs, plain “Open to triage” tip, case list with Open/Delete.
- **Monitor origin filters**, **.blcase / pipeline export**, and **case compare** live under collapsed More* headers.
- Case cards drop profile/note/compare L/R noise in simple mode; active handoff prioritizes Open Findings.
- Full mode still shows path, monitor KPI, full handoff helpers, and always-open compare card.

## Intel progressive disclosure (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In **Guided simple mode**, Rules & lists keeps a short daily path: update rules → pick scenario packs → Go to Scan.
- Threat health hides path/schema/hash and CLI samples; continuous monitoring handoff collapses under **More handoff**.
- Detection packs: scenario chips + catalog primary; extract/heuristic paths and signing under **More options**.
- Full mode retains package pop-outs, path fields, supply-chain CLI helpers, and always-open monitor handoff.

## Scan result + case-context progressive disclosure (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- In **Guided simple mode**, post-scan keeps essential summary (target · duration · findings · severity) and hides policy/pack/seed audit lines.
- Pipeline strip shows while scanning; hides on idle simple result to reduce chrome noise.
- Active case context: plain next-step tip; **Open Findings** + **Export SARIF** primary; HTML/JSON/IR under **More exports**.
- Full mode retains pack/policy/seed audit, multi-format exports, and monitor handoff controls.

## F1 dual-mode onboarding (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Guided simple**: F1 shows a short daily-path ①②③ IR map (scan → triage → export) plus nav/triage keys only.
- **Full console**: F1 keeps the dense analyst map (API, packs, CLI parity, monitor handoff).
- Help popup scrolls and sizes by mode; simple mode footer points to Settings to unlock full help.
- Nav chrome footer uses “F1 · 2 Scan · 3 Findings” in simple; Stage line hides when idle in simple mode.

## Post-scan next-step CTA (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- After a finished scan, a **Scan complete · next steps** card appears on the result surface.
- **Guided simple**: stay on Scan (no auto-jump to Findings); primary actions Open Findings + Export SARIF; F/B/S/O tip.
- **Full console**: still auto-opens Findings when there are hits; CTA remains if the analyst returns to Scan.
- Clean scans offer export/handoff without forcing the queue.

## Findings entry auto-select (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Opening Findings (post-scan CTA or nav) **auto-selects** a sensible row: first **Open** in the filtered queue, else the first filtered hit.
- **Guided simple**: short entry tip above filters (left auto-selected -> review evidence -> F/B/S · N/J next).
- Empty right pane: plain "not selected yet" copy + **Select first open** button; full mode keeps denser key map.
- Selection stays valid across filter changes; empty filter clears selection.

## Triage mark-and-next (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- After **Confirm / False positive / Suppress** (keyboard F/B/S or triage bar), selection **auto-advances** to the next **Open** finding in the filtered queue.
- **Reopen (O)** keeps the current row so the analyst can re-edit.
- When no Open items remain, selection parks on the first filtered row for export/review; empty filter clears selection.
- Bulk triage uses the same advance after the batch completes.
- Guided simple tips and F1 step 3 call out auto-advance so first-time users need fewer N/J presses.

## Findings duty quieting + triage-complete (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Guided simple** duty strip shows only remaining **open** work and queue size (no hidden/inject/C/H/CLI density).
- When open count reaches zero, a **Triage complete · next steps** card offers Export SARIF, Scan again, and History.
- Full mode retains the dense filtered/hidden/inject/severity strip and CLI parity hint.
- Welcome wizard step 3 and post-scan CTA tips mention auto-select + F/B/S auto-advance end-to-end.

## Home / nav quieting + open status (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Simple **Home** complete state mirrors Findings triage-complete: primary Export SARIF (case-aware), Scan again, Open History.
- Open findings path on Home notes auto-select + F/B/S auto-advance before jumping to the queue.
- Side nav in guided simple hides language / log toggles (use Settings · 7); footer tip includes Settings.
- Status bar simple mode shows remaining **Open** work, not total hit count, so triage progress is obvious.

## Scan three-step primary quieting (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple Scan primary card is **Three-step scan**: Step 1 authorize, Step 2 URL, strong **Step 3 · Scan**.
- Language toggle is removed from the Scan header in simple mode (use Settings); packs/depth stay under collapsed More options.
- Result summary prefers open remaining vs total; post-scan **Open Findings** is the primary action.
- Ready-state copy points through auto-select triage to SARIF export.

## Settings daily path + appearance quieting (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple Settings opens with a **Daily path** card: Go to Scan, Open Findings, F1 guided map.
- Appearance keeps Guided simple + log panel primary; compact density and design zoom live under collapsed **More appearance**.
- Safety private-redirect helper uses plain language in simple mode (CLI sample remains full-mode).
- Subtitle/tip emphasize returning to the three-step Scan flow rather than SOC density knobs.

## History / Hosts empty-state path sync (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- History empty state and list tips describe autosave → Open → Findings auto-select + F/B/S auto-advance → SARIF.
- Active case handoff keeps **Open Findings** primary (strong in simple); export handoff stays folded.
- Inventory empty/find helpers prioritize Scan/History first, then Findings triage before allowlist.
- README Quick start and Analyst Workspace table match the guided-simple path (including Settings Daily path).

## Intel skip-and-scan (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Rules** opens with **Daily: skip rule edits** — primary Go to Scan, plus Findings / Packs shortcuts.
- Scenario packs remain optional; simple Go to Scan no longer auto-applies recommended IR packs or forces advanced Scan expand.
- Packs tab keeps scenario chips/catalog but emphasizes optional path and strong Go to Scan.
- CONTRIBUTING GUI onboarding map documents the full simple loop (auto-select, mark-and-next, Settings Daily path, skip-and-scan Rules).

## Welcome compress + open-aware status (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- First-run welcome is a shorter **daily-path IR scan** card with a strong **Start guided scan** primary action.
- Copy points to Settings → Daily path if the operator gets lost; full console remains a secondary choice.
- After scan in guided simple, the status bar shows open remaining / next step (triage or export) instead of only “Scan complete”.

## Case-context compact + log-footer quiet (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple replaces the large **Active case context** card with a compact **Current report** strip: case/unsaved + open count + one primary action.
- Scan strip: Open Findings when open>0, Export SARIF when triage-complete, soft empty hint otherwise.
- Findings strip: Export SARIF only when open=0; otherwise a short triage tip (page CTAs own the flow).
- Inventory strip: Export inventory JSON + small History shortcut.
- Full mode retains the multi-export case context card and History/monitor handoff actions.
- Status footer log chevron is hidden in guided simple unless the log panel is already open (Settings · L / Ctrl+L).

## Home/F1 quieting (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Home** posture strip shows risk state (and case id if bound) without pipeline Stage chrome.
- Subtitle points at authorize → scan → triage and Settings **Daily path**.
- Compact KPIs: Open + High+ always; History tile only when case library is non-empty.
- Priority open list shows top 3; first-run relies on **What to do now** (no second empty-state card).
- Full-console tip appears only after triage complete (open=0 with findings).
- F1 guided map is a short daily loop + Daily path recovery; popup is smaller in simple mode.

## Nav primary path + History quieting (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **sidebar** shows the daily path first: Home · Scan · Findings · Settings.
- Hosts / Rules / History / Settings live under **More tools** (auto-expands when on those pages); number keys 4–7 still navigate.
- Simple **History** renames the library card to Scan records, keeps Cases + Open KPIs only, and folds monitor filters / import / note / non-SARIF exports.
- Active handoff primary actions: **Open Findings** + **Export SARIF**; note + `.blcase` + other formats under fold.
- F1 guided map matches status-bar ①②③ and sidebar Home/① Scan/② Findings (More tools for the rest).

## Findings queue tools + Inventory quieting (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Findings** collapses status/search into a single **Queue tools** card: Open / All chips, open count, search + Clear.
- Confirmed/FP/Suppressed status chips, source tags, IOC export, and bulk triage stay under **More filters & export**.
- Open-item tip is one short line (auto-select → F/B/S).
- Guided simple **Hosts/Inventory**: posture shows External hosts + Open hosts only; find card points to Findings first; bulk allow/export remains folded.

## Scan result calm + evidence fold (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Scan result** shows a one-line posture (target · duration · open/total · severity) with **More details** collapsed.
- Suspicious list is a folded preview (top 5, open when small); primary path remains the post-scan **Open Findings** CTA.
- Post-scan helper is one short line (Open Findings → auto-select → F/B/S).
- Guided simple **Findings** evidence: recommendation card hides rule/fingerprint; timeline stays folded until **Show evidence** (then 2-step preview).

## Settings Daily path first + welcome compress (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Settings** opens with **Daily path** before language/appearance: numbered ① Scan · ② Findings · ③ F1, plus Home / History / re-show welcome.
- Subtitle is recovery-first (“Lost? Daily path…”); language machine-field helper only in full mode.
- Appearance keeps Guided simple + log toggles; density/zoom stay folded; welcome reopen moves off Appearance into Daily path.
- First-run welcome is a tighter card with one strong **Start guided scan** primary and small Full console / Skip actions.

## F1 Daily-path parity + Scan auth focus (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **F1** copy matches Settings **Daily path** numbering (① Scan · ② Findings · ③ export) and recovery via 7 Settings.
- Entering **Scan** from welcome, sidebar, key `2`, or Daily path ① requests one-shot focus on the authorization checkbox when still unchecked.
- Simple Scan Step 1 label is shorter; unchecked auth shows a soft accent ring so first-time users know where to click.
- Status bar Open pill stays hidden in simple mode until a report exists / scan is active; status message truncate is tighter (64 chars).

## Findings empty CTA + post-scan jump pref (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Findings** empty right pane is a **Next · pick one** card with a strong **Select first open** action and short F/B/S tip (ensure_findings_selection still auto-seats when possible).
- New pref **post_scan_jump_findings** (default true, persisted in gui-prefs): after scan, simple mode jumps to Findings when open items remain; turn off to stay on Scan with the next-step banner.
- Full mode still auto-opens Findings on any hits.
- Toggling Guided simple in Settings posts a short status tip (full console ↔ Daily path recovery).

## Findings Open-default + jump toast (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Findings** seeds the status filter to **Open** when entering with open items (and on post-scan jump), so the queue is triage-first.
- Post-scan auto-jump posts a short success toast: Findings · N open · F/B/S.
- The open-item helper tip shows once per session (shorter copy); Queue tools helper is one line (Open by default · F/B/S).
- New scan resets the session tip so the next case can re-orient briefly.

## Triage-complete export + clickable Open pill (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Findings** done state is **Triage complete · export handoff** with a stronger SARIF primary and Ctrl+Shift+E note.
- When the last open item is marked F/B/S (single or bulk), status bar says triage complete · export SARIF.
- Status **Open** / **Suspicious** pill is clickable (with hover tip) and jumps to Findings; simple mode reseeds Open filter when open>0.
- Sidebar keyboard hint in simple mode shows only before the first report to cut chrome once work starts.

## Export success + post-export Scan CTA (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Successful exports store `last_export_path` and show a short status toast (filename · reports/) in guided simple; full path still lands in the log.
- When Findings has open=0 and an export just succeeded, the handoff card switches to **Export done · next** with the path and a primary **Scan next target**.
- Starting a new scan clears the post-export handoff so the next case starts clean.

## Export path copy + failure retry (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Export done** card: primary **Scan next target**, plus **Copy path** (clipboard + short status) and re-export.
- Failed SARIF/HTML/JSON/IR export stores `last_export_error` and switches the open=0 card to **Export failed · retry** with a strong **Retry export SARIF** CTA and reports/ writability tip.
- Success clears the error; new scan clears both post-export handoff and last error so the next case starts clean.
- README Quick start + CONTRIBUTING onboarding map document auto-jump, Open filter, export done, and retry.

## History/context export handoff parity (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **History → Active case handoff** mirrors Findings export states: success (path + **Copy path** + **Scan next target**), failure (**Retry export SARIF**), default Open findings / Export SARIF.
- Compact **case-context** strip on Scan/Findings switches primary CTA to Scan next / Copy path after export success, or Retry after failure — same mental model without extra chrome.

## History modularize (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Engineering hygiene: History surface split into page + handoff exports + tools (monitor/compare/import) so guided-simple handoff UX can grow without a 1k-line god file.
- Operator path unchanged from #129; file-size gate no longer HOT on `history.rs`.

## App modularize (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Engineering hygiene: GUI shell helpers extracted from `app.rs` so guided-simple welcome/help/status can evolve without a 1k-line core file.
- No operator-path change; file-size gate no longer HOT on any GUI module.

## Scan modularize (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Engineering hygiene: Scan secondary controls and post-scan nudge extracted so the guided three-step primary path stays readable.
- Operator path unchanged; file-size WARN cleared for `scan.rs`.

## Dashboard + Findings queue modularize (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Engineering hygiene: Home simple path and Findings evidence pane extracted so guided KPIs / triage stay maintainable.
- File-size gate: no GUI WARN or HOT modules remaining.

## Status-bar daily path steps (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple status bar shows a persistent **① Scan → ② Findings → ③ Export** path next to the status message.
- Current step is accent; completed steps green; export shows **Exported** after successful handoff.
- Steps are clickable shortcuts (with hover tips) so first-time operators always know where they are and where to go next.

## F1/Settings Daily-path parity with status ①②③ (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **F1**, **Settings → Daily path**, and **status-bar breadcrumb** share the same three steps: Scan → Findings → Export.
- Settings ③ jumps to Findings export handoff (or Scan if no report); F1 remains available as a small help control.
- Welcome lost-tip points operators at the status-bar steps first.

## Home What-to-do now ①②③ parity (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Home** “What to do now” card titles and primary CTAs use the same **① Scan / ② Findings / ③ Export** language as the status bar and Settings Daily path.
- Export success/failure on Home mirrors Findings handoff (copy path / retry) so operators are not re-taught a second loop.

## Scan form + post-scan nudge ①②③ parity (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Scan** form is explicitly **daily path ①**, with micro-steps 1 authorize / 2 URL / 3 Scan.
- Post-scan banner titles and buttons speak **② Findings** / **③ Export**, seeding Open filter when jumping to triage.

## Findings surface ①②③ parity (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Findings** presents itself as daily path **②**, with open=0 handoff as **③ Export** (success / fail / retry) and **① Scan next**.
- Empty Findings points operators back to **① Scan**; triage tip closes the loop to export.



## Settings residual + Appearance jump + status pill quiet (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Settings Daily path** (after unlock): only one strong CTA by state (② Open / ③ Export / ① Scan). When ② or ③ is primary, **① Go to Scan** moves under **More (rescan)** so Settings does not re-show a competing daily peer.
- **Appearance**: simple mode keeps the post-scan jump preference under **More appearance** for both cold and unlocked (log panel stays inline after unlock). Reduces checkbox wall once operators already have a case.
- Status bar simple: **Open pill only when open>0**. open=0 no longer shows an **Export ready** pill — the ①→②→③ path steps already emphasize ③, so the pill was residual noise after #216 shortened it.
- F1 simple map + `help_zh/gui.txt` document the #217 residual calm rules.

## Settings More merge + Appearance quiet + History row (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Settings Daily path** recovery is one fold: when ②/③ is primary, **① rescan** lives with **Home / F1 / Re-show welcome** under a single **More** (no dual rescan + links folds).
- **Appearance** in simple mode shows only the **Guided simple** checkbox on the surface; post-scan jump, log panel, density, and design zoom sit under **More appearance (jump · log · density)**. Full console still keeps log inline.
- **History** list rows: **Open** is strong + size 15 only when the case has open findings; clean/triaged cases use normal Open weight. Destructive **Delete** uses a compact **···** menu instead of a full-width collapsing header per row.
- F1 simple map + `help_zh/gui.txt` document #218.

## Hosts/History/log ··· menus (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Hosts** rows: **Allow** moves from a full-width **More (allow)** fold into a compact **···** menu; **② View findings** uses strong + size 15 so the daily ② action matches History open-with-work.
- **History** toolbar: **Refresh list** sits in a **···** menu beside the case count (no full-width More under the header). Export-success handoff keeps shared ① Scan next primary; **② Open findings** is recovery via **···**.
- Simple **log** side panel: **Copy recent / Clear** use **···** instead of a CollapsingHeader fold, so the log body stays the focus.
- Pattern: destructive/recovery secondary actions prefer compact **···** menus on dense lists; full-width More remains for multi-control option surfaces (Settings Appearance, Scan options).

## Findings/Home/Scan ··· recovery handoff (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Guided simple **Findings** clean and post-triage cards keep one strong ③ primary; **rescan / History** move from full-width **More (rescan · history)** folds into compact **···** menus (same pattern as History list delete).
- **Home** empty (non-cold), open-work, export-failed, and export-ready states use **···** for F1/History/rescan/findings recovery so the daily CTA is never peer-pressured by a CollapsingHeader wall.
- **Scan case strip** and **post-scan nudge** secondary actions (optional ③/②, History, Dismiss) use **···** menus.
- Keeps intentional full-width **More** for multi-control surfaces (Settings Appearance, Scan optional knobs, Findings filters).

## Residual ··· recovery sweep (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- Shared **export success** helper: after ① Scan next, folder / copy path / re-export / History live under **···** (no full-width More fold on every success card).
- **History** active handoff: export-fail and alternate ②/③ actions use **···**; note/case-pack multi-field surfaces keep CollapsingHeader.
- **Scan failure** recovery: only **Retry** is strong; Edit URL / Dismiss via **···**.
- **Intel** unlocked skip strip, **Settings** local API probe/help, monitor History handoff, **Hosts** CSV, and **Findings** empty History use the same compact menu pattern.
- Full-width **More** remains for multi-control option panels (Settings Appearance, Scan options, Findings filters, note editors).

## Welcome / auth / profile ··· residual (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Welcome** modal: only **① Start Scan** is strong; Full console / Skip move under **···** (same recovery pattern as handoff cards).
- **Scan** authorized step: quiet **✓ authorized** with **Change** in **···** (not a full-width More fold on the step rail).
- **Hosts** empty (with cases): History under **···** so ① Scan stays the only empty-state primary.
- **Settings** default profile: current profile stays inline; chooser is a compact **Change…** menu.
- **History** list: when monitor-origin cases exist, the filter control is **···** instead of a header-width collapsing section.

## Triage / monitor / bulk ··· residual (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Findings** triage: only F/B/S are strong; **Reopen O / Copy domain / Copy URL** live under **···** (keyboard O/D/U still work).
- **Home** continuous-monitor posture: one strong CTA by auth state; refresh / due tick / History handoff under **···**.
- **Settings** Daily path recovery (rescan / Home / F1 / welcome) and monitor **refresh / tick** use **···** so Add job and the state primary stay obvious.
- **Hosts** bulk allow/export tools move from a full-width **More** fold into **···** above the host list.

## History handoff formats + Scan profile menus (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **History** pipeline export (simple): **③ Export SARIF** remains the only strong primary; HTML / JSON / IR sit under **···**; portable **.blcase** path/export/import uses a compact **Case pack…** menu.
- **Scan** optional options: current profile stays visible; switching uses **Change…** (same pattern as Settings default profile).
- **History** case compare tools move under a bottom **···** menu so the records list is not capped by a full-width tools fold.

## Intel / Scan details residual ··· (Phase D++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Intel** simple: continuous monitoring handoff lives under **···**; when expanded, only **Open continuous monitoring** is strong and Home/History recovery is another **···**. Packs tab keeps **Go to Scan** strong with findings/path fields under **···**.
- **Scan** post-result one-line strip stays visible; the two-column **More details** grid moves into **···**.
- **History** cold empty import of colleague `.blcase` packs uses **···** so the empty state still leads with ① Scan.

## Full-console multi-export ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Active case context** (full console Scan/Findings/Inventory): one strong export primary (SARIF or Inventory JSON); secondary formats and History live under **···** — matches guided-simple handoff density.
- **History** full pipeline export: **Export SARIF** strong; HTML / JSON / IR under **···** (simple path already did this in #224).
- **Findings** full Export & IOC card: **Export SARIF** + **Copy filtered IOCs** stay visible; HTML/JSON/IR and extra IOC actions under **···**.
- **Home** full-console report export strip uses the same SARIF + **···** pattern.
- Intentional multi-control folds (Note editor, More filters, Expert options, sidebar More tools) stay as CollapsingHeader.

## Full-console next-actions / nudge / bulk ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Home** full Next actions: **Quick IR scan** is the sole strong launch; scenario chips live under **Scenarios…**; Findings / Inventory / History / monitoring / threat package / keyboard map under **···**.
- **Post-scan nudge** (full console): one strong next step (Findings when open>0, else SARIF); HTML export and Dismiss under **···** (aligned with simple #220).
- **Findings** bulk triage: Select visible + **Confirm** stay primary; Clear / FP / Suppress / Reopen under **···**.
- **Hosts** full mode: per-row Allow/copy sample under **···**; bulk toolbar keeps Select + Bulk allow strong with Clear/Copy under **···**.
- Multi-control surfaces (note editor, filters, expert options) remain CollapsingHeader by design.

## History / Findings empty / Intel / Scan / Chrome ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **History** full case library: Refresh moves under **···**. Selected-case full path uses one strong next step (Open findings when open>0, else Export SARIF); note + more handoff stay under CollapsingHeader.
- **Findings** empty (full console): ① Go to New Scan remains the only strong CTA; History / Intel / continuous monitoring under **···**.
- **Intel** tools body: **Update rules** and **Custom rules** stay visible primaries; package pop-out, allowlist, and go-scan live under **···**; full monitoring handoff uses **···** instead of a More fold.
- **Scan** full “More tools” fold: **Update rules** primary; threat package / add rules / allowlist / language under **···**.
- **Chrome** full sidebar: former Display CollapsingHeader becomes a compact **···** for language + log (L shortcut unchanged).

## Hosts empty / Settings monitor / Intel handoff / History CLI ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Hosts** empty (full console): ① Go to New Scan remains the only strong CTA; History / Findings / continuous monitoring / latest monitor case live under **···** (parity with Findings empty #228).
- **Settings** continuous monitoring: **Add job** is the sole strong primary in both simple and full; refresh + due tick always under **···**. Full-mode three-line CLI monospace wall moves into a compact **CLI…** menu.
- **Intel** full monitoring handoff: **Open continuous monitoring** strong; Dashboard/History recovery and CLI hint under **···** (matches simple #225 pattern).
- **History** full case library: former CLI CollapsingHeader becomes **CLI…** so the case list is not capped by an optional fold.
- **Scan** simple more-options strip: **Load IR packs** is the emphasized pack action (depth + expert fold unchanged).

## Findings full triage / Settings profile / Scan clean / Dashboard / Hosts export ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Findings** full evidence triage matches guided simple: only **F / B / S** are strong (size 15); **Reopen O / Copy domain / Copy URL** live under **···** (keys still work).
- **Settings** full default profile: shows current profile + compact **Change…** (no horizontal selectable wall); CLI command examples under **CLI…**.
- **Scan** clean/no-hits full empty path: empty-state **Open Findings** remains the primary; continuous monitoring and History handoff under **···**.
- **Dashboard** priority queue: **Open full queue** stays; **High+ only** under **···**; former dual CLI monospace lines under **CLI…**.
- **Hosts** full bulk export: **Export JSON** strong; **Export CSV** under **···** (parity with simple #221).

## Settings API/Appearance / Scan preview / Dashboard packs ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Settings** Local API: **Start local API** is the sole strong primary in both simple and full; **Probe health** and feature help live under **···**.
- **Settings** Appearance (full): density/zoom stay under their fold; **F1 keyboard map** and **Show welcome wizard again** move under **···** so they do not peer-pressure the mode toggles.
- **Scan** full-console hit list: unbounded scroll preview becomes a capped (8) optional **CollapsingHeader** with a strong **Open Findings** CTA (matches simple preview discipline).
- **Dashboard** packs fold: pack CLI hint under compact **CLI…**.
- **Scan** secondary controls: **Show/Hide advanced** is a small recovery control, not a full-size peer button.

## History row / Intel strip / Findings reclaim / Dashboard monitor ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **History** case rows: **Open** is the only inline primary for both simple and full; **Edit note / compare L-R / Delete** move under a compact **···** menu (full no longer shows a delete peer button).
- **Intel** optional skip strip: full console matches simple — **① Go to Scan** sole strong; **② Findings / Packs** under **···**.
- **Findings** Export & IOC advanced: **Reclaim report memory** is maintenance under **···**; former always-visible CLI helper line becomes **CLI…**.
- **Dashboard** continuous monitoring posture starts **collapsed** even when jobs exist (title shows job count when mon_jobs>0) so the daily two-column queue/actions stay first.

## Dialog toolbars / pack catalog / History compare ··· residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Threat package** dialog: **Update from sources** sole strong; local/import-path verify under **···**; Import/Export path rows keep one strong action each.
- **Allowlist** and **Custom rules** dialogs: **Save** sole strong; New / Delete selected under **···**.
- **Pack catalog** picker: **Apply IR recommended** strong beside combos; Clear packs and Open Scan advanced under **···**.
- **History** case compare: full console no longer ends with a full-width Case compare card — uses **Case compare…** menu (same as simple #224 spirit). Compare button inside the form is strong.


## Scan advanced multi-card collapse · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Scan** full advanced panel: six topic groups (Render / DNS / External / Baseline / Packs / Heuristics) open as **collapsed** headers by default.
- Expanding advanced no longer dumps a wall of section cards; analysts open only the topic they need.
- Helper text and the collapsed-advanced hint under Show advanced reflect “topics folded”.

## Findings full filters + Settings more-cards collapse · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Findings** full console: filter wall becomes collapsed topics — Status & placement stays open; Severity, Source tags, Export & IOC, Bulk triage start closed.
- **Settings → More settings**: Safety defaults stay open when the fold is expanded; Default profile, Local API, Continuous monitoring start collapsed so opening More settings is not a four-card wall.
- Guided simple Findings strip (Open/All + More filters) is unchanged.

## Dashboard priority/export + Inventory posture collapse · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Dashboard** full: priority queue title shows open count and starts collapsed when open=0; **Export handoff**, cold monitor handoff, and **Open by severity** are optional folds under Next actions.
- **Dashboard** More (packs · pipeline): packs and pipeline are nested collapsed headers (not always-open section cards).
- **Inventory**: posture KPIs collapse on clean full-console lists; host list stays the open primary surface. Simple Host posture path unchanged.

## History library/list/import + Intel overview packs/ops collapse · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **History** full: path/refresh meta under a collapsed **Case library** fold; **Case list** and **Active handoff** stay the open primary surfaces.
- **History** import is an optional collapsed fold (not an always-open section card).
- **Intel** overview: threat package health stays open for **Update rules**; Detection-as-Data packs and custom/allowlist ops start collapsed so the optional page is not a three-card wall.

## Findings evidence density/timeline + Scan readiness collapse · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Findings** evidence pane: **Finding summary** stays open; **Evidence density** and **Evidence timeline** start collapsed so triage is not buried under SOC cards.
- **Scan** full readiness: Detection-as-Data fold auto-collapses when authorization and packs are already configured (re-scan calm).
- **Active case context** (full): header shows open count and can fold when there is no open work and no case id.

## Post-scan nudge / failure + package secondary folds · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Scan** post-scan nudge stays default-open for the single next CTA but can fold so operators re-focus on auth/URL without a permanent banner wall.
- **Scan** failure recovery remains Retry-primary and is foldable after reading the error.
- **Threat package** dialog/panel: Update from sources stays the open primary; enterprise signing, import/export, enterprise sources, and source records start collapsed.

## Welcome language fold + sidebar shortcuts + Settings language collapse · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Welcome** modal is map + one **① Start Scan** button; language joins Full console / Skip under **···**.
- **Full sidebar**: permanent shortcut legend becomes a collapsed **Shortcuts (optional)** fold (F1 still works).
- **Settings**: Language starts collapsed so Daily path and Appearance remain the first decisions.

## Full status-bar idle chrome quieting · residual (Phase D+++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++++)
- **Full console status bar** no longer shows Pages:0 / Links:0 / Suspicious:0 / API:-- / Mon:0/0 on a cold idle desktop.
- Pages/Links appear during or after real scan work; open/suspicious pill returns when open>0 or scanning.
- API and Mon chips appear only when the local API is running or monitor jobs exist (same relevance gate as guided simple).

## Scan Advanced / Scan Tab / Intel overview folds (v3 #250)
- **Scan Advanced**: Render/DNS/External/Baseline CLI maps and pack strategy/path/signature tips start collapsed under **CLI notes / Pack strategy / Path / Signature (optional)** so controls stay primary when a topic is expanded.
- **Scan** full Authorization card: long Tab-order helper under **Tab order notes (optional)**.
- **Intel** full overview: intro line under **Overview notes (optional)**; scenario chip explainers under **Scenario notes (optional)** (chips remain visible).
- Pattern: one strong primary per surface; long CLI/education text never peers with daily actions.

## Findings filters / case context / Settings / export tip folds (v3 #251)
- **Findings filters**: H/I/HI queue-mark legend and pack-rule education start collapsed under optional notes (filters remain primary).
- **Case context** (Scan/Findings/Inventory): long SARIF/monitor helper under **Case notes (optional)**; ③ Export SARIF stays the strong action.
- **Settings**: full-mode behavior blurb and Local API Token storage tip under optional folds.
- **Findings** simple timeline tip, **Home** export path tip, and **export success** next-step tip fold so ①②③ CTAs dominate.

## History handoff / triage / export tip folds (v3 #252)
- **History handoff**: short SARIF preference intro under **Handoff notes (optional)**; ③ Export SARIF stays primary.
- **Findings** simple triage education and open=0 export path tip start collapsed.
- **Inventory** simple allow/export path tip, plus History/Home export-fail tips, under optional folds.
- **Settings** cold Daily path tip + full language-scope note under optional folds.

## Scan depth/auth + evidence + History compare folds (v3 #253)
- **Scan** simple More options: depth guidance under **Depth notes (optional)**; Load IR remains strong.
- **Scan** full Authorization card: policy_audit parity tip under **Authorization notes (optional)** (cold/simple step tips stay open).
- **Findings evidence**: empty-queue key legend + simple reading tip under optional folds.
- **History**: empty monitor filter tip + compare purpose under optional folds; Compare button stays primary.

## Monitor / History / Intel / Inventory / Scan recovery tip folds (v3 #254)
- **Dashboard monitor** + **Settings monitor**: path/auth/list tips under **Monitor notes (optional)**; Add job / job list stay primary.
- **History** selected-case handoff tip under optional fold; strong Open findings / Export SARIF remains.
- **Intel cold**: rule-tools tip folded; **① Go to Scan** sole strong.
- **Inventory** full red-border priority tip folded; **② Open Findings** stays strong when present.
- **Scan**: failure troubleshooting, post-scan nudge, and live-progress tips under optional folds (Retry / primary next / Stop stay primary).
- **Home** open-queue triage tip folded under optional notes.

## Home / Findings open=0 / Scan unlocked / Welcome detail folds (v3 #255)
- **Home**: keep pure-cold short tip open; unlocked path tip + post-export full-console unlock under optional folds.
- **Findings** open=0: long SARIF education under **Export tip (optional)**; ③ Export remains strong.
- **Scan** unlocked simple: three-step tip folded; cold single-step tips remain open for first-open clarity.
- **Welcome**: map + ① Start Scan primary; detail under **What now (optional)**; language/Full/Skip stay under ···.

## Settings / case binding / Dashboard queue / F1 / Findings empty folds (v3 #256)
- **Settings** full: keyboard strip under **Shortcuts (optional)** so Daily path CTA leads.
- **Case context**: unbound-case education under **Case binding notes (optional)**; ③ Export stays primary.
- **Dashboard** priority queue: click-to-triage tip folded; rows remain the interaction surface.
- **F1 simple**: full-console help path under optional fold.
- **Findings empty evidence**: **Select first open** is sole strong; how-to under optional notes (simple + full).

## History list / Settings density / Dashboard empty / Findings tip / Scan expert folds (v3 #257)
- **History** full list: long Open/Mon/CLI education under **List notes (optional)**; case rows remain primary.
- **Settings** Appearance: compact + zoom checkboxes stay; combined density/scale education nested under optional notes.
- **Dashboard** empty priority queue: no-scan / no-open tips under **Empty queue notes (optional)**.
- **Findings**: first-entry triage map under **Triage path (optional)** (queue + F/B/S stay primary).
- **Scan** simple Expert fold: intro line nested under **Expert notes (optional)**.

## Settings nested safety/profile/API/monitor notes + Scan advanced map (v3 #258)
- **Settings Safety**: checkbox primary; private-redirect + auth CLI education under **Safety notes (optional)**.
- **Settings Profile / Local API / Monitor**: short intros under nested optional folds; Change… / Start / Add job stay primary.
- **Scan** full secondary strip: when advanced collapsed, topic map under **Advanced topics (optional)** (Show advanced remains recovery control).

## Findings empty cleanup + Settings monitor help fold (v3 #259)
- **Findings evidence** empty full pane: drop dead duplicate block left from earlier progressive-disclosure patch.
- **Settings Monitor**: long Continuous monitoring feature help under **Monitor help (optional)** so Add job / refresh··· remain the calm surface.

## Dashboard pack path fold + Settings Appearance polish (v3 #260)
- **Dashboard** packs: short intro under **Pack notes (optional)**; set/empty pills + catalog remain primary; full path strings under **Path details (optional)**.
- **Settings** Appearance (full): density/zoom + F1/welcome ··· structure re-indented for readable progressive disclosure (no behavior change).

## Settings More-settings map fold + Safety polish (v3 #261)
- **Settings → More settings**: section map moves under **More settings notes (optional)** so Safety / profile / API / monitor cards lead.
- **Safety defaults**: structure re-indented; private-redirect checkbox primary; education stays under **Safety notes (optional)**.

## Cold-start helper folds + Settings primary-first (v3 #262)
- **Home pure cold**: aftermath tip under **First-open notes (optional)**; recipe + ① Go to Scan stay open.
- **Scan cold simple**: step tip under **Step tip (optional)**; step title + controls stay primary.
- **Settings → Profile / Local API / Monitor**: primary controls lead; education folds after (parity Safety #261).

## History handoff/compare primary-first + Intel pack notes (v3 #263)
- **History handoff**: ③ Export SARIF and secondary tools first; **Handoff notes (optional)** after.
- **History compare**: Left/Right IDs + Compare first; **Compare notes (optional)** after.
- **Intel packs**: Extract/Heuristic status pills first; education under **Pack notes (optional)**.

## History import primary-first + Findings filter notes (v3 #264)
- **History import**: path + Import first; **Import notes (optional)** after.
- **Findings full filters**: status/severity topics first; **Filter notes (optional)** after controls.

## Case context export primary-first + Scan advanced notes (v3 #265)
- **Active case context (full)**: export CTAs first; **Case notes (optional)** after.
- **Scan advanced**: topic cards (Render/DNS/…) first; **Advanced notes (optional)** after topics.

## History / Intel / Dashboard / Inventory notes after controls (v3 #266)
- **History list (full)**: Open rows first; **List notes (optional)** after.
- **Intel overview (full)**: Threat DB + Update rules first; **Overview notes (optional)** after.
- **Dashboard priority queue**: rows + Open full queue first; **Queue action notes (optional)** after.
- **Inventory host list**: host rows first; **Host priority notes (optional)** after list when open risk remains.

## Findings empty shorter / allowlist path fold / quieter hovers / evidence CLI fold (v3 #281)
- Findings full empty shorter multi under ···
- Allowlist path/file optional fold
- Monitor/export hovers quieter
- Evidence CLI only under Timeline CLI fold

## Scan empty quieter / clean muted / Intel monitor fold / empty bodies shorter / case notes shorter (v3 #280)
- Scan empty simple points up to auth/URL/Scan controls
- Scan clean result muted
- Intel monitor handoff default closed; CTA first
- History/Inventory full empty shorter
- Case notes shorter under optional fold

## Home empty quieter / fill-posture fold / clean status fold / package Update-first / empty bodies shorter (v3 #279)
- Home empty simple: Tap ① Go to Scan only
- Cases without report: Fill posture optional fold
- Home clean status under Export notes
- Package: Update primary; metadata folded
- Simple empty bodies shorter on Findings/History/Inventory

## Home state header / Settings warm map fold / post-scan status fold / clean handoff / empty log (v3 #278)
- Home simple subtitle is state-aware Next (not permanent ①②③ map)
- Settings warm daily map under optional notes
- Post-scan nudge status under Next-step notes
- Findings clean summary under Handoff tip
- Empty log: No events yet

## Settings/Intel notes fold / empty multi-body fold / case strip CTA first (v3 #277)
- Settings cold: daily CTA open; recipe under Daily path notes
- Intel cold: ① CTA open; rule tools notes folded
- empty_state multi-line body under ···; single line stays open
- Scan case strip: next action first; provenance after

## Home recipe fold / sidebar scan quiet / Findings density fold / Scan header quieter (v3 #276)
- Home: **① Go to Scan** open; recipe/path under optional First-open / Path notes
- Simple sidebar: Scanning… only; metrics on hover
- Findings full: filtered+open open; density counters folded
- Scan simple header: **Next · ① auth / URL / Scan**

## Welcome recipe fold / live metrics fold / scenario chips / simple rec muted (v3 #275)
- Welcome modal: **① Start Scan** + ··· open; three-step recipe under **Three-step path (optional)**
- Live scan: spinner/stage/elapsed only open; metrics+URL+notes under **Progress details (optional)**
- Scenario launch chips before muted caption
- Findings simple: recommendation muted; F/B/S remain primary

## History handoff / Inventory metrics / cold subtitles quieter (v3 #274)

- History handoff: CTAs first; case id muted after
- Inventory host rows: actions first; metrics after samples
- Home scanning status muted; cold headers use Next · ① Scan
- Intel cold header tip removed; ① card carries the cue

## Export-fail Retry / Home open / Inventory host CTA first (v3 #273)

- Findings/History export-fail: ③ Retry first; error detail muted after
- Home open work: ② Open Findings first; posture muted after
- Inventory host rows: ② View findings first; sample URLs after

## Welcome / clean / failure Retry CTA first (v3 #272)

- Welcome: ① Start Scan first; three-step map muted after
- Findings clean: export/success CTAs first; summary muted after
- Home clean/triaged: ③ Export first; status muted after
- Home export-fail + Scan failure: Retry first; error detail after

## Settings/Intel/nudge/export CTA before education (v3 #271)

- Settings Daily path: primary CTA first; recipe muted after
- Intel cold: ① Go to Scan first; rules tip after
- Scan nudge: next-step button first; status copy after
- Export success: ① Scan next first; Exported path after

## Home CTA / empty_state / monitor notes after primary (v3 #270)

- Home cold: ① CTA first; recipe muted after; optional first-open notes
- Home open: ② CTA before priority list
- Dashboard monitor: Manage/Authorize primary first; path/notes after
- Case context: binding notes after export controls
- empty_state widget: primary button before body education lines

## Scan step / Findings filter / History monitor / Intel overview notes after controls (v3 #269)

- Scan: auth/URL/Scan controls first; step/authorization notes optional after
- Findings filters: advanced topics first; Filter notes after
- History monitor: toolbar first; empty-monitor tip after row
- Intel overview: threat/packs/ops first; Overview notes after

## Findings export / Scan pack / Inventory posture / Timeline notes after controls (v3 #268)

- Findings open=0: ③ Export SARIF primary first; Export tip optional after CTA
- Scan advanced packs: path fields + catalog first; Pack strategy / Path notes after
- Inventory posture: toolbar + ② first; Host priority notes after
- Evidence timeline: step rows first; Timeline notes after steps

## Settings more-map / Intel scenario / Dashboard monitor notes after controls (v3 #267)
- **Settings → More settings**: Safety/profile/API/monitor cards first; **More settings notes (optional)** after.
- **Intel packs**: scenario chips/catalog (and Go to Scan in simple) first; **Scenario notes (optional)** after.
- **Dashboard monitor**: job rows first when present; **Monitor notes (optional)** after.

## Custom-rules path / handoff CTA / export notes quieter (v3 #282)

- Custom rules dialog: package path/schema under **Package path (optional)**; list + Save primary
- History handoff full: case-pack path + Export first; schema/CLI under nested notes
- Findings filters: shorter SARIF hover + export/filter/bulk notes
- History tools: quieter monitor-origin tips + compare notes
- Settings Local API: single **API notes** fold; shorter feature help for API/monitor

## Intel monitor / live tip / evidence empty quieter (v3 #283)

- Intel monitor: path education under **Monitor path notes (optional)** after controls
- Pipeline live metrics: tip under **Live scan tip (optional)**
- Findings empty: single **How-to notes** fold (keys merged)
- Home cold recipe helpers shorter; case binding notes shorter; Advanced notes shorter

## Full empty maps / headers quieter (v3 #284)

- Full-console Findings/History/Inventory/Scan empty: one short path line (no multi-line SOC wall)
- Findings + Scan headers drop CLI-parity chrome from open subtitle
- Intel pack note shorter; scenario CLI tips merged to one helper
- Scan monitor hover + Tab/auth + Settings cold notes quieter

## Home empty / offline CLI quieter (v3 #285)

- Home full empty: one short ①②③ path (no multi-line SOC wall)
- Offline CLI tips: short CollapsingHeader with 3 monospace lines + PACKS.md pointer
- Post-scan nudge full status quieter; handoff pipeline notes shorter; clean-export helper shorter

## Settings safety / readiness / compare quieter (v3 #286)

- Settings safety: shorter private-redirect + auth notes; quieter jump-to-findings hover
- Scan readiness + Advanced packs: shorter pack/module/HMAC tips (PACKS.md for detail)
- History compare: single note (CLI inline); Home export notes merged; Intel cold tip shorter

## F1 simple help / handoff notes quieter (v3 #287)

- F1 (guided simple): short daily path ①②③ + keys only — no residual changelog wall
- History handoff full: one **Handoff notes** fold (CLI inline); quieter SARIF hover
- History import: one **Import notes** fold (CLI inline in full mode)

## CLI `gui --help` calm map (v3 #288)

- `blacklink-scanner gui --help` is a short operator guide: daily ①②③, keys (F1), monitor/export, CLI twins.
- No residual changelog dump; full history lives in `docs/IMPLEMENTATION-v2-progress.md`.

