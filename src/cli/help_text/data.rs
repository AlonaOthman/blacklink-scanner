//! Data / custom / allow / heuristic-pack help bodies.
use super::super::Lang;

pub(crate) fn help_data(lang: Lang) -> &'static str {
    lang.t(r#"
管理本地 .bltip 威胁情报包

用法:
  blacklink-scanner data <命令>

命令:
  update      从内置互联网源更新规则库
  status      显示本地规则包状态
  export      导出 .bltip 规则包
  import      导入 .bltip 规则包
  verify      校验 .bltip 完整性/签名
  cleanup     清理过期规则
  custom      管理添加规则
  allow       管理白名单
  enterprise  从企业源配置导入授权情报
  heuristic-pack  签名/校验声明式启发式规则包

资源与延迟（GUI 对齐；详见 features）: 扫描约 4FPS · 活动约 500ms · 空闲约 3s · 日志简约120/完整400 · 缓存回收约每 16 页 · 进度约每 8 页 · Findings 可释放证据内存 · 紧凑布局降低绘制负荷
"#,
        r#"
Manage the local .bltip threat package

Usage:
  blacklink-scanner data <COMMAND>

Commands:
  update      Update from built-in online sources
  status      Show local package status
  export      Export a .bltip package
  import      Import a .bltip package
  verify      Verify package integrity/signature
  cleanup     Remove expired rules
  custom      Manage custom rules
  allow       Manage enterprise allowlist
  enterprise  Import authorized enterprise intelligence sources
  heuristic-pack  Sign/verify declarative heuristic-pack JSON

Resources & latency (GUI-aligned; see features): ~4FPS scan · ~500ms active · ~3s idle · log Simple120/Full400 · mid-scan recycle ~16 pages · progress every ~8 pages · free evidence memory · compact layout lowers draw load
"#,
    )
}

