//! Server-side / CMS / multi-stack injection peels (modular split #78).
//!
//! Owns SERVER_INJECT application + specialized peel orchestration (#2134).
//! Core rebuild peels: `text_peels_core`; depth peels: `text_peels_depth*`.
//! JS/CSS expanders and shared decode helpers remain in `text.rs`.
//!
//! Secure-SDLC: defensive absolute-URL recovery only; all peels are budgeted
//! via `resource::MAX_PEEL_MATCHES` and recycle entity-decoded bodies.

use url::Url;

use super::text::re_cache;
use super::text::{
    percent_decode_light, rot13, try_decode_base64_layers_ex, try_decode_base64_to_utf8,
    try_decode_hex_to_utf8,
};
use super::util::*;
use crate::model::*;

/// Recover URLs from PHP/JSP/ASP-style injection fragments embedded in page bodies.

#[path = "text_peels_depth.rs"]
mod text_peels_depth;
#[path = "text_peels_depth2.rs"]
mod text_peels_depth2;
#[path = "text_peels_core.rs"]
mod text_peels_core;

// #2134: single product path for PEELS table — glob re-exports (no new peels).
use text_peels_depth::*;
use text_peels_depth2::*;
use text_peels_core::*;


#[inline]
fn server_inject_prefilter_hit(html: &str) -> bool {
    // Enterprise scale: do NOT treat bare http(s):// or documentation-common PHP tokens
    // (sprintf/implode/array_map/header) as a hit — they light up clean docs (php.net) and
    // force the full SERVER_INJECT matrix (hundreds of regex DFAs → multi-hundred MB RSS).
    //
    // Strong IR carriers only. Specialized depth peels still run with their own keyword gates.
    crate::resource::with_ascii_lowercase(html, |low| {
        const STRONG: &[&str] = &[
            "base64_decode",
            "gzinflate",
            "gzuncompress",
            "gzdecode",
            "file_get_contents",
            "curl_",
            "wp_remote",
            "wp_enqueue",
            "wp_register",
            "wp_safe_remote",
            "strrev",
            "php://filter",
            "response.redirect",
            "sendredirect",
            "runtime.getruntime",
            "processbuilder",
            "jsoup",
            "resttemplate",
            "okhttp",
            "webclient",
            "downloadstring",
            "server.execute",
            "server.transfer",
            "html.raw",
            "registerclientscript",
            "registerstartupscript",
            "scriptmanager",
            "msxml",
            "xmlhttp",
            "hex2bin",
            "str_rot13",
            "<?php",
            "<%",
            "jsp:",
            "stringbuilder",
            "stringbuffer",
            "chunk_split",
            "response.write",
            "wp_redirect",
            "create_function",
            "preg_replace",
            "soapclient",
            "stream_socket",
            "call_user_func",
            "file_put_contents",
            "http::",
            "requestasync",
            "download_url",
            "media_sideload_image",
            "getabs",
            "postabs",
            "restservice",
            "wp_http::request",
            "wp_remote_request",
            "uri.create",
            "getbytearrayasync",
            "getstreamasync",
            "getstringasync",
            "setrequestproperty",
            "curlopt_referer",
            "tryaddwithoutvalidation",
            "setrequestheader",
            "curlopt_httpheader",
            "defaultrequestheaders",
            "imagecreatefrom",
            "getimagesize",
            "imageio.read",
            "urisource",
            "imagick",
            "exif_read_data",
            "copyurltofile",
            "tobytearray",
            "magickimage",
            "str_get_html",
            "createimage",
            "process.start",
            "wp_remote_fopen",
            "jsoup.parse",
            "launchuriasync",
            "corewebview2.navigate",
            "winhttp",
            "fuel.get",
            "urldownloadtofile",
            "msxml",
            "microsoft.xmlhttp",
            "urldownloadtocachefile",
            "desktop.browse",
            "createobject",
            "intent.action_view",
            "internetopenurl",
            "internetexplorer.application",
            "customtabsintent",
            "urlopenstream",
            "wscript.shell",
            "wshshell",
            "shellexecute",
            "showmodaldialog",
            "webbrowser.open",
            "requests.get",
            "webengine",
            "start-process",
            "certutil",
            "mshta",
            "bitsadmin",
            "curl.exe",
            "wget.exe",
            "alamofire",
            "rundll32",
            "msiexec",
            "cmstp",
            "wmic",
            "reqwest",
            "isahc",
            "minreq",
            "attohttpc",
            "xdg-open",
            "processstartinfo",
            "stringrequest",
            "hyper::",
            "faraday",
            "httparty",
            "scrapy",
            "resty",
            "lwp::useragent",
            "mojo::useragent",
            "curl_easy_setopt",
            "curlopt_url",
            "capacitor",
            "www::mechanize",
            "typhoeus",
            "pycurl",
            "httplib2",
            "workbox",
            "cordova",
            "linking.openurl",
            "unsafewindow",
            "httpoison",
            "tesla.",
            "httr::",
            "clj-http",
            "sttp",
            "http::client",
            "location.assign",
            "location.replace",
            "aria2c",
            "af.request",
            "frombase64string",
            "encodedcommand",
            "location.href",
            "document.location",
            "imagerequest",
            "jsonobjectrequest",
            "http.newrequest",
            "fasthttp",
            "urllib3",
            "git clone",
            "pip install",
            "npm install",
            "npm i ",
            "background-image",
            "winexec",
            "yarn ",
            "pnpm ",
            "bun ",
            "cargo install",
            "go get",
            "go install",
            "composer ",
            "gem install",
            "createprocess",
            "deno ",
            "webtransport",
            "winget",
            "choco ",
            "scoop ",
            "helm ",
            "kubectl",
            "explorer",
            "msedge",
            "grpc.",
            "mqtt.connect",
            "nuget",
            "dotnet tool",
            "docker",
            "podman",
            "brew install",
            "conda install",
            "assembly.load",
            "inappbrowser",
            "nats.connect",
            "amqp.connect",
            "redis.createclient",
            "--app=",
            "loaddatawithbaseurl",
            "ansible-galaxy",
            "snap install",
            "flatpak install",
            "pipx install",
            "openexternal",
            "loadurl",
            "usenavigate",
            "| bash",
            "| sh",
            "vagrant",
            "iso_url",
            "nix-env",
            "nix profile",
            "apt-get install",
            "apt install",
            "webview2",
            "azcopy",
            "rclone",
            "node -e",
            "python -c",
            "urlopen",
            "surf::",
            "ion.with",
            "cfhttp",
            "invoke-expression",
            "ureq",
            "start-bitstransfer",
            "shell.application",
            "forfiles",
            "infdefaultinstall",
            "webclient",
            "odbcconf",
            "navigatetostring",
            "cefsharp",
            "kingfisher",
            "aswebauthenticationsession",
            "nsworkspace",
            "picasso",
            "regsvr32",
            "uiapplication",
            "sfsafariviewcontroller",
            "urlsession",
            "loadurl",
            "invoke-webrequest",
            "invoke-restmethod",
            "postasformasync",
            "putasformasync",
            "requestline",
            "guzzle",
            "curl_setopt",
            "curl_init",
            "httpurlconnection",
            "okhttpclient",
            "process.start",
            "wp_remote_fopen",
            "jsoup.parse",
            "launchuriasync",
            "corewebview2.navigate",
            "winhttp",
            "fuel.get",
            "urldownloadtofile",
            "msxml",
            "microsoft.xmlhttp",
            "urldownloadtocachefile",
            "desktop.browse",
            "createobject",
            "intent.action_view",
            "internetopenurl",
            "internetexplorer.application",
            "customtabsintent",
            "urlopenstream",
            "wscript.shell",
            "wshshell",
            "shellexecute",
            "showmodaldialog",
            "webbrowser.open",
            "requests.get",
            "webengine",
            "start-process",
            "certutil",
            "mshta",
            "bitsadmin",
            "curl.exe",
            "wget.exe",
            "alamofire",
            "rundll32",
            "msiexec",
            "cmstp",
            "wmic",
            "reqwest",
            "isahc",
            "minreq",
            "attohttpc",
            "xdg-open",
            "processstartinfo",
            "stringrequest",
            "hyper::",
            "faraday",
            "httparty",
            "scrapy",
            "resty",
            "lwp::useragent",
            "mojo::useragent",
            "curl_easy_setopt",
            "curlopt_url",
            "capacitor",
            "www::mechanize",
            "typhoeus",
            "pycurl",
            "httplib2",
            "workbox",
            "cordova",
            "linking.openurl",
            "unsafewindow",
            "httpoison",
            "tesla.",
            "httr::",
            "clj-http",
            "sttp",
            "http::client",
            "location.assign",
            "location.replace",
            "aria2c",
            "af.request",
            "frombase64string",
            "encodedcommand",
            "location.href",
            "document.location",
            "imagerequest",
            "jsonobjectrequest",
            "http.newrequest",
            "fasthttp",
            "urllib3",
            "git clone",
            "pip install",
            "npm install",
            "npm i ",
            "background-image",
            "winexec",
            "yarn ",
            "pnpm ",
            "bun ",
            "cargo install",
            "go get",
            "go install",
            "composer ",
            "gem install",
            "createprocess",
            "deno ",
            "webtransport",
            "winget",
            "choco ",
            "scoop ",
            "helm ",
            "kubectl",
            "explorer",
            "msedge",
            "grpc.",
            "mqtt.connect",
            "nuget",
            "dotnet tool",
            "docker",
            "podman",
            "brew install",
            "conda install",
            "assembly.load",
            "inappbrowser",
            "nats.connect",
            "amqp.connect",
            "redis.createclient",
            "--app=",
            "loaddatawithbaseurl",
            "ansible-galaxy",
            "snap install",
            "flatpak install",
            "pipx install",
            "openexternal",
            "loadurl",
            "usenavigate",
            "| bash",
            "| sh",
            "vagrant",
            "iso_url",
            "nix-env",
            "nix profile",
            "apt-get install",
            "apt install",
            "webview2",
            "azcopy",
            "rclone",
            "node -e",
            "python -c",
            "urlopen",
            "surf::",
            "ion.with",
            "cfhttp",
            "invoke-expression",
            "ureq",
            "start-bitstransfer",
            "shell.application",
            "forfiles",
            "infdefaultinstall",
            "webclient",
            "odbcconf",
            "navigatetostring",
            "cefsharp",
            "kingfisher",
            "aswebauthenticationsession",
            "nsworkspace",
            "picasso",
            "regsvr32",
            "uiapplication",
            "sfsafariviewcontroller",
            "urlsession",
            "loadurl",
            "invoke-webrequest",
            "invoke-restmethod",
            "downloadfile",
            "invoke-webrequest",
            "shell_exec",
            "passthru",
            "fsockopen",
            "convert_uudecode",
            "base64.getdecoder",
            "datatypeconverter",
            "chr(0x",
            "urlclassloader",
            "urldecoder",
            "rawurldecode",
            "flurl",
            "resteasy",
            "unirest",
            "restassured",
            "webclient.create",
            "httpclient",
            "httprequest",
            "basichttprequest",
            "feign",
            "retrofit",
            "uritemplate",
            "classicrequestbuilder",
            "ihttpclientfactory",
            "restsharp",
            "shopify.",
            "woocommerce",
            "mage::",
            "laminas",
            "zend_http",
            "node-fetch",
            "aiohttp",
            "httpx.",
            "urllib.request",
            "requests.",
            "httpget",
            "httppost",
            "openstream",
            "stream_copy_to_stream",
            "newrequest",
            "child_process",
            "execsync",
            "eval(",
            "assert(",
            // compound-ish absolute Location inject (avoid bare "header(" / "location:")
            "location: http",
            "location:https",
            "location:http",
        ];
        if STRONG.iter().any(|m| low.contains(m)) {
            return true;
        }
        // Compound: header(...Location...http)
        if low.contains("header(")
            && low.contains("location")
            && (html.contains("http://") || html.contains("https://"))
        {
            return true;
        }
        // Compound: include/require remote URL
        if (low.contains("include(")
            || low.contains("require(")
            || low.contains("include_once")
            || low.contains("require_once"))
            && (html.contains("http://")
                || html.contains("https://")
                || low.contains("php://filter"))
        {
            return true;
        }
        false
    })
}

