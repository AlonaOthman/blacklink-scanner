//! Multi-stack IR depth peels — depth2 band B subsegment (#2140).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_b` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// ASP CreateObject Open + Java Intent.ACTION_VIEW Uri.parse + InternetOpenUrl — budgeted #160.
pub(in super::super::super) fn peel_php_java_js_depth_160_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("createobject") || low.contains("server.createobject"))
            && (low.contains("winhttp") || low.contains("msxml") || low.contains("xmlhttp")))
            || (has_http && low.contains("intent.action_view") && low.contains("uri.parse"))
            || (has_http && low.contains("internetopenurl"))
            || (has_http && (low.contains("cache.put") || low.contains("cache.add")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::ASP_CREATEOBJECT_OPEN,
        &*re_cache::JAVA_INTENT_VIEW_URI,
        &*re_cache::DOTNET_INTERNETOPENURL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// ASP IE Navigate + Java CustomTabsIntent + URLOpenStream — budgeted #161.
pub(in super::super::super) fn peel_php_java_js_depth_161_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && low.contains("internetexplorer.application")
            && (low.contains("navigate") || low.contains("navigate2")))
            || (has_http && low.contains("customtabsintent") && low.contains("uri.parse"))
            || (has_http
                && (low.contains("urlopenstream") || low.contains("urlopenblockingstream")))
            || (has_http && (low.contains("new websocket") || low.contains("new eventsource")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::ASP_IE_NAVIGATE,
        &*re_cache::JAVA_CUSTOM_TABS_URI,
        &*re_cache::DOTNET_URLOPENSTREAM,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// ASP WScript.Shell.Run + Java URL.getText + ShellExecute URL — budgeted #162.
pub(in super::super::super) fn peel_php_java_js_depth_162_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("wscript.shell") || low.contains("wshshell"))
            && low.contains(".run"))
            || (has_http
                && low.contains("new url")
                && (low.contains(".text") || low.contains("gettext") || low.contains("getcontent")))
            || (has_http && low.contains("shellexecute"))
            || (has_http && low.contains("showmodaldialog"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::ASP_WSCRIPT_SHELL_RUN,
        &*re_cache::JAVA_URL_GETTEXT,
        &*re_cache::DOTNET_SHELLEXECUTE_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Python webbrowser/requests + JavaFX WebEngine.load + PowerShell Start-Process — budgeted #163.
pub(in super::super::super) fn peel_php_java_js_depth_163_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && low.contains("webbrowser.open"))
            || (has_http
                && low.contains("requests.")
                && (low.contains("requests.get")
                    || low.contains("requests.post")
                    || low.contains("requests.put")
                    || low.contains("requests.delete")
                    || low.contains("requests.head")
                    || low.contains("requests.patch")
                    || low.contains("requests.request")))
            || (has_http && low.contains("webengine") && low.contains(".load"))
            || (has_http && low.contains("start-process"))
            || (has_http && low.contains("registerprotocolhandler"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PY_WEBBROWSER_OPEN,
        &*re_cache::PY_REQUESTS_HTTP,
        &*re_cache::JAVA_WEBENGINE_LOAD,
        &*re_cache::DOTNET_START_PROCESS_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// LOLBAS certutil/mshta/bitsadmin + Android WebView.loadUrl + PS Invoke-Web* — budgeted #164.
pub(in super::super::super) fn peel_php_java_js_depth_164_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && (low.contains("certutil") || low.contains("mshta")))
            || (has_http && low.contains("bitsadmin") && low.contains("/transfer"))
            || (has_http && low.contains("loadurl"))
            || (has_http
                && (low.contains("invoke-webrequest")
                    || low.contains("invoke-restmethod")
                    || low.contains(" -uri ")
                    || low.contains("-uri ")))
            || (has_http
                && (low.contains("import.meta.resolve")
                    || low.contains("navigator.share")
                    || low.contains("share({")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_LOLBAS_CERT_MSHTA,
        &*re_cache::NATIVE_BITSADMIN_URL,
        &*re_cache::JAVA_WEBVIEW_LOADURL,
        &*re_cache::DOTNET_PS_INVOKE_WEB,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Native curl/wget + Swift Alamofire/URLSession + chrome/browser.tabs — budgeted #165.
pub(in super::super::super) fn peel_php_java_js_depth_165_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("curl.exe")
                || low.contains("wget.exe")
                || ((low.contains("curl ")
                    || low.contains("wget ")
                    || low.contains("\ncurl")
                    || low.contains("\nwget"))
                    && !low.contains("curl_setopt")
                    && !low.contains("curl_init"))))
            || (has_http
                && (low.contains("alamofire")
                    || low.contains("urlsession")
                    || low.contains("url(string")
                    || low.contains("url (string")))
            || (has_http
                && (low.contains("chrome.tabs")
                    || low.contains("browser.tabs")
                    || low.contains("tabs.create")
                    || low.contains("tabs.update")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_CURL_WGET_URL,
        &*re_cache::SWIFT_ALAMOFIRE_REQUEST,
        &*re_cache::SWIFT_URL_STRING,
        &*re_cache::SWIFT_URLSESSION_TASK,
        &*re_cache::JS_TABS_CREATE_UPDATE_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Native rundll32/regsvr32 + Swift UIApplication/WKWebView/SFSafari + Ktor — budgeted #166.
pub(in super::super::super) fn peel_php_java_js_depth_166_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("rundll32")
                || low.contains("regsvr32")
                || low.contains("fileprotocolhandler")))
            || (has_http
                && (low.contains("uiapplication")
                    || low.contains("openurl")
                    || low.contains("wkwebview")
                    || low.contains("loadrequest")
                    || low.contains("urlrequest")
                    || low.contains("sfsafariviewcontroller")))
            || (has_http
                && (low.contains("ktorclient")
                    || low.contains("httpclient")
                    || (low.contains("client.get") || low.contains("client.post"))))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_RUNDLL32_REGSVR,
        &*re_cache::SWIFT_UIAPPLICATION_OPEN,
        &*re_cache::SWIFT_WKWEBVIEW_LOAD,
        &*re_cache::SWIFT_SFSAFARI_VC,
        &*re_cache::KOTLIN_KTOR_CLIENT,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps.get(1).or_else(|| caps.get(2));
            let Some(raw) = raw else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// msiexec/hh + ASWebAuth/NSWorkspace + HttpClient.GetAsync + Picasso/Glide — budgeted #167.
pub(in super::super::super) fn peel_php_java_js_depth_167_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && (low.contains("msiexec") || low.contains("hh.exe") || low.contains(" hh ")))
            || (has_http
                && (low.contains("aswebauthenticationsession")
                    || low.contains("nsworkspace")
                    || low.contains("getasync")
                    || low.contains("postasync")
                    || low.contains("picasso")
                    || low.contains("glide")
                    || low.contains("stringrequest")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_MSIEXEC_HH_URL,
        &*re_cache::SWIFT_ASWEB_AUTH_SESSION,
        &*re_cache::MACOS_NSWORKSPACE_OPEN,
        &*re_cache::DOTNET_HTTPCLIENT_GETASYNC,
        &*re_cache::ANDROID_IMAGE_HTTP_LOAD,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps.get(1).or_else(|| caps.get(2));
            let Some(raw) = raw else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// cmstp/odbcconf + NavigateToString/CefSharp + Coil/Kingfisher + Process.Start — budgeted #168.
pub(in super::super::super) fn peel_php_java_js_depth_168_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && (low.contains("cmstp") || low.contains("odbcconf")))
            || (has_http
                && (low.contains("navigatetostring")
                    || low.contains("chromiumwebbrowser")
                    || low.contains("cefsharp")
                    || low.contains("loadurl")
                    || low.contains("process.start")))
            || (has_http
                && (low.contains("coil")
                    || low.contains("imageloader")
                    || low.contains("kingfisher")
                    || low.contains(".kf.setimage")
                    || low.contains("sd_setimage")
                    || low.contains("sdwebimage")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_CMSTP_ODBCCONF,
        &*re_cache::DOTNET_NAVIGATE_TO_STRING,
        &*re_cache::DOTNET_CEFSHARP_LOAD,
        &*re_cache::ANDROID_COIL_LOAD,
        &*re_cache::SWIFT_KINGFISHER_SDWEB,
        &*re_cache::DOTNET_PROCESS_START_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps.get(1).or_else(|| caps.get(2));
            let Some(raw) = raw else { continue };
            let chunk = raw.as_str().trim();
            // NavigateToString may capture a larger HTML chunk — pull first absolute URL.
            if chunk.starts_with("http://") || chunk.starts_with("https://") {
                push_link(chunk, "server-injection", false, base, site_domain, links);
                n += 1;
            } else if let Some(idx) = chunk.find("http://").or_else(|| chunk.find("https://")) {
                let rest = &chunk[idx..];
                let end = rest
                    .find(|c: char| c == '"' || c == '\'' || c == ' ' || c == '<' || c == '>')
                    .unwrap_or(rest.len().min(300));
                let u = rest[..end].trim();
                if u.starts_with("http://") || u.starts_with("https://") {
                    push_link(u, "server-injection", false, base, site_domain, links);
                    n += 1;
                }
            }
        }
    }
}

/// wmic/forfiles/InfDefaultInstall + WebBrowser.Navigate + PS WebClient + Perl/Ruby/Go — budgeted #171.
pub(in super::super::super) fn peel_php_java_js_depth_171_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("wmic")
                || low.contains("forfiles")
                || low.contains("infdefaultinstall")))
            || (has_http
                && (low.contains("webbrowser")
                    || low.contains(".navigate(")
                    || low.contains("net.webclient")
                    || low.contains("system.net.webclient")
                    || low.contains("downloadstring")
                    || low.contains("downloadfile")))
            || (has_http
                && (low.contains("lwp::simple")
                    || low.contains("getstore")
                    || low.contains("uri.open")
                    || low.contains("openuri")
                    || low.contains("http.get")
                    || low.contains("http.post")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_WMIC_FORFILES,
        &*re_cache::NATIVE_INFDEFAULTINSTALL,
        &*re_cache::DOTNET_WEBBROWSER_NAVIGATE,
        &*re_cache::PS_NET_WEBCLIENT,
        &*re_cache::PERL_LWP_SIMPLE,
        &*re_cache::RUBY_OPEN_URI,
        &*re_cache::GO_HTTP_GET,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps.get(1).or_else(|| caps.get(2));
            let Some(raw) = raw else { continue };
            let chunk = raw.as_str().trim();
            if chunk.starts_with("http://") || chunk.starts_with("https://") {
                push_link(chunk, "server-injection", false, base, site_domain, links);
                n += 1;
            } else if let Some(idx) = chunk.find("http://").or_else(|| chunk.find("https://")) {
                let rest = &chunk[idx..];
                let end = rest
                    .find(|c: char| c == '"' || c == '\'' || c == ' ' || c == '<' || c == '>')
                    .unwrap_or(rest.len().min(300));
                let u = rest[..end].trim();
                if u.starts_with("http://") || u.starts_with("https://") {
                    push_link(u, "server-injection", false, base, site_domain, links);
                    n += 1;
                }
            }
        }
    }
}