pub(crate) fn help_data_update(lang: Lang) -> &'static str {
    lang.t("从内置互联网源更新本地 .bltip 规则包\n\n用法:\n  blacklink-scanner data update\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Update the local .bltip package from built-in online sources\n\nUsage:\n  blacklink-scanner data update\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_status(lang: Lang) -> &'static str {
    lang.t("显示本地 .bltip 规则包状态\n\n用法:\n  blacklink-scanner data status\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Show local .bltip package status\n\nUsage:\n  blacklink-scanner data status\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_export(lang: Lang) -> &'static str {
    lang.t("导出本地 .bltip 规则包\n\n用法:\n  blacklink-scanner data export -o <FILE.bltip> [--signing-key <KEYFILE>]\n\n选项:\n  -o, --output <FILE>        导出路径，默认 blacklink-threat-intel.bltip\n  --signing-key <KEYFILE>    可选 HMAC 密钥文件；也可用环境变量 BLACKLINK_TIP_SIGNING_KEY\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Export the local .bltip package\n\nUsage:\n  blacklink-scanner data export -o <FILE.bltip> [--signing-key <KEYFILE>]\n\nOptions:\n  -o, --output <FILE>        Export path, default blacklink-threat-intel.bltip\n  --signing-key <KEYFILE>    Optional HMAC key file; or env BLACKLINK_TIP_SIGNING_KEY\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_import(lang: Lang) -> &'static str {
    lang.t("导入 .bltip 规则包\n\n用法:\n  blacklink-scanner data import <FILE.bltip> [--signing-key <KEYFILE>] [--require-signature]\n\n选项:\n  --signing-key <KEYFILE>    可选 HMAC 校验密钥；也可用环境变量 BLACKLINK_TIP_SIGNING_KEY\n  --require-signature        要求包必须带有效签名（企业门禁）\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Import a .bltip package\n\nUsage:\n  blacklink-scanner data import <FILE.bltip> [--signing-key <KEYFILE>] [--require-signature]\n\nOptions:\n  --signing-key <KEYFILE>    Optional HMAC verify key; or env BLACKLINK_TIP_SIGNING_KEY\n  --require-signature        Require a valid package signature (enterprise gate)\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_verify(lang: Lang) -> &'static str {
    lang.t("校验 .bltip 规则包完整性与可选 HMAC 签名\n\n用法:\n  blacklink-scanner data verify [-f <FILE.bltip>] [--signing-key <KEYFILE>] [--require-signature]\n\n说明:\n  不指定 -f 时校验本地 blacklist.bltip\n  始终检查 payload_sha256；提供密钥时校验 HMAC-SHA256\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Verify .bltip package integrity and optional HMAC signature\n\nUsage:\n  blacklink-scanner data verify [-f <FILE.bltip>] [--signing-key <KEYFILE>] [--require-signature]\n\nNotes:\n  Without -f, verifies the local blacklist.bltip\n  Always checks payload_sha256; checks HMAC-SHA256 when a key is provided\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_cleanup(lang: Lang) -> &'static str {
    lang.t("清理过期规则\n\n用法:\n  blacklink-scanner data cleanup\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Remove expired rules\n\nUsage:\n  blacklink-scanner data cleanup\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_custom(lang: Lang) -> &'static str {
    lang.t(r#"
管理添加规则

用法:
  blacklink-scanner data custom <命令>

命令:
  add       添加或更新规则
  remove    删除规则
  list      列出规则

资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存
"#,
        r#"
Manage custom rules

Usage:
  blacklink-scanner data custom <COMMAND>

Commands:
  add       Add or update a custom rule
  remove    Remove a custom rule
  list      List custom rules

Resources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence
"#,
    )
}

pub(crate) fn help_custom_add(lang: Lang) -> &'static str {
    lang.t(r#"
添加或更新规则

用法:
  blacklink-scanner data custom add <INDICATOR> [选项]

选项:
  --threat-type <TYPE>     illegal / phishing / malware / redirect / scam / custom，默认 custom
  --severity <LEVEL>       low / medium / high / critical，默认 high
  --description <TEXT>     分析说明
  --confidence <0.0-1.0>   置信度，默认 1.0

资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存
"#,
        r#"
Add or update a custom rule

Usage:
  blacklink-scanner data custom add <INDICATOR> [OPTIONS]

Options:
  --threat-type <TYPE>     illegal / phishing / malware / redirect / scam / custom, default custom
  --severity <LEVEL>       low / medium / high / critical, default high
  --description <TEXT>     Analyst note
  --confidence <0.0-1.0>   Confidence, default 1.0

Resources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence
"#,
    )
}

pub(crate) fn help_custom_remove(lang: Lang) -> &'static str {
    lang.t("删除规则\n\n用法:\n  blacklink-scanner data custom remove <INDICATOR>\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Remove a custom rule\n\nUsage:\n  blacklink-scanner data custom remove <INDICATOR>\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_custom_list(lang: Lang) -> &'static str {
    lang.t("列出规则\n\n用法:\n  blacklink-scanner data custom list\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "List custom rules\n\nUsage:\n  blacklink-scanner data custom list\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_allow(lang: Lang) -> &'static str {
    lang.t(r#"
管理白名单 .blallow

用法:
  blacklink-scanner data allow <命令>

命令:
  add       添加或更新白名单条目
  remove    删除白名单条目
  list      列出白名单条目

资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存
"#,
        r#"
Manage enterprise .blallow allowlist

Usage:
  blacklink-scanner data allow <COMMAND>

Commands:
  add       Add or update an allowlist entry
  remove    Remove an allowlist entry
  list      List allowlist entries

Resources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence
"#,
    )
}

pub(crate) fn help_allow_add(lang: Lang) -> &'static str {
    lang.t(r#"
添加或更新白名单条目

用法:
  blacklink-scanner data allow add <INDICATOR> [选项]

选项:
  --file <FILE.blallow>    白名单文件，默认在 exe 同目录使用 allowlist.blallow
  --mode <allow|gray>      allow 直接放行；gray 降低置信度但保留告警
  --owner <TEXT>           维护人或团队
  --expires <RFC3339>      过期时间
  --reason <TEXT>          放行原因

资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存
"#,
        r#"
Add or update an allowlist entry

Usage:
  blacklink-scanner data allow add <INDICATOR> [OPTIONS]

Options:
  --file <FILE.blallow>    Allowlist file, default allowlist.blallow beside the exe
  --mode <allow|gray>      allow suppresses; gray lowers confidence but keeps findings
  --owner <TEXT>           Maintainer or owning team
  --expires <RFC3339>      Expiration time
  --reason <TEXT>          Allow reason

Resources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence
"#,
    )
}

pub(crate) fn help_allow_remove(lang: Lang) -> &'static str {
    lang.t("删除白名单条目\n\n用法:\n  blacklink-scanner data allow remove <INDICATOR> [--file <FILE.blallow>]\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Remove an allowlist entry\n\nUsage:\n  blacklink-scanner data allow remove <INDICATOR> [--file <FILE.blallow>]\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_allow_list(lang: Lang) -> &'static str {
    lang.t("列出白名单条目\n\n用法:\n  blacklink-scanner data allow list [--file <FILE.blallow>]\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "List allowlist entries\n\nUsage:\n  blacklink-scanner data allow list [--file <FILE.blallow>]\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_enterprise(lang: Lang) -> &'static str {
    lang.t("从企业源配置导入授权情报\n\n用法:\n  blacklink-scanner data enterprise update --config sources.blsrc\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Import authorized enterprise intelligence sources\n\nUsage:\n  blacklink-scanner data enterprise update --config sources.blsrc\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_heuristic_pack(lang: Lang) -> &'static str {
    lang.t("\u{7ba1}\u{7406}\u{58f0}\u{660e}\u{5f0f}\u{542f}\u{53d1}\u{5f0f}\u{89c4}\u{5219}\u{5305}\u{ff08}blacklink.heuristic-pack.v1\u{ff09}\u{5b8c}\u{6574}\u{6027}\u{4e0e}\u{53ef}\u{9009} HMAC\n\n\u{7528}\u{6cd5}:\n  blacklink-scanner data heuristic-pack <sign|verify> ...\n\n\u{547d}\u{4ee4}:\n  sign    \u{5199}\u{5165} payload_sha256 \u{5e76}\u{53ef}\u{9009}\u{9644}\u{52a0} HMAC-SHA256\n  verify  \u{6821}\u{9a8c}\u{54c8}\u{5e0c}\u{4e0e}\u{53ef}\u{9009}\u{7b7e}\u{540d}\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Manage declarative heuristic-pack integrity and optional HMAC\n\nUsage:\n  blacklink-scanner data heuristic-pack <sign|verify> ...\n\nCommands:\n  sign    Write payload_sha256 and optional HMAC-SHA256\n  verify  Verify hash and optional signature\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_heuristic_pack_sign(lang: Lang) -> &'static str {
    lang.t("\u{7b7e}\u{540d}\u{542f}\u{53d1}\u{5f0f}\u{89c4}\u{5219}\u{5305}\n\n\u{7528}\u{6cd5}:\n  blacklink-scanner data heuristic-pack sign <FILE.json> [-o <OUT.json>] [--signing-key <KEYFILE>]\n\n\u{8bf4}\u{660e}:\n  \u{59cb}\u{7ec8}\u{5199}\u{5165} payload_sha256\u{ff08}\u{89c4}\u{5219}\u{4f53} canonical JSON \u{7684} SHA-256\u{ff09}\n  \u{63d0}\u{4f9b}\u{5bc6}\u{94a5}\u{65f6}\u{9644}\u{52a0} HMAC-SHA256\u{ff08}\u{4e0e} .bltip \u{76f8}\u{540c}\u{7b97}\u{6cd5}\u{ff09}\n  \u{5bc6}\u{94a5}\u{ff1a}--signing-key \u{6216}\u{73af}\u{5883}\u{53d8}\u{91cf} BLACKLINK_HPACK_SIGNING_KEY / BLACKLINK_TIP_SIGNING_KEY\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Sign a heuristic-pack\n\nUsage:\n  blacklink-scanner data heuristic-pack sign <FILE.json> [-o <OUT.json>] [--signing-key <KEYFILE>]\n\nNotes:\n  Always writes payload_sha256 (SHA-256 of canonical rule body)\n  Attaches HMAC-SHA256 when a key is provided (same algorithm as .bltip)\n  Key: --signing-key or env BLACKLINK_HPACK_SIGNING_KEY / BLACKLINK_TIP_SIGNING_KEY\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

pub(crate) fn help_data_heuristic_pack_verify(lang: Lang) -> &'static str {
    lang.t("\u{6821}\u{9a8c}\u{542f}\u{53d1}\u{5f0f}\u{89c4}\u{5219}\u{5305}\n\n\u{7528}\u{6cd5}:\n  blacklink-scanner data heuristic-pack verify <FILE.json> [--signing-key <KEYFILE>] [--require-signature]\n\n\u{8bf4}\u{660e}:\n  \u{6709} payload_sha256 \u{65f6}\u{6821}\u{9a8c}\u{5b8c}\u{6574}\u{6027}\u{ff1b}\u{63d0}\u{4f9b}\u{5bc6}\u{94a5}\u{65f6}\u{6821}\u{9a8c} HMAC\n  --require-signature \u{62d2}\u{7edd}\u{672a}\u{7b7e}\u{540d}\u{6216}\u{7b7e}\u{540d}\u{65e0}\u{6548}\u{7684}\u{5305}\n\n资源与延迟（GUI 对齐）: 约 4FPS/500ms/3s · 日志 120/400 · 缓存约 16 页 · 进度约 8 页 · 可释放证据内存\n",
        "Verify a heuristic-pack\n\nUsage:\n  blacklink-scanner data heuristic-pack verify <FILE.json> [--signing-key <KEYFILE>] [--require-signature]\n\nNotes:\n  Checks payload_sha256 when present; checks HMAC when a key is provided\n  --require-signature rejects unsigned or invalid signatures\n\nResources & latency (GUI-aligned): ~4FPS/~500ms/~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence\n",
    )
}