#[inline]
fn server_inject_pattern_may_apply(pat_l: &str, decoded_low: &str) -> bool {
    // v3 #190: match only against a precomputed lowercase body (one fold per page).
    // pat_l is already lowercased pattern source. Tokens are lowercase-only.
    let tokens: &[&str] = if pat_l.contains("strrev") {
        &["strrev"]
    } else if pat_l.contains("php://filter") {
        &["php://filter"]
    } else if pat_l.contains("implode") {
        &["implode"]
    } else if pat_l.contains("join") {
        &["join"]
    } else if pat_l.contains("gzinflate") {
        &["gzinflate"]
    } else if pat_l.contains("gzuncompress") {
        &["gzuncompress"]
    } else if pat_l.contains("gzdecode") {
        &["gzdecode"]
    } else if pat_l.contains("base64_decode") {
        &["base64_decode"]
    } else if pat_l.contains("file_get_contents") {
        &["file_get_contents"]
    } else if pat_l.contains("curl_") {
        &["curl_"]
    } else if pat_l.contains("wp_remote") || pat_l.contains("wp_safe") {
        &["wp_remote", "wp_safe"]
    } else if pat_l.contains("wp_enqueue") {
        &["wp_enqueue"]
    } else if pat_l.contains("wp_register") {
        &["wp_register"]
    } else if pat_l.contains("runtime") {
        &["runtime"]
    } else if pat_l.contains("processbuilder") {
        &["processbuilder"]
    } else if pat_l.contains("jsoup") {
        &["jsoup"]
    } else if pat_l.contains("response.redirect") || pat_l.contains("response\\.redirect") {
        &["response.redirect"]
    } else if pat_l.contains("sendredirect") {
        &["sendredirect"]
    } else if pat_l.contains("webclient") {
        &["webclient"]
    } else if pat_l.contains("xmlhttp") || pat_l.contains("msxml") {
        &["xmlhttp", "msxml"]
    } else if pat_l.contains("str_replace") {
        &["str_replace"]
    } else if pat_l.contains("hex2bin") {
        &["hex2bin"]
    } else if pat_l.contains("str_rot13") {
        &["str_rot13"]
    } else if pat_l.contains("webclient.create") {
        &["webclient.create"]
    } else if pat_l.contains("urlclassloader") {
        &["urlclassloader"]
    } else if pat_l.contains("urldecoder") {
        &["urldecoder"]
    } else if pat_l.contains("rawurldecode") || pat_l.contains("urldecode") {
        &["rawurldecode", "urldecode"]
    } else if pat_l.contains("flurl") {
        &["flurl"]
    } else if pat_l.contains("baseurl") {
        &["baseurl"]
    } else if pat_l.contains("pack") {
        &["pack"]
    } else if pat_l.contains("convert_uudecode") {
        &["convert_uudecode"]
    } else if pat_l.contains("base64.get") || pat_l.contains("getdecoder") {
        &["base64"]
    } else if pat_l.contains("datatypeconverter") {
        &["datatypeconverter"]
    } else if pat_l.contains("sprintf") || pat_l.contains("vsprintf") {
        &["sprintf", "vsprintf"]
    } else if pat_l.contains("stringbuilder") || pat_l.contains("stringbuffer") {
        &["stringbuilder", "stringbuffer"]
    } else if pat_l.contains("chunk_split") {
        &["chunk_split"]
    } else if pat_l.contains(".append") || pat_l.contains(".insert") {
        &["append", "insert", "stringbuilder", "stringbuffer"]
    } else if pat_l.contains("loadscript") || pat_l.contains("shopify") {
        &["loadscript", "shopify"]
    } else if pat_l.contains("seturi") {
        &["seturi"]
    } else if pat_l.contains("tools::redirect") || pat_l.contains("controller::redirect") {
        &["redirect"]
    } else if pat_l.contains("objectmanager") || pat_l.contains("mage::") {
        &["objectmanager", "mage::"]
    } else if pat_l.contains("requests.") {
        &["requests."]
    } else if pat_l.contains("urllib") || pat_l.contains("urlopen") {
        &["urllib", "urlopen"]
    } else if pat_l.contains("httpx") {
        &["httpx"]
    } else if pat_l.contains("node-fetch") || (pat_l.contains("got") && !pat_l.contains("forgot")) {
        &["node-fetch", "got("]
    } else if pat_l.contains("net::http") {
        &["net::http"]
    } else if pat_l.contains("http.get") || pat_l.contains("http.post") {
        &["http.get", "http.post"]
    } else if pat_l.contains("illuminate") || pat_l.contains("facades\\http") {
        &["illuminate", "http::"]
    } else {
        // Default: require absolute URL cue for host/url capture patterns.
        return decoded_low.contains("http://")
            || decoded_low.contains("https://")
            || decoded_low.contains("http%3a")
            || decoded_low.contains("https%3a")
            || decoded_low.contains("&#");
    };
    tokens.iter().any(|t| decoded_low.contains(t))
}