/// reqwest/ureq + Java HttpClient/HttpGet + Shell.Application + BitsTransfer + NSURL + chrome.downloads — budgeted #172.
pub(in super::super::super) fn peel_php_java_js_depth_172_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("reqwest::")
                || low.contains("ureq::")
                || low.contains("httprequest.newbuilder")
                || low.contains("httpget")
                || low.contains("httppost")))
            || (has_http
                && (low.contains("shell.application")
                    || low.contains("start-bitstransfer")
                    || low.contains("urlwithstring")
                    || low.contains("nsurl")))
            || (has_http
                && (low.contains("chrome.downloads")
                    || low.contains("browser.downloads")
                    || low.contains("downloads.download")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::RUST_REQWEST_UREQ,
        &*re_cache::JAVA_HTTPCLIENT_URI,
        &*re_cache::JAVA_APACHE_HTTPGET,
        &*re_cache::ASP_SHELL_APPLICATION_OPEN,
        &*re_cache::PS_START_BITSTRANSFER,
        &*re_cache::OBJC_NSURLSESSION_URL,
        &*re_cache::JS_CHROME_DOWNLOADS,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// isahc/surf + Ion + FtpWebRequest + IEX download + NSURLConnection + URL.openStream + cfhttp — budgeted #173.
pub(in super::super::super) fn peel_php_java_js_depth_173_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("isahc::")
                || low.contains("surf::")
                || low.contains("ion.with")
                || low.contains("ftpwebrequest")
                || low.contains("webrequest.create")))
            || (has_http
                && (low.contains("invoke-expression")
                    || low.contains("iex ")
                    || low.contains("iex(")
                    || low.contains("nsurlconnection")
                    || low.contains("openstream")
                    || low.contains("openconnection")
                    || low.contains("cfhttp")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::RUST_ISAH_SURF_HYPER,
        &*re_cache::JAVA_ION_WITH_LOAD,
        &*re_cache::DOTNET_FTPWEBREQUEST,
        &*re_cache::PS_IEX_DOWNLOAD_URL,
        &*re_cache::OBJC_NSURLCONNECTION,
        &*re_cache::JAVA_URL_OPENSTREAM,
        &*re_cache::CF_CFHTTP_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// minreq/attohttpc + Desktop.browse + xdg-open/start + ProcessStartInfo + Volley + reqwest::blocking — budgeted #174.
pub(in super::super::super) fn peel_php_java_js_depth_174_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("minreq::")
                || low.contains("attohttpc::")
                || low.contains("reqwest::blocking")
                || low.contains("desktop")
                || low.contains(".browse(")))
            || (has_http
                && (low.contains("xdg-open")
                    || low.contains("processstartinfo")
                    || low.contains("useshellexecute")
                    || low.contains("stringrequest")
                    || low.contains("new stringrequest")))
            || (has_http
                && (low.contains("\nstart ")
                    || low.contains(" start ")
                    || low.contains("\nopen ")
                    || low.contains(" open ")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::RUST_MINREQ_ATTOHTTPC,
        &*re_cache::JAVA_DESKTOP_BROWSE,
        &*re_cache::NATIVE_XDG_OPEN_START,
        &*re_cache::DOTNET_PROCESSSTARTINFO_URL,
        &*re_cache::JAVA_VOLLEY_STRINGREQUEST,
        &*re_cache::DOTNET_USESHELLEXECUTE_URL,
        &*re_cache::RUST_REQWEST_BLOCKING,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// hyper + Faraday/HTTParty + colly/resty + scrapy + LWP/Mojo UA + curl_easy + Capacitor Http - budgeted #175.
pub(in super::super::super) fn peel_php_java_js_depth_175_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("hyper::")
                || low.contains("faraday")
                || low.contains("httparty")
                || low.contains(".visit(")
                || low.contains("resty")
                || low.contains("scrapy.request")
                || low.contains("lwp::useragent")
                || low.contains("mojo::useragent")
                || low.contains("curl_easy_setopt")
                || low.contains("curlopt_url")
                || low.contains("capacitor")
                || (low.contains("http.get(") && low.contains("url:"))
                || (low.contains("http.request(") && low.contains("url:"))
                || (low.contains("http.post(") && low.contains("url:")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::RUST_HYPER_REQUEST,
        &*re_cache::RUBY_FARADAY_HTTPARTY,
        &*re_cache::GO_COLLY_VISIT,
        &*re_cache::GO_RESTY_R,
        &*re_cache::PY_SCRAPY_REQUEST,
        &*re_cache::PERL_LWP_USERAGENT,
        &*re_cache::PERL_MOJO_USERAGENT,
        &*re_cache::NATIVE_CURL_EASY_URL,
        &*re_cache::MOBILE_CAPACITOR_HTTP,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps.get(1).or_else(|| caps.get(2));
            let Some(raw) = raw else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// WWW::Mechanize + Typhoeus + pycurl/httplib2 + workbox + cordova + RN Linking + unsafeWindow - budgeted #176.
pub(in super::super::super) fn peel_php_java_js_depth_176_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("www::mechanize")
                || low.contains("typhoeus")
                || low.contains("pycurl")
                || low.contains("httplib2")
                || low.contains("workbox")
                || low.contains("cordova")
                || low.contains("linking.openurl")
                || low.contains("unsafewindow"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PERL_WWW_MECHANIZE,
        &*re_cache::RUBY_TYPHOEUS,
        &*re_cache::PY_PYCURL_URL,
        &*re_cache::PY_HTTPLIB2_REQUEST,
        &*re_cache::JS_WORKBOX_ROUTE,
        &*re_cache::MOBILE_CORDOVA_HTTP,
        &*re_cache::MOBILE_RN_LINKING_OPENURL,
        &*re_cache::JS_UNSAFEWINDOW_LOCATION,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Dart Dio/http + Elixir HTTPoison/Tesla + Scala sttp + Clojure + R httr + Julia HTTP + Crystal - budgeted #177.
pub(in super::super::super) fn peel_php_java_js_depth_177_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("dio(")
                || low.contains("dio.")
                || low.contains("http.get(")
                || low.contains("http.post(")
                || low.contains("httpoison")
                || low.contains("tesla.")
                || low.contains("uri\"")
                || low.contains("uri\"http")
                || low.contains("sttp")
                || low.contains("clj-http")
                || low.contains("client/get")
                || low.contains("http/get")
                || low.contains("httr::")
                || low.contains("http.get(")
                || low.contains("http::client")
                || low.contains("location.assign")
                || low.contains("location.replace"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::DART_DIO_HTTP,
        &*re_cache::DART_HTTP_GET,
        &*re_cache::ELIXIR_HTTPOISON_TESLA,
        &*re_cache::SCALA_STTP_URI,
        &*re_cache::CLOJURE_CLJ_HTTP,
        &*re_cache::R_HTTR_HTTP,
        &*re_cache::JULIA_HTTP_GET,
        &*re_cache::CRYSTAL_HTTP_CLIENT,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps.get(1).or_else(|| caps.get(2));
            let Some(raw) = raw else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// aria2c + AF.request + FromBase64String decode + PS EncodedCommand + location assign + Volley Image/Json + http.NewRequest - budgeted #178.
pub(in super::super::super) fn peel_php_java_js_depth_178_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://")
            || low.contains("https://")
            || low.contains("frombase64")
            || low.contains("encodedcommand")
            || low.contains("-enc ");
        has_http
            && (low.contains("aria2c")
                || low.contains("af.request")
                || low.contains("af.download")
                || low.contains("frombase64string")
                || low.contains("encodedcommand")
                || low.contains("-enc ")
                || low.contains("location.href")
                || low.contains("document.location")
                || low.contains("window.location")
                || low.contains("imagerequest")
                || low.contains("jsonobjectrequest")
                || low.contains("jsonarrayrequest")
                || low.contains("http.newrequest"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;

    // literal absolute URL peels
    for re in [
        &*re_cache::NATIVE_ARIA2C_URL,
        &*re_cache::SWIFT_AF_REQUEST,
        &*re_cache::JS_LOCATION_HREF_ASSIGN,
        &*re_cache::JS_DOCUMENT_LOCATION_ASSIGN,
        &*re_cache::JAVA_VOLLEY_IMAGE_JSON_REQUEST,
        &*re_cache::GO_HTTP_NEWREQUEST,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }

    // FromBase64String -> decode UTF-8 absolute URL or embedded URL
    for caps in re_cache::DOTNET_FROMBASE64_B64.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            return;
        }
        let Some(b64) = caps.get(1) else { continue };
        let Some(decoded) = super::super::super::super::text::try_decode_base64_to_utf8(b64.as_str()) else {
            continue;
        };
        n = push_http_urls_from_text(&decoded, base, site_domain, links, n);
    }

    // PowerShell -EncodedCommand UTF-16LE decode
    for caps in re_cache::PS_ENCODED_COMMAND_B64.captures_iter(html) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            return;
        }
        let Some(b64) = caps.get(1) else { continue };
        let Some(decoded) = try_decode_ps_encoded_command(b64.as_str()) else {
            continue;
        };
        n = push_http_urls_from_text(&decoded, base, site_domain, links, n);
    }
}

/// fasthttp + urllib3 + git/pip/npm install URL + frame location + CSS background url + WinExec - budgeted #179.
pub(in super::super::super) fn peel_php_java_js_depth_179_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("fasthttp")
                || low.contains("urllib3")
                || low.contains("git clone")
                || low.contains("git.exe")
                || low.contains("pip install")
                || low.contains("pip3 install")
                || low.contains("npm install")
                || low.contains("npm i ")
                || low.contains("npm add")
                || low.contains("top.location")
                || low.contains("self.location")
                || low.contains("parent.location")
                || low.contains("background-image")
                || low.contains("background:")
                || low.contains("winexec"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::GO_FASTHTTP,
        &*re_cache::PY_URLLIB3_REQUEST,
        &*re_cache::NATIVE_GIT_CLONE_HTTP,
        &*re_cache::NATIVE_PIP_INSTALL_URL,
        &*re_cache::NATIVE_NPM_INSTALL_URL,
        &*re_cache::JS_FRAME_LOCATION_ASSIGN,
        &*re_cache::CSS_BACKGROUND_IMAGE_URL,
        &*re_cache::NATIVE_WINEXEC_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

fn try_decode_ps_encoded_command(b64: &str) -> Option<String> {
    let cleaned: String = b64.chars().filter(|c| !c.is_whitespace()).collect();
    let bytes = super::super::super::super::text::decode_base64_bytes(&cleaned)?;
    if bytes.len() < 4 || bytes.len() % 2 != 0 {
        return None;
    }
    let u16s: Vec<u16> = bytes
        .chunks_exact(2)
        .map(|c| u16::from_le_bytes([c[0], c[1]]))
        .collect();
    let text = String::from_utf16(&u16s).ok()?;
    let control = text
        .chars()
        .filter(|c| c.is_control() && *c != '\n' && *c != '\r' && *c != '\t')
        .count();
    if control > text.len() / 5 {
        return None;
    }
    Some(text)
}

fn push_http_urls_from_text(
    text: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
    mut n: usize,
) -> usize {
    let t = text.trim();
    if (t.starts_with("http://") || t.starts_with("https://")) && t.len() >= 12 {
        let end = t
            .find(|c: char| c.is_whitespace() || c == '\'' || c == '"' || c == '<' || c == '>')
            .unwrap_or(t.len());
        let u = &t[..end];
        if u.len() >= 12 {
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return n;
            }
        }
    }
    static RE: std::sync::OnceLock<regex::Regex> = std::sync::OnceLock::new();
    let re = RE.get_or_init(|| {
        regex::Regex::new(r#"https?://[^\s"'<>]{8,300}"#).expect("url scan")
    });
    for m in re.find_iter(text) {
        if n >= crate::resource::MAX_PEEL_MATCHES {
            break;
        }
        push_link(m.as_str(), "server-injection", false, base, site_domain, links);
        n += 1;
    }
    n
}
