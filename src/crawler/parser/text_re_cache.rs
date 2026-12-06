//! Compiled regex cache for JS/CSS/server-inject peels.
//!
//! Extracted from `text.rs` for modular maintainability (#75).
//! Hot extract/expand paths share these LazyLock patterns so multi-stack
//! fixture suites do not recompile dozens of regexes per call.

use regex::Regex;
use std::sync::LazyLock;

pub static SCRIPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<script([^>]*)>(.*?)</script>").unwrap());
pub static JS_QUOTED_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:"|')((?:https?|wss?)://[^"']+|(?:https?:)?//[^"']+|/[^"']+)(?:"|')"#).unwrap()
});
pub static JS_DYNAMIC_PAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:"|')((?:\.{0,2}/)?(?:[A-Za-z0-9._~!$&()*+,;=:@%-]+/)*[A-Za-z0-9._~!$&()*+,;=:@%-]+\.(?:html?|xhtml|php|asp|aspx|jsp|jspx|do|action|shtml|cfm|cgi)(?:\?[^"'<>\\\s]*)?(?:#[^"'<>\\\s]*)?)(?:"|')"#).unwrap()
});
pub static JS_LOCATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?:(?:window|document|self|top|parent)\.)?location(?:\.href)?\s*=\s*["']([^"']+)["']"#,
    )
    .unwrap()
});
pub static JS_CALL_REDIRECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?:(?:window|document|self|top|parent)\.)?location\.(?:assign|replace)\(\s*["']([^"']+)["']\s*\)|(?:window\.)?open\(\s*["']([^"']+)["']"#).unwrap()
});
pub static BARE_ABS_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)(?:https?|wss?)://[^\s"'<>\\)`]+"#).unwrap());
pub static STYLE_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)<style[^>]*>(.*?)</style>"#).unwrap());
pub static CSS_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"url\(["']?([^"')]+)["']?\)"#).unwrap());
pub static CSS_IMPORT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"@import\s+(?:url\()?["']?([^"')\s;]+)["']?\)?"#).unwrap());
pub static CSS_CONTENT_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)content\s*:\s*url\(["']?([^"')]+)["']?\)"#).unwrap());
pub static INLINE_STYLE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"style=["'][^"']*(?:url\(["']?([^"')]+)["']?\)|behavior\s*:\s*url\(["']?([^"')]+)["']?\))[^"']*["']"#).unwrap()
});
pub static HTML_COMMENT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<!--(?:\[if[^\]]*\]>)?(.*?)(?:<!\[endif\])?-->").unwrap());
pub static PAGE_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:^|[\s"'(<>=:;,])((?:\.{0,2}/)?(?:[A-Za-z0-9._~!$&()*+,;=:@%-]+/)*[A-Za-z0-9._~!$&()*+,;=:@%-]+\.(?:html?|xhtml|php|asp|aspx|jsp|jspx|do|action|shtml|cfm|cgi)(?:\?[^"'<>\\\s]*)?(?:#[^"'<>\\\s]*)?)"#).unwrap()
});
pub static ABS_URL_CAPTURE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)((?:https?:)?//[^\s"'<>]+)"#).unwrap());
pub static INJECTED_DUMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:eval\s*\(\s*base64_decode|base64_decode\s*\(|String\.fromCharCode|document\.write\s*\()"#).unwrap()
});
pub static QUOTED_PAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)["']((?:\.{0,2}/)?(?:[A-Za-z0-9._~!$&()*+,;=:@%-]+/)*[A-Za-z0-9._~!$&()*+,;=:@%-]+\.(?:html?|xhtml|php|asp|aspx|jsp|jspx|do|action|shtml|cfm|cgi)(?:\?[^"'<>\\\s]*)?(?:#[^"'<>\\\s]*)?)["']"#).unwrap()
});
pub static RAW_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)((?:https?|wss?)://[^\s"'<>\\)`]+|//[^\s"'<>\\)`]+)"#).unwrap()
});
pub static ESCAPED_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(https?(?::|\\u003a)(?:(?:\\/|\\u002f)){2}[^\s"'<>]+|(?:(?:\\/|\\u002f)){2}[^\s"'<>]+)"#).unwrap()
});
pub static FROM_CHAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)String\.fromCharCode\s*\(\s*((?:0x[0-9a-fA-F]+|\d+)\s*(?:,\s*(?:0x[0-9a-fA-F]+|\d+)\s*)*)\)").unwrap()
});
pub static HEX_ESC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:\\x[0-9a-f]{2}){6,}").unwrap());
pub static UNI_ESC: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)(?:\\u[0-9a-f]{4}){6,}").unwrap());
pub static B64_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:atob|base64_decode|Base64\.decode|window\.atob)\s*\(\s*["']([A-Za-z0-9+/=\s]{12,8000})["']\s*\)"#).unwrap()
});
pub static B64_CALL_ONCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:atob|base64_decode)\s*\(\s*["']([A-Za-z0-9+/=\s]{12,8000})["']\s*\)"#)
        .unwrap()
});
pub static JS_CONCAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)((?:["'][^"']{0,100}["']\s*\+\s*){1,16}["'][^"']{0,120}["'])"#).unwrap()
});
pub static DOC_WRITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:document\.write|document\.writeln|eval)\s*\(\s*["']([^"']{8,500})["']"#)
        .unwrap()
});
pub static GZ_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(gzinflate|gzuncompress|gzdecode)\s*\(\s*(?:base64_decode|atob)\s*\(\s*['"]([A-Za-z0-9+/=\s]{16,4000})['"]\s*\)"#).unwrap()
});
pub static HEX_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:hex2bin\s*\(\s*['"]([0-9a-fA-F]{16,8000})['"]\s*\)|pack\s*\(\s*['"]H\*['"]\s*,\s*['"]([0-9a-fA-F]{16,8000})['"]\s*\))"#).unwrap()
});
pub static ROT13_CALL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)str_rot13\s*\(\s*["']([^"']{8,500})["']\s*\)"#).unwrap());
pub static URI_DECODE_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:unescape|decodeURIComponent|decodeURI)\s*\(\s*['"]([^'"]{12,})['"]\s*\)"#)
        .unwrap()
});
pub static REV_JOIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)["']([A-Za-z0-9._~:/\-?&=%]{8,120})["']\s*\.\s*split\s*\(\s*["']{2}\s*\)\s*\.\s*reverse\s*\(\s*\)\s*\.\s*join\s*\(\s*["']{2}\s*\)"#).unwrap()
});
pub static BARE_REV_TOKEN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"["']([A-Za-z0-9./:_-]{16,160})["']"#).unwrap());
pub static TPL_URL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?s)`((?:https?|wss?)://[^`$]{8,300})`"#).unwrap());
pub static HTML_ENTITY_NUM: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"&#(x?[0-9a-fA-F]+);").unwrap());
pub static EMBEDDED_B64: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)(?:^|[^A-Za-z0-9+/=])([A-Za-z0-9+/]{24,4000}={0,2})(?:$|[^A-Za-z0-9+/=])")
        .unwrap()
});
pub static JS_STR_PIECE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"["']([^"']*)["']"#).unwrap());
pub static BLOB_ABS_URL: LazyLock<Regex> = LazyLock::new(|| {
    // Host requires at least one dot; stop at quotes/spaces and common code delimiters.
    Regex::new(r#"(?i)\b((?:https?|wss?)://(?:[a-z0-9-]+\.)+[a-z]{2,24}(?::\d{2,5})?(?:/[^\s"'<>\\)\]\},;]*)?)"#).unwrap()
});
pub static CHR_RUN: LazyLock<Regex> = LazyLock::new(|| {
    // Decimal or 0xHH, joined by '.' or ',' (PHP SEO loaders).
    Regex::new(r"(?i)(?:chr\s*\(\s*(?:0x[0-9a-fA-F]{1,2}|\d{1,3})\s*\)\s*[.,]\s*){6,}chr\s*\(\s*(?:0x[0-9a-fA-F]{1,2}|\d{1,3})\s*\)").unwrap()
});
pub static CHR_NUM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?i)chr\s*\(\s*(?:0x([0-9a-fA-F]{1,2})|(\d{1,3}))\s*\)").unwrap()
});
/// PHP pack('C*'|c*, 104, 116, ...) / pack("H*", hex) URL rebuild.
pub static PACK_C_BYTES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bpack\s*\(\s*['"]C\*?['"]\s*,\s*((?:\d{1,3}\s*,\s*){6,160}\d{1,3})\s*\)"#)
        .unwrap()
});
pub static PACK_H_STAR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bpack\s*\(\s*['"]H\*['"]\s*,\s*['"]([0-9a-fA-F]{16,8000})['"]\s*\)"#)
        .unwrap()
});
/// Java Base64.getDecoder().decode("...") absolute-URL recovery.
pub static JAVA_B64_DECODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)Base64\.get(?:Mime|Url)?Decoder\s*\(\s*\)\s*\.decode\s*\(\s*["']([A-Za-z0-9+/=\s]{16,4000})["']"#).unwrap()
});
/// PHP convert_uudecode('begin ...') payload recovery (bounded).
pub static CONVERT_UUDECODE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bconvert_uudecode\s*\(\s*['"]([^'"]{24,4000})['"]\s*\)"#).unwrap()
});
/// Cached strrev / implode-join peels (avoid per-call Regex::new).
pub static STRREV_ARG: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\bstrrev\s*\(\s*['"]([^'"]{8,400})['"]\s*\)"#).unwrap());
pub static IMPLODE_JOIN_CHARS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:implode|join)\s*\(\s*['"]['"]\s*,\s*\[\s*((?:['"][^'"]{1,8}['"]\s*,\s*){4,80}['"][^'"]{1,8}['"])\s*\]"#).unwrap()
});
pub static IMPLODE_JOIN_PIECE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"['"]([^'"]+)['"]"#).unwrap());
/// PHP sprintf/vsprintf absolute URL arg.
pub static SPRINTF_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:s|vs)printf\s*\(\s*["']([^"']{0,40}https?://[^"']{8,300})["']"#)
        .unwrap()
});
/// vsprintf("%s", ["https://..."]) array form.
pub static VSPRINTF_ARRAY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bvsprintf\s*\([^\[]{0,80}\[\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// PHP double-quoted \xHH escape runs that rebuild absolute URLs.
pub static PHP_HEX_ESC_RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?i)["']((?:\\x[0-9a-fA-F]{2}){8,200})["']"#).unwrap());
/// Java StringBuilder/StringBuffer .append("https://...")
pub static JAVA_SB_APPEND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:append|insert)\s*\(\s*(?:\d+\s*,\s*)?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});
/// PHP chunk_split(base64...) carrier cue for nested peel (capture inner b64 if present).
pub static CHUNK_SPLIT_B64: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bchunk_split\s*\(\s*["']([A-Za-z0-9+/=\s]{16,4000})["']"#).unwrap()
});

/// PHP array_map("chr", [104,116,...]) URL rebuild (SEO malware).
pub static ARRAY_MAP_CHR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\barray_map\s*\(\s*['"]chr['"]\s*,\s*\[\s*((?:\d{1,3}\s*,\s*){6,120}\d{1,3})\s*\]"#,
    )
    .unwrap()
});
/// Consecutive numeric HTML entities that expand to an absolute URL.
/// Allow optional whitespace between entities (SEO dumps often wrap mid-run).
pub static ENTITY_URL_RUN: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:&#(?:x[0-9a-fA-F]{1,4}|\d{2,3});\s*){12,200}").unwrap());
/// Double-escaped entities (`&amp;#104;` / `&amp;#x68;`) common in CMS text filters / JSON-in-HTML dumps.
pub static ENTITY_URL_RUN_AMP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?:&amp;#(?:x[0-9a-fA-F]{1,4}|\d{2,3});\s*){12,200}").unwrap());
pub static GOOGLEOFF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)<!--\s*googleoff:\s*all\s*-->(.*?)<!--\s*googleon:\s*all\s*-->").unwrap()
});
pub static CMS_MARKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?is)(wp-content|wp-includes|wp_footer|wp_head|joomla|com_content|drupal-settings-json|sites/default/files|functions\.php|timthumb|wp-config|xmlrpc\.php|admin-ajax\.php|elementor|revslider|woocommerce|wp-login\.php|autoload_classmap|pre_option|mu-plugins|uploads/202|app/etc/env\.php|Mage::|Magento\\|magento/module|pub/static|var/cache|shopify|theme\.liquid|cdn\.shopify|Shopify\.|thinkphp|think\\facade|runtime/cache|application/admin|index\.php/admin|prestashop|modules/ps_|opencart|catalog/controller|springframework|RestTemplate|OkHttpClient|FeignClient|DispatcherServlet|application.yml|application.properties|BOOT-INF|WEB-INF/lib|mybatis|discuz|uc_server|source/class|source/function|forum\.php|source/plugin|dedecms|dede/|plus/carbuyaction|templets/default|data/common\.inc|phpcms|phpsso|caches/caches_|api\.php\?op=|empirecms|e/class|e/data|typecho|Z-Blog|zblogphp|ThinkCMF|simplewind|yii\\|Yii::\$app|laravel/framework|artisan|nopCommerce|Nop\.Core|Nop\.Services|OrchardCore|Orchard\.|EngineContext|IHttpClientFactory|RestSharp|Flurl)").unwrap()
});
pub static SVG_HREF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:xlink:href|href)\s*=\s*["']((?:https?:)?//[^"']+|[^"']+\.(?:php|asp|aspx|jsp|html?)[^"']*)["']"#).unwrap()
});
pub static SVG_BLOCK: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<svg\b[^>]*>.*?</svg>").unwrap());
pub static PCT_HTTP: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)https?%3a%2f%2f[a-z0-9%._~\-!$&'()*+,;=:@/?#]+").unwrap());
pub static DATA_HTML: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)data:text/html(?:;charset=[^;,)]+)?(?:;base64)?,([A-Za-z0-9+/=\s%._~\-]+)"#)
        .unwrap()
});
pub static NOSCRIPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<noscript[^>]*>(.*?)</noscript>").unwrap());
/// HTML5 <template> bodies often carry SEO spam / deferred injectors not in the live DOM tree.
pub static HTML_TEMPLATE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?is)<template\b[^>]*>(.*?)</template>").unwrap());
pub static JSON_SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)<script[^>]*type\s*=\s*["'][^"']*(?:json|ld\+json)[^"']*["'][^>]*>(.*?)</script>"#,
    )
    .unwrap()
});
pub static JSON_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)["']((?:\.{0,2}/)?(?:[A-Za-z0-9._~!$&()*+,;=:@%-]+/)*[A-Za-z0-9._~!$&()*+,;=:@%-]+\.(?:html?|xhtml|php|asp|aspx|jsp|jspx|do|action|shtml|cfm|cgi)(?:\?[^"'<>\\\s]*)?(?:#[^"'<>\\\s]*)?)["']"#).unwrap()
});