/// Specialized multi-stack peels: one table, shared link budget (enterprise RSS).
type SpecializedPeelFn = fn(&str, &Url, &str, &mut Vec<ExtractedLink>);

// Generated PEELS table: function + carrier-specific gate needles for page-level prefilter (#164/#165).
// Rebuild with: python scripts/gen-peel-prefilter.py
// (after adding peels, keep PEELS order in this include; generator reads prior order).
include!("text_peels_prefilter.inc.rs");

/// Run all keyword-gated specialized peels with early exit when link inventory is full.
///
/// Detection semantics unchanged: each peel still applies its own keyword gate + match cap.
/// v3 #164/#165: page-level keyword prefilter skips peels whose *carrier-specific* gate
/// needles are all absent (empty gates always run; peels re-check full gates). Also stops
/// after [`crate::resource::MAX_EXTRACTED_LINKS_PER_PAGE`] links are already retained.
fn run_specialized_keyword_peels(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let budget = crate::resource::MAX_EXTRACTED_LINKS_PER_PAGE;
    let mut ran = 0u32;

    // Phase 1: decide which peels can fire (one lowercase fold). Drop borrow before peels run.
    let (invoke, prefilter_skipped) = crate::resource::with_ascii_lowercase(html, |low| {
        let mut invoke = Vec::with_capacity(PEELS.len());
        let mut skipped = 0u32;
        for peel in PEELS {
            if peel.gates.is_empty() {
                invoke.push(true);
                continue;
            }
            // Sound skip: OR-union of gate needles (AND gates only over-invoke).
            if peel.gates.iter().any(|needle| low.contains(needle)) {
                invoke.push(true);
            } else {
                invoke.push(false);
                skipped = skipped.saturating_add(1);
            }
        }
        (invoke, skipped)
    });

    // Phase 2: run surviving peels with shared link budget early-exit.
    for (idx, peel) in PEELS.iter().enumerate() {
        if links.len() >= budget {
            let mut remaining_invokes = 0u32;
            for keep in invoke.iter().skip(idx) {
                if *keep {
                    remaining_invokes = remaining_invokes.saturating_add(1);
                }
            }
            crate::resource::note_peel_budget_stop(remaining_invokes);
            break;
        }
        if !invoke[idx] {
            continue;
        }
        (peel.run)(html, base, site_domain, links);
        ran = ran.saturating_add(1);
    }

    crate::resource::note_peel_prefilter_skip(prefilter_skipped);
    crate::resource::note_peels_ran(ran);
}

