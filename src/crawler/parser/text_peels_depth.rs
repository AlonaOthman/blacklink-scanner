//! Multi-stack IR depth peels (#102–#119) — modular split for file-size / maintainability.
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only (no host mutation / no exploits).

use url::Url;

use super::super::text::re_cache;
use super::super::util::*;
use crate::model::*;

/// PHP heredoc/nowdoc body absolute URLs + .NET HttpClient BaseAddress/PostAsync/SendAsync — budgeted #102.
pub(super) fn peel_php_heredoc_dotnet_http_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("<<<")
            || low.contains("baseaddress")
            || low.contains("postasync")
            || low.contains("putasync")
            || low.contains("deleteasync")
            || low.contains("patchasync")
            || low.contains("sendasync")
            || low.contains("httprequestmessage")
            || low.contains("heredoc")
            || low.contains("nowdoc")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HEREDOC_ABS,
        &*re_cache::DOTNET_BASE_ADDRESS,
        &*re_cache::DOTNET_HTTP_ASYNC,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let body = raw.as_str();
            // Dedicated peels may capture a full heredoc body — hunt first absolute URL.
            if body.starts_with("http://") || body.starts_with("https://") {
                let end = body
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ')' | ']' | ';')
                    })
                    .unwrap_or(body.len().min(300));
                let u = body[..end].trim_end_matches(['/', ',', ';']);
                if u.starts_with("http://") || u.starts_with("https://") {
                    push_link(u, "server-injection", false, base, site_domain, links);
                    n += 1;
                }
                continue;
            }
            if let Some(pos) = body.find("https://").or_else(|| body.find("http://")) {
                let sub = &body[pos..];
                let end = sub
                    .find(|c: char| {
                        c.is_whitespace() || matches!(c, '"' | '\'' | '<' | '>' | ')' | ']' | ';')
                    })
                    .unwrap_or(sub.len().min(300));
                let u = sub[..end].trim_end_matches(['/', ',', ';']);
                if u.starts_with("http://") || u.starts_with("https://") {
                    push_link(u, "server-injection", false, base, site_domain, links);
                    n += 1;
                }
            }
        }
    }
    // HttpRequestMessage constructors often only hit SERVER_INJECT; also cover with cheap regex path via DOTNET_HTTP_ASYNC-like tokens already above.
}