/// JSON object fields commonly used by app-update / download APIs (authorized IR).
pub static JSON_URL_FIELD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?i)["'](f_file|f_url|download(?:_?url)?|update(?:_?url)?|package(?:_?url)?|apk(?:_?url)?|ipa(?:_?url)?|file(?:_?url)?|pkg(?:_?url)?|install(?:_?url)?|app_url|wgt(?:_?url)?|media_url|video_url|audio_url|src_url|link_url|redirect_url|jump_url|target_url|next_url|href|url|uri|path|src|link)["']\s*:\s*["']([^"']{3,2048})["']"#,
    )
    .unwrap()
});

pub static IMPORT_URLS: LazyLock<[Regex; 2]> = LazyLock::new(|| {
    [
        Regex::new(r#"(?i)\bimport\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]\s*\)"#).unwrap(),
        Regex::new(r#"(?i)\bimport\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`\s*\)"#).unwrap(),
    ]
});
pub static DOM_SINKS: LazyLock<[Regex; 5]> = LazyLock::new(|| {
    [
        Regex::new(r#"(?i)\.href\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\.src\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)setAttribute\s*\(\s*['"](?:href|src)['"]\s*,\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)insertAdjacentHTML\s*\(\s*['"][^'"]{0,20}['"]\s*,\s*['"]([^'"]{12,500})['"]"#).unwrap(),
        Regex::new(r#"(?i)\.innerHTML\s*=\s*['"]([^'"]{12,500})['"]"#).unwrap(),
    ]
});
/// Network / DOM remote-load sinks used by SEO injectors & malware beacons.
/// Compile many independent static regexes in parallel (enterprise cold-start).
fn compile_regexes_parallel(patterns: &[&str]) -> Vec<Regex> {
    if patterns.is_empty() {
        return Vec::new();
    }
    if patterns.len() < 12 {
        return patterns
            .iter()
            .map(|p| Regex::new(p).expect("static regex compile"))
            .collect();
    }
    let nthreads = std::thread::available_parallelism()
        .map(|n| n.get().clamp(2, 8))
        .unwrap_or(4);
    let chunk_size = (patterns.len() + nthreads - 1) / nthreads;
    std::thread::scope(|scope| {
        let mut handles = Vec::with_capacity(nthreads);
        for chunk in patterns.chunks(chunk_size.max(1)) {
            handles.push(scope.spawn(move || {
                chunk
                    .iter()
                    .map(|p| Regex::new(p).expect("static regex compile"))
                    .collect::<Vec<_>>()
            }));
        }
        let mut out = Vec::with_capacity(patterns.len());
        for h in handles {
            out.extend(h.join().expect("regex compile worker"));
        }
        out
    })
}

/// Array size intentionally explicit for startup cost visibility.
/// Patterns compile in parallel on first use (enterprise cold-start).
pub static NET_SINKS: LazyLock<[Regex; 346]> = LazyLock::new(|| {
    const PATS: [&str; 346] = [
        r#"(?i)\bfetch\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\.open\s*\(\s*['"][A-Za-z]{1,12}['"]\s*,\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)(?:navigator\.)?sendBeacon\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)(?:navigator\.)?sendBeacon\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcache\.add(?:All)?\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcache\.put\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcache\.add(?:All)?\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)(?:new\s+Image\s*\(\s*\)\s*)?\.src\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)new\s+WebSocket\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)new\s+EventSource\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)new\s+WebSocket\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)new\s+EventSource\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)(?:window\.)?showModalDialog\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)(?:window\.)?showModalDialog\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)(?:\$|jQuery)\s*\.\s*(?:get|post|getJSON|ajax)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)(?:\$|jQuery)\s*\.\s*ajax\s*\(\s*\{[^}]{0,200}url\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\baxios\s*\.\s*(?:get|post|put|delete|head|patch|request)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\baxios\s*\(\s*\{[^}]{0,200}url\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)createElement\s*\(\s*['"]script['"]\s*\)[\s\S]{0,80}\.src\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)createElement\s*\(\s*['"](?:link|a|iframe|frame|img|object|embed)['"]\s*\)[\s\S]{0,140}?\.(?:src|href)\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)createElement\s*\(\s*['"](?:link|a|iframe|frame|img|script)['"]\s*\)[\s\S]{0,160}?setAttribute\s*\(\s*['"](?:src|href)['"]\s*,\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)document\s*\.\s*(?:write|writeln)\s*\(\s*['"]([^'"]{0,400}https?://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:setTimeout|setInterval)\s*\(\s*['"]([^'"]{0,400}https?://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:setTimeout|setInterval)\s*\(\s*['"](?:location(?:\.href)?\s*=\s*|window\.open\s*\(\s*)['"]?((?:https?|wss?)://[^'"]{8,300})"#,
        r#"(?i)\bnew\s+Function\s*\(\s*['"]([^'"]{0,400}https?://[^'"]{8,300})['"]"#,
        r#"(?i)\beval\s*\(\s*['"]([^'"]{0,400}https?://[^'"]{8,300})['"]"#,
        r#"(?i)\bnew\s+URL\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:window\.)?open\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bWebAssembly\.(?:instantiateStreaming|instantiate)\s*\(\s*(?:fetch\s*\(\s*)?['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bfetch\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300}\.wasm(?:\?[^'"]*)?)['"]"#,
        r#"(?i)\brequire\.ensure\s*\(\s*\[[^\]]{0,200}['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcreateElementNS\s*\([^,)]{0,80},\s*['"]script['"]\s*\)[\s\S]{0,120}?\.(?:src|href)\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcreateElement\s*\(\s*['"]link['"]\s*\)[\s\S]{0,160}?\.rel\s*=\s*['"](?:modulepreload|prefetch|preload|prerender|dns-prefetch)['"][\s\S]{0,120}?\.href\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcreateElement\s*\(\s*['"]link['"]\s*\)[\s\S]{0,160}?\.href\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"][\s\S]{0,120}?\.rel\s*=\s*['"](?:modulepreload|prefetch|preload|prerender)['"]"#,
        r#"(?i)\b(?:new\s+)?ActiveXObject\s*\(\s*['"][^'"]{0,40}XMLHTTP[^'"]{0,20}['"]\s*\)[\s\S]{0,160}?\.open\s*\(\s*['"][A-Za-z]{3,8}['"]\s*,\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\.(?:src|href)\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]\s*;[\s\S]{0,120}?\.(?:appendChild|insertBefore)\s*\("#,
        r#"(?i)\b(?:GM_xmlhttpRequest|GM\.xmlHttpRequest)\s*\(\s*\{[\s\S]{0,200}?url\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:ofetch|ky)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcaches\.open\s*\([^)]{0,80}\)[\s\S]{0,120}?\.add(?:All)?\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bsuperagent\s*\.\s*(?:get|post|put|delete|patch|head)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:(?:window|document)\.)?location\.(?:assign|replace)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bdangerouslySetInnerHTML\s*=\s*\{\s*\{\s*__html\s*:\s*['"]([^'"]{0,400}https?://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:(?:window|document)\.)?location\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bhistory\.(?:pushState|replaceState)\s*\(\s*[^,]{0,80},\s*[^,]{0,80},\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?is)<meta\b[^>]*http-equiv\s*=\s*["']?refresh["']?[^>]*content\s*=\s*["'][^"']{0,40}url\s*=\s*['"]?(https?://[^"'>\s;]{8,300})"#,
        r#"(?i)\b(?:chrome|browser)\.(?:tabs\.create|runtime\.sendMessage|scripting\.executeScript|scripting\.registerContentScripts)\s*\(\s*\{[\s\S]{0,200}?(?:url|file)\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:self\.)?clients\.openWindow\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bpostMessage\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\.outerHTML\s*=\s*['"]([^'"]{0,400}https?://[^'"]{8,300})['"]"#,
        r#"(?i)\.srcdoc\s*=\s*['"]([^'"]{0,400}https?://[^'"]{8,300})['"]"#,
        r#"(?i)\bfetch\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\s*\.\s*(?:write|writeln)\s*\(\s*`([^`]{0,400}https?://[^`]{8,300})`"#,
        r#"(?i)\bimport\.meta\.env\.[A-Za-z0-9_]+\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bimport\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`\s*\)"#,
        r#"(?i)\b(?:Bun|Deno)\.fetch\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:Bun|Deno)\.fetch\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\biframe\b[\s\S]{0,120}?\.src\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:eval|new\s+Function)\s*\(\s*`([^`]{0,400}https?://[^`]{8,300})`"#,
        r#"(?i)\b(?:document\.)?location\.href\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bsetAttributeNS\s*\(\s*[^,]{0,80},\s*['"](?:href|xlink:href|src)['"]\s*,\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\binsertAdjacentHTML\s*\(\s*['"][^'"]{0,20}['"]\s*,\s*`([^`]{0,400}https?://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+(?:Shared)?Worker\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:chrome|browser)\.tabs\.update\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:chrome|browser)\.tabs\.(?:create|update)\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:(?:window|document|self|top|parent)\.)?location\.(?:assign|replace)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:(?:window|document|self|top|parent)\.)?location(?:\.href)?\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bhistory\.(?:pushState|replaceState)\s*\(\s*[^,]{0,80},\s*[^,]{0,80},\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\brouter\.(?:push|replace|navigate)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bimport\.meta\.resolve\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bimport\.meta\.resolve\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:navigator\.)?share\s*\(\s*\{[\s\S]{0,120}?\burl\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bObject\.defineProperty\s*\(\s*(?:window\.)?location\s*,\s*['"]href['"]\s*,\s*\{[\s\S]{0,120}?value\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bReflect\.set\s*\(\s*(?:window\.)?location\s*,\s*['"]href['"]\s*,\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bURL\.parse\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bnavigation\.navigate\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bglobalThis\.location(?:\.href)?\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:top|parent|self)\.location(?:\.href)?\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:trustedTypes\.)?createScriptURL\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bdocument\.URL\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bnew\s+Request\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bdocument\.documentURI\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:window\.)?name\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bdocument\.baseURI\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bimport\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]\s*\)"#,
        r#"(?i)\b(?:(?:window|document)\.)?location\.origin\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcontentWindow\.location(?:\.href)?\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bObject\.assign\s*\(\s*(?:window\.)?location\s*,\s*\{[\s\S]{0,120}?href\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:contentDocument\.location(?:\.href)?|(?:form|el|node|input|button)\.action)\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:axios\.defaults\.baseURL|(?:ky|ofetch)\.create\s*\(\s*\{[\s\S]{0,160}?(?:baseURL|prefixUrl)\s*:\s*)['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:(?:window|document)\.)?location\.(?:host|hostname)\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bURL\.canParse\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:(?:window|document)\.)?location\.(?:hash|search)\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bky\.extend\s*\(\s*\{[\s\S]{0,160}?(?:prefixUrl|baseURL)\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:navigator\.)?registerProtocolHandler\s*\(\s*['"][^'"]{1,40}['"]\s*,\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:navigator\.)?registerProtocolHandler\s*\(\s*['"][^'"]{1,40}['"]\s*,\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:navigator\.)?registerProtocolHandler\s*\(\s*`[^`]{1,40}`\s*,\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.serviceWorker\.register\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bimport\.meta\.url\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcaches\.match\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bdocument\.domain\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bcaches\.add(?:All)?\s*\(\s*(?:\[\s*)?['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:event\.)?respondWith\s*\(\s*fetch\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bnew\s+Notification\s*\([\s\S]{0,200}?(?:icon|image|badge)\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\b(?:registration\.|self\.|\w+\.)?showNotification\s*\([\s\S]{0,240}?(?:icon|image|badge)\s*:\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?is)<link\b[^>]{0,200}?\brel\s*=\s*["'](?:prefetch|preload)["'][^>]{0,200}?\bhref\s*=\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\.rel\s*=\s*["'](?:prefetch|preload)["'][\s\S]{0,120}?\.href\s*=\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\bnavigator\.share\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?i)\bfetchLater\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)["']urls["']\s*:\s*\[\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?i)\b(?:window\.)?postMessage\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\.replaceWith\s*\(\s*["'`]([^"'`]{0,400}https?://[^"'`]{8,300})["'`]"#,
        r#"(?i)\bnew\s+URL\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\.replaceChildren\s*\(\s*["'`]([^"'`]{0,400}https?://[^"'`]{8,300})["'`]"#,
        r#"(?i)\bnew\s+BroadcastChannel\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\bclients\.matchAll\s*\([\s\S]{0,200}?\.navigate\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?i)\bport[12]\.postMessage\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\bfetch\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']\s*,\s*\{[\s\S]{0,120}?\bkeepalive\s*:"#,
        r#"(?is)\brequestIdleCallback\s*\([\s\S]{0,160}?\bfetch\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\bscheduler\.postTask\s*\([\s\S]{0,160}?\bfetch\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#,
        r#"(?is)\bfetch\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']\s*,\s*\{[\s\S]{0,160}?\bpriority\s*:"#,
        r#"(?is)\bfetch\s*\(\s*`([^`]{0,300}https?://[^`]{8,300})`\s*,\s*\{[\s\S]{0,160}?\bpriority\s*:"#,
        r#"(?is)\bfetch\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']\s*,\s*\{[\s\S]{0,160}?\bcredentials\s*:"#,
        r#"(?is)\bfetch\s*\(\s*`([^`]{0,300}https?://[^`]{8,300})`\s*,\s*\{[\s\S]{0,160}?\bcredentials\s*:"#,
        r#"(?is)\bfetch\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']\s*,\s*\{[\s\S]{0,160}?\bmode\s*:"#,
        r#"(?is)\bfetch\s*\(\s*`([^`]{0,300}https?://[^`]{8,300})`\s*,\s*\{[\s\S]{0,160}?\bmode\s*:"#,
        r#"(?i)\bimport\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bimport\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Audio\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bnew\s+Audio\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Request\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bnew\s+Request\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigation\.navigate\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.setRequestHeader\s*\(\s*[\'"](?:Referer|Origin|Location)[\'"]\s*,\s*[\'"]((?:https?|wss?)://[^\'"]{8,300})[\'"]"#,
        r#"(?i)\.setRequestHeader\s*\(\s*[\'"](?:Referer|Origin|Location)[\'"]\s*,\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.append\s*\(\s*[\'"](?:Referer|Origin|Location)[\'"]\s*,\s*[\'"]((?:https?|wss?)://[^\'"]{8,300})[\'"]"#,
        r#"(?i)\.append\s*\(\s*[\'"](?:Referer|Origin|Location)[\'"]\s*,\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)new\s+Image\s*\(\s*\)\s*\.src\s*=\s*[\'"]((?:https?|wss?)://[^\'"]{8,300})[\'"]"#,
        r#"(?i)new\s+Image\s*\(\s*\)\s*\.src\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:self\.)?clients\.openWindow\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bwindow\.open\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bimportScripts\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+(?:Shared)?Worker\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\baxios\s*\.\s*(?:get|post|put|delete|head|patch|request)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\baxios\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)(?:\$|jQuery)\s*\.\s*(?:get|post|getJSON|ajax)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:GM_xmlhttpRequest|GM\.xmlHttpRequest)\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsuperagent\s*\.\s*(?:get|post|put|delete|patch|head)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bneedle\s*\.\s*(?:get|post|put|delete|patch|head)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#,
        r#"(?i)\bky\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bofetch\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:chrome|browser)\.downloads\.download\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*[\'"]((?:https?|wss?)://[^\'"]{8,300})[\'"]"#,
        r#"(?i)\b(?:chrome|browser)\.downloads\.download\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)(?:navigator\.)?sendBeacon\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:chrome|browser)\.runtime\.sendMessage\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*[\'"]((?:https?|wss?)://[^\'"]{8,300})[\'"]"#,
        r#"(?i)\bhttp\.request\s*\(\s*[\'"]((?:https?|wss?)://[^\'"]{8,300})[\'"]"#,
        r#"(?i)\bhttp\.request\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:chrome|browser)\.tabs\.(?:create|update)\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bHttp\.(?:get|post|request)\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bLinking\.openURL\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bunsafeWindow\s*(?:\[[\'"]location[\'"]\]|\.location)(?:\.href)?\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?location\.assign\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?location\.replace\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?location(?:\.href)?\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.location(?:\.href)?\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:top|self|parent)\.location(?:\.href)?\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:top|self|parent)\.location\.(?:assign|replace)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+WebTransport\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:top|self)\.open\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bmqtt\.connect\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgrpc\.(?:Dial|NewClient)\s*\(\s*`((?:https?|wss?|dns)://[^`]{4,300})`"#,
        r#"(?i)\b(?:InAppBrowser|WebBrowser|Browser)\.(?:open|openBrowserAsync)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:nats|amqp)\.connect\s*\(\s*`((?:https?|wss?|amqp|nats)://[^`]{8,300})`"#,
        r#"(?i)\b(?:shell|nw\.Shell)\.openExternal\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.loadURL\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bURL\.parse\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bURL\.parse\s*\(\s*[\'"]((?:https?|wss?)://[^\'"]{8,300})[\'"]"#,
        r#"(?i)\bnew\s+URL\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Request\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bURL\.canParse\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+FontFace\s*\(\s*[\'"][^\'"]{0,80}[\'"]\s*,\s*[\'"]url\(\s*((?:https?|wss?)://[^\'")]{8,300})"#,
        r#"(?i)\bnew\s+FontFace\s*\(\s*['"][^'"]{0,80}['"]\s*,\s*`url\(\s*((?:https?|wss?)://[^`)]{8,300})`"#,
        r#"(?i)\b(?:new\s+Audio|HTMLAudioElement)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Image\s*\(\s*\)[\s\S]{0,40}?\.src\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcreateElement\s*\(\s*['"]script['"]\s*\)[\s\S]{0,80}?\.src\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.write\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.writeln\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\beval\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsetTimeout\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bFunction\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsetInterval\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bWebAssembly\.instantiateStreaming\s*\(\s*fetch\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bWebAssembly\.compileStreaming\s*\(\s*fetch\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+EventSource\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+WebSocket\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:trustedTypes\.)?createScriptURL\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bSystem\.import\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:trustedTypes\.)?createHTML\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bimportShim\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bglobalThis\.fetch\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bself\.fetch\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bimport\.meta\.resolve\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bURL\.parse\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.share\s*\(\s*\{[\s\S]{0,120}?url\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?open\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Worker\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+SharedWorker\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.serviceWorker\.register\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.serviceWorker\.register\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?reportError\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bconsole\.(?:error|warn)\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bscheduleMicrotask\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bqueueMicrotask\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\brequestIdleCallback\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\brequestAnimationFrame\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.cookie\s*=\s*`[^`]{0,80}((?:https?|wss?)://[^`;]{8,300})"#,
        r#"(?i)\blocalStorage\.setItem\s*\(\s*(?:`[^`]{0,40}`|[\'"][^\'"]{0,40}[\'"])\s*,\s*[`\'"]((?:https?|wss?)://[^`\'"]{8,300})[`\'"]"#,
        r#"(?i)\b(?:window\.)?postMessage\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?postMessage\s*\(\s*\{[\s\S]{0,80}?url\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?location\.href\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.setAttribute\s*\(\s*[\'"]src[\'"]\s*,\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:window\.)?location\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bclients\.openWindow\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+(?:Shared)?Worker\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Audio\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\b(?:video|HTMLVideoElement)?\.src\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.srcdoc\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.share\s*\(\s*\{[\s\S]{0,80}?url\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.poster\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bscheduler\.postTask\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)style\s*\.\s*backgroundImage\s*=\s*`url\(\s*((?:https?|wss?)://[^`)]{8,300})`"#,
        r#"(?i)\bnavigation\.navigate\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\.formAction\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\blaunchQueue\.setConsumer\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.baseURI\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcreateImageBitmap\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)@import\s+(?:url\s*\(\s*)?[\'"`]((?:https?|wss?)://[^\'"`)\s]{8,300})"#,
        r#"(?i)\bReportingObserver\s*\(\s*(?:async\s*)?\(?[^)]{0,40}\)?\s*=>\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bimport\.meta\.glob\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bshowDirectoryPicker\s*\(\s*\{[\s\S]{0,100}?id\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bCSS\.supports\s*\(\s*`[^`]{0,40}`\s*,\s*`(?:url\(\s*)?((?:https?|wss?)://[^`)]{8,300})"#,
        r#"(?i)\bdocument\.adoptedStyleSheets\s*=\s*\[[\s\S]{0,80}?`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+CSSStyleSheet\s*\(\s*\{[\s\S]{0,80}?baseURL\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Request\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bURL\.parse\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bstructuredClone\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bqueueMicrotask\s*\(\s*\(\)\s*=>\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+Response\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcookieStore\.set\s*\(\s*(?:`[^`]{0,40}`|[\'"][^\'"]{0,40}[\'"])\s*,\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bscheduler\.yield\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.locks\.request\s*\(\s*`[^`]{0,40}`\s*,\s*(?:async\s*)?\([^)]{0,20}\)\s*=>\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bPromise\.withResolvers\s*\(\s*\)[\s\S]{0,80}?\.resolve\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.requestStorageAccess\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.startViewTransition\s*\(\s*(?:\(\)\s*=>\s*)?`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.credentials\.store\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.addEventListener\s*\(\s*[\'"]prerenderingchange[\'"]\s*,\s*(?:async\s*)?\(?[^)]{0,40}\)?\s*=>\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bCSS\.registerProperty\s*\(\s*\{[\s\S]{0,100}?syntax\s*:\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnew\s+PerformanceObserver\s*\(\s*(?:async\s*)?\(?[^)]{0,40}\)?\s*=>\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\belementTiming\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigation\.traverseTo\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bCSS\.highlights\.set\s*\(\s*`[^`]{0,40}`\s*,\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.fragmentDirective\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bCSS\.paintWorklet\.addModule\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bimport\.meta\.resolve\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bCSS\.layoutWorklet\.addModule\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.timeline\s*=\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bCSS\.animationWorklet\.addModule\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.hasStorageAccess\s*\(\s*\)[\s\S]{0,60}?\.then\s*\(\s*\(\)\s*=>\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\btrustedTypes\.createPolicy\s*\(\s*`[^`]{0,40}`[\s\S]{0,100}?`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bHTMLScriptElement\.supports\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.append\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdocument\.prepend\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\belement\.before\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\belement\.after\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\belement\.replaceChildren\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsetHTMLUnsafe\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bparseHTMLUnsafe\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bshowPopover\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bhidePopover\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bmoveBefore\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\brequestSubmit\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\breportValidity\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsetCustomValidity\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcheckValidity\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bscrollIntoViewIfNeeded\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bshowOpenFilePicker\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bshowSaveFilePicker\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\battachInternals\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsetFormValue\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.share\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bnavigator\.canShare\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetScreenDetails\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\brequestMIDIAccess\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bqueryLocalFonts\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetDisplayMedia\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetUserMedia\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\benumerateDevices\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsetSinkId\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetSupportedConstraints\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetCapabilities\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bapplyConstraints\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetSettings\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetConstraints\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\btakePhoto\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetPhotoCapabilities\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetPhotoSettings\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgrabFrame\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetTrackSettings\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetTrackCapabilities\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetTrackConstraints\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetAudioTracks\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetVideoTracks\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcaptureStream\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bMediaRecorder\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bImageDecoder\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bVideoFrame\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bAudioData\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bEncodedVideoChunk\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bEncodedAudioChunk\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bVideoDecoder\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bAudioDecoder\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bVideoEncoder\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bAudioEncoder\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\brequestVideoFrameCallback\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetVideoPlaybackQuality\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bOffscreenCanvas\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\btransferFromImageBitmap\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bisConfigSupported\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcopyTo\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\btransferControlToOffscreen\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bconvertToBlob\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcreateImageData\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bputImageData\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetImageData\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bdrawImage\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcreatePattern\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bmeasureText\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcreateLinearGradient\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bcreateRadialGradient\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bfillText\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bstrokeText\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bisPointInPath\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bisPointInStroke\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\btoDataURL\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetTransform\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bsetLineDash\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
        r#"(?i)\bgetLineDash\s*\(\s*`((?:https?|wss?)://[^`]{8,300})`"#,
    ];
    let compiled = compile_regexes_parallel(&PATS);
    compiled
        .try_into()
        .expect("NET_SINKS pattern count mismatch")
});

/// Service worker / classic Worker / importScripts remote script loaders (persistent SEO malware).
pub static SW_WORKER: LazyLock<[Regex; 4]> = LazyLock::new(|| {
    [
        Regex::new(r#"(?i)\bimportScripts\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)navigator\.serviceWorker\.register\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\.serviceWorker\.register\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)new\s+(?:Shared)?Worker\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
    ]
});

/// SPA / webpack / Vite / Next publicPath & remote chunk carriers (compromised static sites).
pub static SPA_PUBLIC_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:__webpack_public_path__|__webpack_require__\s*\.\s*p)\s*=\s*['"]((?:https?:)?//[^'"]{8,300})['"]"#).unwrap()
});
pub static SPA_NEXT_ASSET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)["']assetPrefix["']\s*:\s*["']((?:https?:)?//[^"']{8,300})["']"#).unwrap()
});
pub static SPA_SYSTEM_IMPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(?:^|[^A-Za-z0-9_])System\s*\.\s*import\s*\(\s*['"]((?:https?:)?//[^'"]{8,300})['"]"#).unwrap()
});
pub static SPA_CHUNK_SRC: LazyLock<Regex> = LazyLock::new(|| {
    // s.src = "https://...chunks/..." inside webpack require.e / loaders
    Regex::new(r#"(?i)\.src\s*=\s*['"]((?:https?:)?//[^'"]{8,300}(?:chunk|chunks|static|assets|_next)[^'"]{0,200})['"]"#).unwrap()
});
pub static SPA_JSONP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)webpackJsonp[\s\S]{0,400}['"]((?:https?:)?//[^'"]{8,300})['"]"#).unwrap()
});
pub static SPA_VITE_MAP_URL: LazyLock<Regex> = LazyLock::new(|| {
    // values in vite/rollup-like maps: "main":"https://..."
    Regex::new(r#"(?i)["'][A-Za-z0-9._/-]{1,64}["']\s*:\s*["']((?:https?:)?//[^"']{8,300}\.(?:js|mjs|css)(?:\?[^"']{0,80})?)["']"#).unwrap()
});

/// Client SPA router / History API absolute URL sinks (compromised SPAs).
pub static SPA_ROUTER: LazyLock<[Regex; 10]> = LazyLock::new(|| {
    [
        Regex::new(r#"(?i)(?:window\.)?history\.(?:pushState|replaceState)\s*\(\s*[^,)]{0,80},\s*[^,)]{0,80},\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)(?:this\.)?\$router\.(?:push|replace|go)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\brouter\.(?:push|replace|navigate)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\bnavigate\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\b(?:NextRouter|Router)\.(?:push|replace)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\blocation\.(?:assign|replace)\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        // Classic blackhat SEO redirects (static / compromised CMS pages).
        Regex::new(r#"(?i)(?:window\.)?location(?:\.href)?\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)(?:document|self|top|parent)\.location(?:\.href)?\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\bwindow\.open\s*\(\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
        Regex::new(r#"(?i)\blocation\.href\s*=\s*['"]((?:https?|wss?)://[^'"]{8,300})['"]"#).unwrap(),
    ]
});

/// Shopify / theme liquid remote script loaders.
pub static CMS_LIQUID_SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Shopify\.)?loadScript\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// Magento/Laminas/Zend setUri absolute URL.
pub static CMS_SET_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)->setUri\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// ThinkPHP / Laravel-style Http facade absolute URL.
pub static CMS_HTTP_FACADE: LazyLock<Regex> = LazyLock::new(|| {
    // Match Http::get / think\Http::get / \think\facade\Http::get absolute URLs.
    Regex::new(r#"(?is)(?:\bHttp|think\\facade\\Http|think\\Http|\\think\\facade\\Http|\\think\\Http)::(?:get|post|put|patch|delete|head|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// Tools::redirect / Controller::redirect / $this->redirect absolute.
pub static CMS_REDIRECT_CALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Tools::redirect|Controller::redirect|\$this->redirect)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// WooCommerce / WP remote post with array shape leftovers.
pub static CMS_WP_REMOTE_ARRAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bwp_remote_(?:get|post|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Multi-language remote I/O peels (Python/Node/Go/Ruby/Laravel) — #79.
pub static MLANG_REQUESTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\brequests\.(?:get|post|put|delete|head|request|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static MLANG_URLLIB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\burllib\.request\.urlopen\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static MLANG_HTTPX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhttpx\.(?:get|post|request|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static MLANG_NODE_FETCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:node-fetch|got|axios)\s*(?:\.\s*(?:get|post|put|delete|head|patch|request))?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static MLANG_GO_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhttp\.(?:Get|Post|Head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static MLANG_RUBY_NET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bNet::HTTP\.(?:get|post|get_response|start)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static MLANG_LARAVEL_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    // Http::get("url") and Http::withToken(..)->get("url") / Facades\Http::...
    Regex::new(r#"(?is)(?:Illuminate\\Support\\Facades\\Http|Facades\\Http|\\Http|\bHttp)::(?:get|post|put|patch|delete|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static MLANG_LARAVEL_CHAIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:Illuminate\\Support\\Facades\\Http|Facades\\Http|\\Http|\bHttp)::[A-Za-z_]+\s*\([^;]{0,120}?\)\s*->\s*(?:get|post|put|patch|delete|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// Python aiohttp ClientSession absolute URL peels (require aiohttp/session cue — avoid bare .get FP).
pub static MLANG_PY_AIOHTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:aiohttp(?:\.ClientSession)?|ClientSession|\bsession)\b[\s\S]{0,240}?\.(?:get|post|request|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// Go net/http NewRequest absolute URL (#101).
pub static MLANG_GO_NEW_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhttp\.NewRequest\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// Node.js https/http .get/.request absolute URL (#101).
pub static MLANG_NODE_HTTPS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\brequire\s*\(\s*['"]https?['"]\s*\)[\s\S]{0,100}?\.(?:get|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
/// Node/child_process curl|wget absolute URL (#101).
pub static MLANG_NODE_CHILD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:child_process\.)?(?:exec|execSync|spawn|spawnSync)\s*\(\s*["'](?:curl|wget)[^"']{0,80}(https?://[^"'\s]{8,200})["']"#).unwrap()
});
/// Multi-stack depth peel regexes (#102–#269) — bands in text_re_depth_* (#2131); glob re-export (#2133).
#[path = "text_re_depth.rs"]
mod text_re_depth;
/// Multi-stack depth peel regexes (#102–#269) — modular bands (#2131) re-exported
/// as one product surface (#2133). Prefer glob so cache stays thin; no new patterns.
pub use text_re_depth::*;

/// ES module import maps — remote package URL hijack surface (static/SPA IR).
pub static IMPORT_MAP_SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<script[^>]*type\s*=\s*["'][^"']*importmap[^"']*["'][^>]*>(.*?)</script>"#)
        .unwrap()
});

/// Template-engine absolute URL peels (Thymeleaf / Twig / Blade / FreeMarker / Velocity / Vue bind) — #82.
pub static TPL_THYMELEAF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bth:(?:href|src|action|data-url|utext|text)\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static TPL_THYMELEAF_DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bdata-th-(?:href|src|action)\s*=\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});
pub static TPL_VUE_BIND: LazyLock<Regex> = LazyLock::new(|| {
    // v-bind:href and standalone :href/:src/:to with absolute http(s) only.
    // Prefer v-bind form; also match whitespace-bounded :href (avoid data-th-href false structure).
    Regex::new(r#"(?is)(?:\bv-bind:(?:href|src|action|to)|(?:^|[\s"'])\:(?:href|src|to))\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static TPL_ANGULAR_NG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bng-(?:href|src)\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static TPL_TWIG_ABS: LazyLock<Regex> = LazyLock::new(|| {
    // Twig absolute string literals / path() with full URL leftovers in IR dumps.
    Regex::new(r#"(?is)\{\{\s*["'](https?://[^"']{8,300})["']\s*\}\}"#).unwrap()
});
pub static TPL_BLADE_ABS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\{\{\s*["'](https?://[^"']{8,300})["']\s*\}\}"#).unwrap());
pub static TPL_FREEMARKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:<#(?:assign|local)\s+\w+\s*=\s*["'](https?://[^"']{8,300})["']|\$\{\s*["'](https?://[^"']{8,300})["']\s*\})"#).unwrap()
});
pub static TPL_VELOCITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)#set\s*\(\s*\$\w+\s*=\s*["'](https?://[^"']{8,300})["']\s*\)"#).unwrap()
});
pub static TPL_JSP_INCLUDE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<(?:jsp:include|c:import|c:redirect)\b[^>]{0,200}?\b(?:page|url)\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ASP.NET / classic ASP residual peels (#84).
pub static ASP_SERVER_TRANSFER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bServer\.(?:Transfer|Execute)\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});
pub static ASP_HTML_RAW: LazyLock<Regex> = LazyLock::new(|| {
    // Html.Raw("...https...") and Html.Raw($"...https...") style leftovers.
    Regex::new(r#"(?is)\bHtml\.Raw\s*\(\s*[@$]?["']([^"']{0,400}https?://[^"']{8,300})["']"#)
        .unwrap()
});
pub static ASP_REGISTER_SCRIPT: LazyLock<Regex> = LazyLock::new(|| {
    // Match absolute URL string args near ClientScript/ScriptManager Register* calls.
    Regex::new(r#"(?is)\b(?:ClientScript|Page\.ClientScript|ScriptManager)\.(?:RegisterClientScriptBlock|RegisterStartupScript|RegisterClientScriptInclude|RegisterAsyncPostBackControl)\s*\([\s\S]{0,320}?["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static ASP_RESOLVE_URL: LazyLock<Regex> = LazyLock::new(|| {
    // ResolveUrl/ResolveClientUrl sometimes abused with absolute remote URLs in IR dumps.
    Regex::new(r#"(?is)\b(?:ResolveUrl|ResolveClientUrl|ResolveAbsoluteUrl)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
pub static ASP_LITERAL_TEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Literal|HyperLink)\.(?:Text|NavigateUrl)\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

pub static SERVER_INJECT: LazyLock<Vec<(Regex, String)>> = LazyLock::new(|| {
    let patterns = [
        r#"(?is)eval\s*\(\s*base64_decode\s*\(\s*['"]([A-Za-z0-9+/=\s]{16,4000})['"]\s*\)"#,
        r#"(?is)base64_decode\s*\(\s*['"]([A-Za-z0-9+/=\s]{16,4000})['"]\s*\)"#,
        r#"(?is)gzinflate\s*\(\s*base64_decode\s*\(\s*['"]([A-Za-z0-9+/=\s]{16,4000})['"]\s*\)"#,
        r#"(?is)str_rot13\s*\(\s*['"]([^'"]{8,})['"]\s*\)"#,
        r#"(?is)<%[=]?\s*[^%]{0,240}["'](https?://[^"']+)["']"#,
        r#"(?is)\becho\s+["'](https?://[^"']+)["']"#,
        r#"(?is)\bprint\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)Response\.Write\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bprintf\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)header\s*\(\s*['"]Location:\s*([^'"]+)['"]"#,
        r#"(?is)HttpResponse\.Redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)Response\.Redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)response\.sendRedirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bwp_redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bheader\s*\(\s*["']Refresh:\s*\d+;\s*url=([^"']+)["']"#,
        r#"(?is)Server\.Transfer\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:include|include_once|require|require_once)\s*(?:\(?\s*)["'](https?://[^"']+)["']"#,
        r#"(?is)\bfile_get_contents\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bcurl_init\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bassert\s*\(\s*base64_decode\s*\(\s*['"]([A-Za-z0-9+/=\s]{16,4000})['"]\s*\)"#,
        r#"(?is)Response\.(?:AddHeader|AppendHeader)\s*(?:\(?\s*)["']Location["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)response\.setHeader\s*\(\s*["']Location["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)<c:redirect\b[^>]*\burl\s*=\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bfopen\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\breadfile\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bfile\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bfsockopen\s*\(\s*["']([^"']+)["']"#,
        r#"(?is)curl_setopt\s*\(\s*\$[A-Za-z_][\w]*\s*,\s*CURLOPT_URL\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bgzuncompress\s*\(\s*base64_decode\s*\(\s*['"]([A-Za-z0-9+/=\s]{16,4000})['"]\s*\)"#,
        r#"(?is)\bgzdecode\s*\(\s*base64_decode\s*\(\s*['"]([A-Za-z0-9+/=\s]{16,4000})['"]\s*\)"#,
        r#"(?is)\bhex2bin\s*\(\s*['"]([0-9a-fA-F]{16,8000})['"]\s*\)"#,
        r#"(?is)\bpack\s*\(\s*['"]H\*['"]\s*,\s*['"]([0-9a-fA-F]{16,8000})['"]\s*\)"#,
        r#"(?is)getRequestDispatcher\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)<jsp:forward\b[^>]*\bpage\s*=\s*["'](https?://[^"']+)["']"#,
        r#"(?is)<jsp:include\b[^>]*\bpage\s*=\s*["'](https?://[^"']+)["']"#,
        r#"(?is)Server\.Execute\s*\(\s*["'](https?://[^"']+)["']"#,
        // WP SEO / webshell remote I/O leftovers (sanitized IR)
        r#"(?is)\bfile_put_contents\s*\(\s*[^,)]{0,80},\s*(?:file_get_contents\s*\(\s*)?["'](https?://[^"']+)["']"#,
        r#"(?is)\bcopy\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bwp_remote_(?:get|post|head|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bwp_safe_remote_(?:get|post|head|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:shell_exec|system|passthru|exec)\s*\(\s*["'](?:curl|wget)[^"']{0,60}(https?://[^"'\s]{8,200})["']"#,
        // allow escaped quotes inside body: create_function("", "...\"https://...\"...")
        r#"(?is)\bcreate_function\s*\([^;]{0,280}?(?:\\["']|["'])(https?://[^"'\\]{8,200})(?:\\["']|["'])"#,
        r#"(?is)\bpreg_replace\s*\([^;]{0,280}?(?:\\["']|["'])(https?://[^"'\\]{8,200})(?:\\["']|["'])"#,
        r#"(?is)\b(?:update_option|add_option|update_site_option)\s*\(\s*["'][^"']{0,40}["']\s*,\s*["'](https?://[^"']+)["']"#,
        // Java/JSP URL + RestTemplate style
        r#"(?is)\bnew\s+(?:java\.net\.)?URL\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.(?:getForObject|getForEntity|exchange|postForObject)\s*\(\s*["'](https?://[^"']+)["']"#,
        // Classic ASP WinHTTP / MSXML Open
        r#"(?is)\.Open\s+(?:["'][A-Za-z]{3,8}["']\s*,\s*)?["'](https?://[^"']+)["']"#,
        r#"(?is)\.Open\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        // #44 PHP stream/Soap/HTTP client leftovers
        r#"(?is)\bstream_socket_client\s*\(\s*["'](?:ssl|tls|tcp)://([^"'\s:/]{4,200})(?::\d+)?["']"#,
        r#"(?is)\bstream_socket_client\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:new\s+)?SoapClient\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bsimplexml_load_file\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)->load\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttp::(?:get|post|put|patch|delete|head)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)->(?:get|post|put|patch|delete|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)curl_setopt_array\s*\([^;]{0,500}?CURLOPT_URL\s*=>\s*["'](https?://[^"']+)["']"#,
        // #44 ASP.NET WebClient / HttpClient / WebRequest
        r#"(?is)\.DownloadString\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.DownloadFile\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)WebRequest\.Create\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.GetAsync\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.GetStringAsync\s*\(\s*["'](https?://[^"']+)["']"#,
        // #44 Java Apache HttpClient / URI builders
        r#"(?is)\bnew\s+Http(?:Get|Post|Put|Delete|Head|Patch)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bRequest\.(?:Get|Post)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bURI\.create\s*\(\s*["'](https?://[^"']+)["']"#,
        // #45 WP Requests / SplFileObject + PowerShell download dumps + HttpURLConnection context
        r#"(?is)\bnew\s+SplFileObject\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bRequests::(?:get|post|head|request|delete|put)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:Invoke-WebRequest|Invoke-RestMethod|IWR|IRM)\b[^;\n]{0,160}?-Uri\s+["'](https?://[^"']+)["']"#,
        r#"(?is)\bStart-BitsTransfer\b[^;\n]{0,160}?-Source\s+["'](https?://[^"']+)["']"#,
        // #46 Apache/nginx redirect leftovers + Joomla HTTP client dumps
        r#"(?is)\bRewriteRule\b[^\n]{0,200}(https?://[^\s\[\]"']{8,300})"#,
        r#"(?is)\bRedirect(?:Match)?\b\s+(?:\d{3}\s+|permanent\s+|temp\s+)?(?:\S+\s+)?["']?(https?://[^\s"']{8,300})"#,
        r#"(?is)\breturn\s+\d{3}\s+["']?(https?://[^\s"';]{8,300})"#,
        r#"(?is)\bJ(?:Uri|URI)::(?:getInstance|root|base|current)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bJHttp::(?:get|post|head|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bJFactory::getURI\s*\(\s*["'](https?://[^"']+)["']"#,
        // #47 Drupal HTTP client leftovers
        r#"(?is)\\?Drupal::httpClient\s*\(\s*\)\s*->\s*(?:get|post|head|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\\?Drupal::httpClient\s*\(\s*\)\s*->\s*request\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        // #51 multi-language remote I/O dumps (Python/Node/Go/Ruby webshell leftovers)
        r#"(?is)\brequests\.(?:get|post|put|delete|head|request|patch)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\burllib\.request\.urlopen\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\burlopen\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bhttpx\.(?:get|post|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:aiohttp|http)\.ClientSession\b[\s\S]{0,200}?\.(?:get|post|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bhttp\.Get\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bhttp\.Post\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bNet::HTTP\.(?:get|post|get_response|start)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bopen\s*\(\s*["'](https?://[^"']+)["']\s*(?:,|\))"#,
        r#"(?is)\brequire\s*\(\s*['"]https?['"]\s*\)[\s\S]{0,120}\.get\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bgot\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnode-fetch\s*\(\s*["'](https?://[^"']+)["']"#,
        // #51 ThinkPHP / Laravel remote helpers
        r#"(?is)\b(?:Http|http)::(?:get|post|put|delete|patch|head)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bcurl_exec\s*\(\s*\$[A-Za-z_][\w]*\s*\)[\s\S]{0,200}CURLOPT_URL\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bfile_get_contents\s*\(\s*["'](https?://[^"']+)["']\s*,\s*false\s*,\s*stream_context_create"#,
        // #56 Magento / Shopify / ThinkPHP / PrestaShop / OpenCart IR leftovers
        r#"(?is)\bObjectManager::(?:get|getSingleton|helper)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bMage::(?:get|getModel|getSingleton|helper)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)->setUri\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)->setUrl\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bcurl_setopt_array\s*\([^;]{0,500}?CURLOPT_URL\s*=>\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bcopy\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bShopify\.loadScript\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bshopify\.loadScript\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bTools::redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b\$this->redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bController::redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bBaseController::redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bthink.facade.Http::(?:get|post|put|delete|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bthink.Http::(?:get|post|put|delete|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)->request\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)GuzzleHttp.Client[\s\S]{0,160}->get\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)GuzzleHttp.Client[\s\S]{0,160}->request\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        // #61 Spring / Java mall IR leftovers (RestTemplate, WebClient, OkHttp, Feign, openConnection)
        r#"(?is)\bRestTemplate\b[\s\S]{0,200}?\.(?:getForObject|getForEntity|postForObject|exchange)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bwebClient\s*\.\s*(?:get|post|put|delete|method)\s*\([^\)]{0,80}\)\s*\.\s*uri\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bWebClient\s*\.\s*create\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bWebClient\b[\s\S]{0,160}?\.uri\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bOkHttpClient\b[\s\S]{0,200}?\.url\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+Request\.Builder\s*\([^\)]{0,40}\)[\s\S]{0,120}?\.url\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.url\s*\(\s*["'](https?://[^"']+)["']\s*\)\s*\.\s*build\s*\(\s*\)"#,
        r#"(?is)\b@FeignClient\s*\(\s*(?:name\s*=\s*["'][^"']+["']\s*,\s*)?url\s*=\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bFeign\.builder\s*\([^\)]{0,40}\)[\s\S]{0,160}?\.target\s*\([^,]+,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttpRequest\.newBuilder\s*\([^\)]{0,40}\)[\s\S]{0,120}?\.uri\s*\(\s*URI\.create\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttpRequest\.newBuilder\s*\([^\)]{0,40}\)[\s\S]{0,80}?\.uri\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bURI\.create\s*\(\s*["'](https?://[^"']+)["']\s*\)"#,
        r#"(?is)\bbuilder\.uri\s*\(\s*(?:URI\.create\s*\(\s*)?["'](https?://[^"']+)["']"#,
        r#"(?is)\bredirect\s*:\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bModelAndView\s*\(\s*["']redirect:(https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+ModelAndView\s*\(\s*["']redirect:(https?://[^"']+)["']"#,
        r#"(?is)\breturn\s+["']redirect:(https?://[^"']+)["']"#,
        r#"(?is)\.sendRedirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bsetHeader\s*\(\s*["']Location["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\baddHeader\s*\(\s*["']Location["']\s*,\s*["'](https?://[^"']+)["']"#,
        // #62 CN CMS (Discuz/Dede/PHPCMS/Empire/Typecho) + webshell remote I/O leftovers
        r#"(?is)\bdfsockopen\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bdfsockopen\s*\(\s*["']([^"'\s:/]{4,200})["']\s*(?:,|\))"#,
        r#"(?is)\b(?:uc_fopen|uc_fopen2)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bfile_get_contents\s*\(\s*["'](https?://[^"']+)["']\s*\)"#,
        r#"(?is)\b(?:copy|rename|unlink)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:fopen|readfile|file)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bcurl_setopt\s*\(\s*\$[A-Za-z_][\w]*\s*,\s*CURLOPT_URL\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bcurl_init\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:fsockopen|pfsockopen)\s*\(\s*["']([^"'\s:/]{4,200})["']"#,
        r#"(?is)\bstream_context_create\s*\([\s\S]{0,300}?["'](?:header|content)["']\s*=>[\s\S]{0,200}?(https?://[^"'\s]{8,200})"#,
        r#"(?is)\bassert\s*\(\s*(?:base64_decode\s*\(\s*)?["']([A-Za-z0-9+/=\s]{16,4000})["']"#,
        r#"(?is)\bpreg_replace\s*\(\s*["'][^"']{0,40}/e["'][\s\S]{0,200}?(https?://[^"'\s]{8,200})"#,
        r#"(?is)\bcreate_function\s*\([\s\S]{0,200}?(https?://[^"'\s]{8,200})"#,
        r#"(?is)\bcall_user_func\s*\(\s*["'](?:file_get_contents|curl_init|readfile)["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:system|shell_exec|passthru|exec|popen)\s*\(\s*["'](?:curl|wget)[^"']{0,80}(https?://[^"'\s]{8,200})["']"#,
        r#"(?is)\bwp_remote_(?:get|post|head|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bwp_safe_remote_(?:get|post)\s*\(\s*["'](https?://[^"']+)["']"#,
        // Discuz forum helpers / plugin remote load
        r#"(?is)\b(?:discuz_core|discuz_application)::[\w]+\s*\([^\)]{0,80}["'](https?://[^"']+)["']"#,
        r#"(?is)\bloadscript\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bdajax(?:frame)?\s*\([^\)]{0,80}["'](https?://[^"']+)["']"#,
        // DedeCMS
        r#"(?is)\b(?:GetHost|GetCurUrl)\s*\([^\)]{0,40}\)[\s\S]{0,80}?(https?://[^"'\s]{8,200})"#,
        r#"(?is)\bDownImageKeep\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:HttpDown|DedecmsHttpDown)\s*\(\s*["'](https?://[^"']+)["']"#,
        // PHPCMS / Empire
        r#"(?is)\bpc_base::load_sys_class\s*\([^\)]{0,80}\)[\s\S]{0,120}?(https?://[^"'\s]{8,200})"#,
        r#"(?is)\b(?:string2ES|eapi_url)\s*\(\s*["'](https?://[^"']+)["']"#,
        // Typecho / common PHP site options
        r#"(?is)\bTypecho_Http_Client[\s\S]{0,120}?(?:setHeader|setTimeout)?[\s\S]{0,80}?["'](https?://[^"']+)["']"#,
        r#"(?is)->setRequestUrl\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bfile_put_contents\s*\(\s*[^,]+,\s*file_get_contents\s*\(\s*["'](https?://[^"']+)["']"#,
        // .NET mall extras
        r#"(?is)\bWebClient\s*\(\s*\)[\s\S]{0,80}?\.DownloadString\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+Uri\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.Navigate\s*\(\s*["'](https?://[^"']+)["']"#,
        // #65 ASP.NET / nopCommerce / Orchard mall IR peels
        r#"(?is)\.DownloadData\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.OpenRead\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttpWebRequest\.Create\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.PostAsync\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.SendAsync\s*\([\s\S]{0,200}?["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttpRequestMessage\s*\([^,]+,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+RestClient\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bRestSharp\.RestClient\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+RestRequest\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bRestClient\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)["'](https?://[^"']+)["']\s*\.\s*GetAsync\s*\("#,
        r#"(?is)\bResponse\.Redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bResponse\.(?:AddHeader|AppendHeader)\s*\(\s*["']Location["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bRedirect(?:Permanent)?\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bResults\.Redirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bLocalRedirect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bProcess\.Start\s*\(\s*["'](?:curl|wget)["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bProcess\.Start\s*\(\s*["'](?:curl|wget)["']\s*,\s*["'][^"']*(https?://[^"'\s]+)["']"#,
        r#"(?is)\b(?:storeRemote|pluginFeed|orchardMedia)\s*=\s*["'](https?://[^"']+)["']"#,
        // #69 PHP strrev / string-builder / filter / array-join URL rebuilds
        r#"(?is)\bstrrev\s*\(\s*['"]([^'"]{8,400})['"]\s*\)"#,
        r#"(?is)\bstr_replace\s*\(\s*['"][^'"]{0,20}['"]\s*,\s*['"][^'"]{0,20}['"]\s*,\s*['"](https?://[^'"]+)['"]"#,
        r#"(?is)\bimplode\s*\(\s*['"]['"]\s*,\s*\[\s*((?:['"][^'"]{1,8}['"]\s*,\s*){4,80}['"][^'"]{1,8}['"])\s*\]"#,
        r#"(?is)\bjoin\s*\(\s*['"]['"]\s*,\s*\[\s*((?:['"][^'"]{1,8}['"]\s*,\s*){4,80}['"][^'"]{1,8}['"])\s*\]"#,
        r#"(?is)php://filter/(?:[\w=/,.-]+/)?resource=(https?://[^'"\s)]+)"#,
        r#"(?is)\b(?:file_get_contents|fopen|include|require|include_once|require_once)\s*\(\s*['"]php://filter/[^'"]*resource=(https?://[^'"]+)['"]"#,
        r#"(?is)\b(?:curl_exec|curl_multi_exec)\s*\(\s*\$[A-Za-z_][\w]*\s*\)[\s\S]{0,120}?CURLOPT_URL\s*,\s*['"](https?://[^'"]+)['"]"#,
        r#"(?is)\bwp_enqueue_(?:script|style)\s*\(\s*[^,]+,\s*['"](https?://[^'"]+)['"]"#,
        r#"(?is)\bwp_register_(?:script|style)\s*\(\s*[^,]+,\s*['"](https?://[^'"]+)['"]"#,
        r#"(?is)\badd_menu_page\s*\([^;]{0,200}['"](https?://[^'"]+)['"]"#,
        // #69 Java Runtime / ProcessBuilder / Jsoup / URLConnection peels
        r#"(?is)Runtime\.getRuntime\s*\(\s*\)\s*\.exec\s*\(\s*["'](?:curl|wget)[^"']{0,80}(https?://[^"'\s]{8,200})["']"#,
        r#"(?is)Runtime\.getRuntime\s*\(\s*\)\s*\.exec\s*\(\s*new\s+String\s*\[\s*\]\s*\{[^}]{0,200}["'](https?://[^"']+)["']"#,
        r#"(?is)\bProcessBuilder\s*\([^)]{0,200}["'](?:curl|wget)["'][^)]{0,120}["'](https?://[^"']+)["']"#,
        r#"(?is)\bProcessBuilder\s*\([^)]{0,200}["'](https?://[^"']+)["']"#,
        r#"(?is)\bJsoup\.connect\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttpURLConnection\b[\s\S]{0,120}?\bopenConnection\s*\(\s*\)[\s\S]{0,80}?["'](https?://[^"']+)["']"#,
        r#"(?is)\bURLEncoder\.encode\s*\(\s*["'](https?://[^'"]+)["']"#,
        // #69 static / classic ASP / meta-like dumps
        r#"(?is)\bServer\.CreateObject\s*\(\s*["'][^"']+["']\s*\)[\s\S]{0,160}\.Open\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bMSXML2\.(?:Server)?XMLHTTP[\s\S]{0,120}\.open\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bXMLHTTP[\s\S]{0,80}\.open\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        // #73 multi-stack carrier depth: entity/hex rebuild + enterprise Java/.NET peels
        r#"(?is)\bWebClient\.create\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttpClient\.create\s*\(\s*\)[\s\S]{0,80}?\.baseUrl\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.baseUrl\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bURLClassLoader\b[\s\S]{0,160}?["'](https?://[^"']+)["']"#,
        r#"(?is)\bURLDecoder\.decode\s*\(\s*["'](https?%3[Aa]%2[Ff]%2[Ff][^"']{8,400})["']"#,
        r#"(?is)\b(?:rawurldecode|urldecode)\s*\(\s*["'](https?%3[Aa]%2[Ff]%2[Ff][^"']{8,400})["']"#,
        r#"(?is)\bbase64_decode\s*\(\s*strrev\s*\(\s*["']([^"']{8,400})["']\s*\)"#,
        r#"(?is)\bnew\s+Uri\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bFlurl\.Http\.FlurlClient\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bGetStringAsync\s*\(\s*["'](https?://[^"']+)["']"#,
        // #76 PHP pack / Java Base64 decoder / convert_uudecode absolute carriers
        r#"(?is)\bpack\s*\(\s*['"]H\*['"]\s*,\s*['"]([0-9a-fA-F]{16,8000})['"]\s*\)"#,
        r#"(?is)Base64\.get(?:Mime|Url)?Decoder\s*\(\s*\)\s*\.decode\s*\(\s*["']([A-Za-z0-9+/=\s]{16,4000})["']"#,
        r#"(?is)\bconvert_uudecode\s*\(\s*['"]([^'"]{24,4000})['"]\s*\)"#,
        r#"(?is)\bDatatypeConverter\.parseBase64Binary\s*\(\s*["']([A-Za-z0-9+/=\s]{16,4000})["']"#,
        r#"(?is)\bnew\s+String\s*\(\s*Base64\.getDecoder\s*\(\s*\)\s*\.decode\s*\(\s*["']([A-Za-z0-9+/=\s]{16,4000})["']"#,
        // #77 sprintf / StringBuilder / chunk_split / PHP hex-escape carriers
        r#"(?is)\b(?:s|vs)printf\s*\(\s*["']([^"']{0,40}https?://[^"']{8,300})["']"#,
        r#"(?is)\.(?:append|insert)\s*\(\s*(?:\d+\s*,\s*)?["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bchunk_split\s*\(\s*["']([A-Za-z0-9+/=\s]{16,4000})["']"#,
        r#"(?is)\b(?:s|vs)printf\s*\([^;]{0,120}?["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bStringBuilder\b[\s\S]{0,200}?["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bStringBuffer\b[\s\S]{0,200}?["'](https?://[^"']{8,300})["']"#,
        // #78 CMS IR corpus depth (Magento/Shopify/ThinkPHP/PrestaShop/Woo)
        r#"(?is)\bShopify\.loadScript\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bloadScript\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)->setUri\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\b(?:Tools::redirect|Controller::redirect)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\$this->redirect\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\b(?:Http|think\\facade\\Http|think\\Http|\\think\\facade\\Http)::(?:get|post|put|delete|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bMage::(?:getModel|helper|getSingleton)\s*\([^;]{0,120}?["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bObjectManager::(?:get|create|getSingleton)\s*\([^;]{0,120}?["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bwc_get_page_permalink\s*\([^;]{0,80}?["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bupdate_option\s*\(\s*["'][^"']{0,40}["']\s*,\s*["'](https?://[^"']{8,300})["']"#,
        // #79 multi-lang remote I/O absolute carriers
        r#"(?is)\brequests\.(?:get|post|put|delete|head|request|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bhttpx\.(?:get|post|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bgot\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bnode-fetch\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bNet::HTTP\.(?:get|post|get_response)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\bhttp\.(?:Get|Post)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)Illuminate\\Support\\Facades\\Http::(?:get|post|put|delete)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        r#"(?is)\\Http::(?:get|post|put|delete)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
        // #100 multi-stack depth: Java new URL / Apache HttpGet / openStream, PHP copy
        r#"(?is)\bnew\s+URL\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+URL\s*\(\s*["'](https?://[^"']+)["']\s*\)\s*\.open(?:Connection|Stream)"#,
        r#"(?is)\b(?:HttpGet|HttpPost|HttpPut|HttpDelete)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:HttpClients?\.createDefault|HttpClientBuilder\.create)\b[\s\S]{0,200}?["'](https?://[^"']+)["']"#,
        r#"(?is)\.execute\s*\(\s*new\s+(?:HttpGet|HttpPost)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bcopy\s*\(\s*["'](https?://[^"']+)["']\s*,"#,
        r#"(?is)\bstream_copy_to_stream\s*\(\s*fopen\s*\(\s*["'](https?://[^"']+)["']"#,
        // #101 Node/Go/PHP/.NET remote I/O depth
        r#"(?is)\brequire\s*\(\s*['"]https?['"]\s*\)[\s\S]{0,100}?\.(?:get|request)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:child_process\.)?(?:exec|execSync|spawn|spawnSync)\s*\(\s*["'](?:curl|wget)[^"']{0,80}(https?://[^"'\s]{8,200})["']"#,
        r#"(?is)\bhttp\.NewRequest\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\burl\.Parse\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bsimplexml_load_file\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\b(?:DOMDocument|SimpleXMLElement)\b[\s\S]{0,120}?->(?:load|loadXML)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.GetAsync\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.DownloadData(?:Async)?\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.UploadString(?:Async)?\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bChannels\.newChannel\s*\(\s*new\s+URL\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bPaths\.get\s*\(\s*URI\.create\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+Function\s*\(\s*["']([^"']{0,400}https?://[^"']{8,300})["']"#,
        // #102 PHP heredoc/nowdoc + .NET HttpClient async/BaseAddress
        r#"(?is)<<<['"]?[A-Za-z_][\w]*['"]?\s*\r?\n[\s\S]{0,2000}?(https?://[^\s"'<>]{8,300})"#,
        r#"(?is)\.BaseAddress\s*=\s*(?:new\s+Uri\s*\(\s*)?["'](https?://[^"']+)["']"#,
        r#"(?is)\.(?:PostAsync|PutAsync|DeleteAsync|PatchAsync|SendAsync)\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.SendAsync\s*\(\s*new\s+HttpRequestMessage\s*\([^,)]{0,40},\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bnew\s+HttpRequestMessage\s*\(\s*HttpMethod\.[A-Za-z]+\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bHttpRequestMessage\s*\(\s*HttpMethod\.[A-Za-z]+\s*,\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bfile_get_contents\s*\(\s*<<<['"]?[A-Za-z_][\w]*['"]?\s*\r?\n\s*(https?://[^\s;]{8,300})"#,
        // #103 PHP get_headers / stream GET line + Java URI.create / OkHttp Builder.url
        r#"(?is)\bget_headers\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)["'](?:GET|POST|HEAD|PUT|DELETE)\s+(https?://[^\s"']{8,300})\s+HTTP/"#,
        r#"(?is)\bURI\.create\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\bRequest\.Builder\s*\(\s*\)[\s\S]{0,160}?\.url\s*\(\s*["'](https?://[^"']+)["']"#,
        r#"(?is)\.url\s*\(\s*["'](https?://[^"']+)["']\s*\)\s*\.build\s*\(",
        r#"(?is)\bnew\s+Request\.Builder\s*\(\s*\)[\s\S]{0,120}?\.url\s*\(\s*["'](https?://[^"']+)["']"#,
    ];
    // Enterprise cold-start: compile SERVER_INJECT matrix in parallel.
    let compiled = compile_regexes_parallel(&patterns);
    compiled
        .into_iter()
        .zip(patterns)
        .map(|(re, pat)| (re, pat.to_ascii_lowercase()))
        .collect()
});