pub(super) fn extract_server_side_injection_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    // Cheap prefilter: skip the large SERVER_INJECT matrix on clean HTML / docs.
    // Specialized depth peels always run (each is keyword-gated + budgeted).
    let run_matrix = server_inject_prefilter_hit(html);
    let mut decoded = if run_matrix {
        decode_common_html_entities(html)
    } else {
        String::new()
    };
    if run_matrix {
        let mut inject_captures = 0usize;
        let inject_cap = crate::resource::MAX_SERVER_INJECT_CAPTURES_PER_PAGE;
        // v3 #190/#191: one lowercase fold for the whole SERVER_INJECT matrix prefilter.
        // #191: compute the apply-mask inside the TLS lowercase view — do not clone the
        // full decoded page into a second String (enterprise RSS).
        let apply_mask = crate::resource::with_ascii_lowercase(&decoded, |low| {
            re_cache::SERVER_INJECT
                .iter()
                .map(|(_, pat_l)| server_inject_pattern_may_apply(pat_l, low))
                .collect::<Vec<bool>>()
        });
        for ((re, pat_l), may_apply) in re_cache::SERVER_INJECT.iter().zip(apply_mask.iter()) {
            if inject_captures >= inject_cap {
                break;
            }
            if !*may_apply {
                continue;
            }
            let is_gz_loader = pat_l.contains("gzinflate")
                || pat_l.contains("gzuncompress")
                || pat_l.contains("gzdecode");
            let allow_raw = pat_l.contains("gzinflate");
            for caps in re.captures_iter(&decoded) {
                let Some(raw) = caps.get(1) else {
                    continue;
                };
                let token = raw.as_str().trim();
                if token.starts_with("http://")
                    || token.starts_with("https://")
                    || token.starts_with("wss://")
                {
                    push_link(token, "server-injection", false, base, site_domain, links);
                    inject_captures += 1;
                    if inject_captures >= inject_cap {
                        break;
                    }
                    continue;
                }
                // URLDecoder.decode / urldecode peels capture percent-encoded absolute URLs.
                let token_l = token.to_ascii_lowercase();
                if token_l.starts_with("http%") || token_l.starts_with("https%") {
                    let decoded = percent_decode_light(token);
                    if decoded.starts_with("http://")
                        || decoded.starts_with("https://")
                        || decoded.starts_with("wss://")
                    {
                        push_link(
                            &decoded,
                            "server-injection",
                            false,
                            base,
                            site_domain,
                            links,
                        );
                        continue;
                    }
                }
                // fsockopen host may be bare hostname — promote to https URL for IOC inventory
                if !token.contains("://")
                    && token.contains('.')
                    && !token.contains(' ')
                    && token.len() >= 4
                    && token
                        .chars()
                        .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '.' | '-' | ':' | '_'))
                {
                    let host = token.split(':').next().unwrap_or(token);
                    if host.contains('.') {
                        let as_url = format!("https://{host}/");
                        push_link(&as_url, "server-injection", false, base, site_domain, links);
                    }
                }
                // Compression loaders: real gzip/zlib/raw-deflate peels.
                // Generic base64_decode: plain UTF-8 only (keeps multi-stack extract bounded).
                let decoded_blob = if is_gz_loader {
                    try_decode_base64_layers_ex(token, allow_raw)
                } else if pat_l.contains("base64_decode") && pat_l.contains("strrev") {
                    // Capture is reversed payload; reverse before base64 peel.
                    let rev: String = token.chars().rev().collect();
                    try_decode_base64_to_utf8(&rev).or_else(|| {
                        if rev.contains("http://") || rev.contains("https://") {
                            Some(rev)
                        } else {
                            None
                        }
                    })
                } else if pat_l.contains("pack") && pat_l.contains("h*") {
                    try_decode_hex_to_utf8(token)
                } else if pat_l.contains("chunk_split") {
                    try_decode_base64_to_utf8(token)
                } else if pat_l.contains("base64.get")
                    || pat_l.contains("getdecoder")
                    || pat_l.contains("datatypeconverter")
                    || pat_l.contains("parsebase64binary")
                {
                    try_decode_base64_to_utf8(token)
                } else if token.chars().all(|ch| {
                    ch.is_ascii_alphanumeric()
                        || matches!(ch, '+' | '/' | '=' | ' ' | '\n' | '\r' | '\t')
                }) && token.len() >= 16
                {
                    // Hex-only tokens (pack H*) prefer hex decode first.
                    if token
                        .chars()
                        .all(|ch| ch.is_ascii_hexdigit() || ch.is_ascii_whitespace())
                        && token.chars().filter(|c| c.is_ascii_hexdigit()).count() >= 16
                    {
                        try_decode_hex_to_utf8(token).or_else(|| try_decode_base64_to_utf8(token))
                    } else {
                        try_decode_base64_to_utf8(token)
                    }
                } else {
                    None
                };
                if let Some(decoded) = decoded_blob {
                    push_urls_from_decoded_blob(
                        &decoded,
                        "server-injection",
                        base,
                        site_domain,
                        links,
                    );
                } else if let Some(hex_txt) = try_decode_hex_to_utf8(token) {
                    push_urls_from_decoded_blob(
                        &hex_txt,
                        "server-injection",
                        base,
                        site_domain,
                        links,
                    );
                } else {
                    let rot = rot13(token);
                    if rot.contains("http://") || rot.contains("https://") {
                        push_urls_from_decoded_blob(
                            &rot,
                            "server-injection",
                            base,
                            site_domain,
                            links,
                        );
                    }
                }
            }
        }

        // Drop large entity-decoded body before specialized peels.
        drop(apply_mask);
        crate::resource::reclaim_string(&mut decoded);
        drop(decoded);
    } // end SERVER_INJECT matrix (strong carriers only)

    // Keyword-gated peels (table-driven + link-budget early exit — v3 Phase C).
    // Each peel remains keyword-gated; the table avoids hundreds of sequential call sites
    // and stops once the page link inventory is saturated.
    run_specialized_keyword_peels(html, base, site_domain, links);
}