/// PHP get_headers / stream GET-line + Java URI.create / OkHttp Request.Builder.url — budgeted #103.
pub(super) fn peel_php_java_static_depth_103_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("get_headers")
            || low.contains("uri.create")
            || low.contains("request.builder")
            || low.contains("stream_context")
            || low.contains(" http/1.")
            || low.contains("\r\nhttp/1.")
            || (low.contains(".url(") && low.contains("builder"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_GET_HEADERS,
        &*re_cache::JAVA_URI_CREATE,
        &*re_cache::JAVA_OKHTTP_BUILDER_URL,
        &*re_cache::PHP_STREAM_HTTP_HEADER,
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

/// PHP Guzzle base_uri/Client + Java HttpClient.newHttpClient / HttpRequest.newBuilder — budgeted #104.
pub(super) fn peel_php_java_js_depth_104_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("base_uri")
            || low.contains("guzzlehttp")
            || low.contains("newhttpclient")
            || low.contains("httpclient.newhttpclient")
            || low.contains("httprequest.newbuilder")
            || low.contains("newbuilder")
            || (low.contains("guzzle") && low.contains("client"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_GUZZLE_BASE_URI,
        &*re_cache::PHP_GUZZLE_CLIENT,
        &*re_cache::JAVA_HTTPCLIENT_NEW,
        &*re_cache::JAVA_HTTP_REQUEST_BUILDER,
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

/// PHP file_get_html/Httpful + Spring WebClient.builder + Feign.builder — budgeted #105.
pub(super) fn peel_php_java_js_depth_105_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("file_get_html")
            || low.contains("httpful")
            || low.contains("webclient.builder")
            || low.contains("feign.builder")
            || (low.contains("webclient") && low.contains("baseurl"))
            || (low.contains("feign") && low.contains(".target"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_FILE_GET_HTML,
        &*re_cache::PHP_HTTPFUL,
        &*re_cache::JAVA_WEBCLIENT_BUILDER,
        &*re_cache::JAVA_FEIGN_TARGET,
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

/// PHP Symfony HttpClient/Unirest + Java Retrofit @GET + OkHttpClient.Builder — budgeted #106.
pub(super) fn peel_php_java_js_depth_106_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("httpclient::create")
            || low.contains("unirest")
            || low.contains("@get(")
            || low.contains("@post(")
            || low.contains("okhttpclient.builder")
            || low.contains("retrofit")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_SYMFONY_HTTP_CLIENT,
        &*re_cache::PHP_UNIREST,
        &*re_cache::JAVA_RETROFIT_HTTP,
        &*re_cache::JAVA_OKHTTP_CLIENT_BUILDER,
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

/// PHP Buzz/stream_socket_client + Java URL.openStream/CloseableHttpClient — budgeted #107.
pub(super) fn peel_php_java_js_depth_107_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("buzz")
            || low.contains("stream_socket_client")
            || low.contains("openstream")
            || low.contains("closeablehttpclient")
            || low.contains("httpclients.createdefault")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_BUZZ,
        &*re_cache::PHP_STREAM_SOCKET_CLIENT,
        &*re_cache::JAVA_URL_OPEN_STREAM,
        &*re_cache::JAVA_CLOSEABLE_HTTP_GET,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let token = raw.as_str().trim();
            // stream_socket_client may capture host:port without scheme
            if token.starts_with("http://") || token.starts_with("https://") {
                push_link(token, "server-injection", false, base, site_domain, links);
                n += 1;
            } else if token.contains('.') && !token.contains(' ') {
                let host = token.split('/').next().unwrap_or(token);
                let host = host.split(':').next().unwrap_or(host);
                if host.contains('.') {
                    let as_url = format!("https://{host}/");
                    push_link(&as_url, "server-injection", false, base, site_domain, links);
                    n += 1;
                }
            }
        }
    }
}

/// PHP PSR-7 Request/update_option + Java HttpClient send + axios.create baseURL — budgeted #108.
pub(super) fn peel_php_java_js_depth_108_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("new request")
            || low.contains("guzzlehttp") && low.contains("psr7")
            || low.contains("nyholm") && low.contains("psr7")
            || low.contains("update_option")
            || low.contains("bodyhandlers")
            || low.contains("axios.create")
            || low.contains("baseurl")
            || low.contains("gm_xmlhttprequest")
            || low.contains("ofetch(")
            || low.contains("ky(")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_PSR7_REQUEST,
        &*re_cache::PHP_UPDATE_OPTION_URL,
        &*re_cache::JAVA_HTTP_SEND_BODYHANDLERS,
        &*re_cache::JS_AXIOS_BASEURL,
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

/// PHP WP_Http/Request::create + Java HttpURLConnection + got.extend — budgeted #109.
pub(super) fn peel_php_java_js_depth_109_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("wp_http")
            || low.contains("request::create")
            || low.contains("httpfoundation")
            || low.contains("httpurlconnection")
            || low.contains("urlconnection")
            || low.contains("got.extend")
            || low.contains("prefixurl")
            || low.contains("undici.request")
            || low.contains("caches.open")
            || low.contains("superagent")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_WP_HTTP,
        &*re_cache::PHP_HTTPFOUNDATION_CREATE,
        &*re_cache::JAVA_HTTPURLCONNECTION,
        &*re_cache::JS_GOT_PREFIX,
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

/// PHP HTTP_Request2/Httplug + Java RestClient/RequestBuilder — budgeted #110.
pub(super) fn peel_php_java_js_depth_110_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http_request2")
            || low.contains("createrequest")
            || low.contains("php-http")
            || low.contains("httplug")
            || low.contains("restclient")
            || low.contains("requestbuilder")
            || low.contains("location.assign")
            || low.contains("location.replace")
            || low.contains("dangerouslysetinnerhtml")
            || low.contains("__html")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_REQUEST2,
        &*re_cache::PHP_HTTPLUG_CREATE,
        &*re_cache::JAVA_RESTCLIENT_URI,
        &*re_cache::JAVA_REQUEST_BUILDER,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            // PHP_HTTP_REQUEST2 may use group 1 (ctor) or group 2 (setURL).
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

/// PHP DOM/copy/readfile + Java WebTarget/AsyncHttp — budgeted #111.
pub(super) fn peel_php_java_js_depth_111_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("domdocument")
            || low.contains("loadhtmlfile")
            || low.contains("loadhtml")
            || low.contains("copy(")
            || low.contains("readfile(")
            || low.contains("fopen(")
            || low.contains(".target(")
            || low.contains("webtarget")
            || low.contains("prepareget")
            || low.contains("preparepost")
            || low.contains("asynchttpclient")
            || low.contains("location =")
            || low.contains("location=")
            || low.contains("pushstate")
            || low.contains("replacestate")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_DOM_LOAD,
        &*re_cache::PHP_COPY_READFILE,
        &*re_cache::JAVA_WEB_TARGET,
        &*re_cache::JAVA_ASYNC_HTTP,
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

/// PHP Amp/PECL HttpRequest + Java URIBuilder + .NET WebRequest — budgeted #112.
pub(super) fn peel_php_java_js_depth_112_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("amp\\http")
            || low.contains("amp/http")
            || low.contains("httprequest")
            || low.contains("uribuilder")
            || low.contains("webrequest.create")
            || low.contains("httpwebrequest")
            || low.contains("createhttp")
            || low.contains("http-equiv")
            || low.contains("chrome.tabs")
            || low.contains("browser.tabs")
            || low.contains("chrome.runtime")
            || low.contains("browser.runtime")
            || low.contains("registercontentscripts")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_AMP_REQUEST,
        &*re_cache::PHP_PECL_HTTP,
        &*re_cache::JAVA_URI_BUILDER,
        &*re_cache::DOTNET_WEBREQUEST_CREATE,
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

/// PHP file/Guzzle yield + Java Fluent + .NET WebClient Download — budgeted #113.
pub(super) fn peel_php_java_js_depth_113_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("file(")
            || low.contains("yield new")
            || low.contains("request.get")
            || low.contains("request.post")
            || low.contains("fluent.get")
            || low.contains("fluent.post")
            || low.contains("downloadstring")
            || low.contains("downloadfile")
            || low.contains("downloaddata")
            || low.contains("clients.openwindow")
            || low.contains("postmessage")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_FILE_REMOTE,
        &*re_cache::PHP_GUZZLE_POOL_REQ,
        &*re_cache::JAVA_FLUENT_HTTP,
        &*re_cache::DOTNET_WEBCLIENT_DOWNLOAD,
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

/// PHP Laravel async/pool + Java WebClient.create/HttpGet — budgeted #114.
pub(super) fn peel_php_java_js_depth_114_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::async")
            || low.contains("$pool")
            || low.contains("http::pool")
            || low.contains("webclient.create")
            || low.contains("new httpget")
            || low.contains("new httppost")
            || low.contains("new httpput")
            || low.contains("new httpdelete")
            || low.contains("outerhtml")
            || low.contains("srcdoc")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_LARAVEL_HTTP_ASYNC,
        &*re_cache::PHP_LARAVEL_POOL_GET,
        &*re_cache::JAVA_WEBCLIENT_CREATE,
        &*re_cache::JAVA_HTTP_GET_CTOR,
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

/// PHP Laravel withOptions/baseUrl + Java HttpClients.custom + .NET GetStringAsync — budgeted #115.
pub(super) fn peel_php_java_js_depth_115_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withoptions")
            || low.contains("http::baseurl")
            || low.contains("base_uri")
            || low.contains("httpclients.")
            || low.contains("createdefault")
            || low.contains("getstringasync")
            || low.contains("getbytearrayasync")
            || low.contains("getstreamasync")
            || low.contains("getasync(")
            || low.contains("fetch(`")
            || low.contains("document.write(`")
            || low.contains("document.writeln(`")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_LARAVEL_WITH_OPTIONS_BASE,
        &*re_cache::PHP_LARAVEL_BASEURL,
        &*re_cache::JAVA_HTTPCLIENTS_CUSTOM,
        &*re_cache::DOTNET_GETSTRING_ASYNC,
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

/// PHP wp_remote/file_put + Java new URI + .NET DownloadStringTaskAsync — budgeted #116.
pub(super) fn peel_php_java_js_depth_116_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("wp_remote_")
            || low.contains("file_put_contents")
            || low.contains("new uri")
            || low.contains("downloadstringtaskasync")
            || low.contains("import.meta")
            || low.contains("import(`")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_WP_REMOTE_GET,
        &*re_cache::PHP_FILE_PUT_REMOTE,
        &*re_cache::JAVA_NEW_URI,
        &*re_cache::DOTNET_DOWNLOAD_TASK,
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

/// PHP wp_safe_remote/Requests multi + Java RestTemplate.exchange + .NET HttpRequestMessage — budgeted #118.
pub(super) fn peel_php_java_js_depth_118_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("wp_safe_remote")
            || low.contains("request_multiple")
            || low.contains("resttemplate")
            || low.contains(".exchange(")
            || low.contains("httprequestmessage")
            || low.contains("bun.fetch")
            || low.contains("deno.fetch")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_WP_SAFE_REMOTE,
        &*re_cache::PHP_REQUESTS_MULTI,
        &*re_cache::JAVA_RESTTEMPLATE_EXCHANGE,
        &*re_cache::DOTNET_HTTP_REQUEST_MESSAGE,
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

/// PHP curl_multi/Guzzle Pool + Java RequestEntity + .NET CreateClient — budgeted #119.
pub(super) fn peel_php_java_js_depth_119_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("curl_setopt")
            || low.contains("curlopt_url")
            || low.contains("curl_multi")
            || low.contains("pool::batch")
            || low.contains("new pool")
            || low.contains("requestentity")
            || low.contains("createclient")
            || low.contains("iframe")
            || low.contains("new function")
            || low.contains("eval(`")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_CURL_MULTI_URL,
        &*re_cache::PHP_GUZZLE_POOL_BATCH,
        &*re_cache::JAVA_REQUEST_ENTITY,
        &*re_cache::DOTNET_CREATE_CLIENT_GET,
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
