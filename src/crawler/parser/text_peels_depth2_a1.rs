//! Multi-stack IR depth peels — depth2 band A subsegment (#2141).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_a` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// PHP Http::withHeaders/add_query_arg + Java WebClient.mutate + .NET new Uri — budgeted #120.
pub(in super::super::super) fn peel_php_java_js_depth_120_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withheaders")
            || low.contains("add_query_arg")
            || low.contains("webclient")
            || low.contains(".mutate")
            || low.contains("new uri")
            || low.contains("location.href")
            || low.contains("setattributens")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITH_HEADERS,
        &*re_cache::PHP_ADD_QUERY_ARG,
        &*re_cache::JAVA_WEBCLIENT_MUTATE,
        &*re_cache::DOTNET_NEW_URI,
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

/// PHP Http::attach/fake + Java OkHttp newCall + .NET StringContent — budgeted #121.
pub(in super::super::super) fn peel_php_java_js_depth_121_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::attach")
            || low.contains("http::fake")
            || low.contains("http::sequence")
            || low.contains("preventstrayrequests")
            || low.contains("newcall")
            || low.contains("stringcontent")
            || low.contains("formurlencodedcontent")
            || low.contains("multipartformdatacontent")
            || low.contains("insertadjacenthtml")
            || low.contains("new worker")
            || low.contains("new sharedworker")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_ATTACH,
        &*re_cache::PHP_HTTP_SEQUENCE,
        &*re_cache::JAVA_OKHTTP_NEWCALL,
        &*re_cache::DOTNET_STRING_CONTENT_URI,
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

/// PHP Http::withToken/asForm + Java Retrofit.baseUrl + .NET SendAsync — budgeted #122.
pub(in super::super::super) fn peel_php_java_js_depth_122_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withtoken")
            || low.contains("http::withbasicauth")
            || low.contains("http::asform")
            || low.contains("http::asjson")
            || low.contains("http::acceptjson")
            || low.contains("retrofit.builder")
            || low.contains(".baseurl(")
            || low.contains("sendasync")
            || low.contains("import.meta.resolve")
            || low.contains("object.defineproperty")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITH_TOKEN,
        &*re_cache::PHP_HTTP_AS_FORM_JSON,
        &*re_cache::JAVA_RETROFIT_BASEURL,
        &*re_cache::DOTNET_SEND_ASYNC_URL,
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

/// PHP Http::retry/timeout/withBody + Java RestAssured.given + .NET Json ext — budgeted #123.
pub(in super::super::super) fn peel_php_java_js_depth_123_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::retry")
            || low.contains("http::timeout")
            || low.contains("http::connecttimeout")
            || low.contains("http::withbody")
            || low.contains("http::withcookies")
            || low.contains("http::withqueryparameters")
            || low.contains("http::throw")
            || low.contains("restassured")
            || low.contains("given()")
            || low.contains("getfromjsonasync")
            || low.contains("postasjsonasync")
            || low.contains("putasjsonasync")
            || low.contains("reflect.set")
            || low.contains("url.parse")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_RETRY_TIMEOUT,
        &*re_cache::JAVA_RESTASSURED_GIVEN,
        &*re_cache::DOTNET_JSON_EXT_ASYNC,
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

/// PHP Http::withUserAgent/withMiddleware + Java baseUri + .NET ReadFromJsonAsync — budgeted #124.
pub(in super::super::super) fn peel_php_java_js_depth_124_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withuseragent")
            || low.contains("http::withmiddleware")
            || low.contains("http::withdigestauth")
            || low.contains("http::withrequestmiddleware")
            || low.contains("http::withresponsemiddleware")
            || low.contains(".baseuri(")
            || low.contains("newbuilder()")
            || low.contains("readfromjsonasync")
            || low.contains("navigation.navigate")
            || low.contains("globalthis.location")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_USERAGENT_MW,
        &*re_cache::JAVA_HTTPCLIENT_BASEURI,
        &*re_cache::DOTNET_READ_FROM_JSON,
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

/// PHP Http::beforeSending/withUrlParameters + Java RestClient.create + .NET RequestUri — budgeted #125.
pub(in super::super::super) fn peel_php_java_js_depth_125_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::beforesending")
            || low.contains("http::withurlparameters")
            || low.contains("http::withurlparameter")
            || low.contains("http::replaceheaders")
            || low.contains("http::globalrequestmiddleware")
            || low.contains("http::globalresponsemiddleware")
            || low.contains("restclient.create")
            || low.contains("restclient.builder")
            || low.contains(".requesturi")
            || low.contains("createscripturl")
            || low.contains("top.location")
            || low.contains("parent.location")
            || low.contains("self.location")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_BEFORE_SENDING,
        &*re_cache::JAVA_RESTCLIENT_CREATE,
        &*re_cache::DOTNET_REQUEST_URI,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            // JAVA_RESTCLIENT_CREATE may capture group 1 (create) or group 2 (builder.baseUrl)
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

/// PHP Http::when/unless + Java UriComponentsBuilder + .NET UriBuilder — budgeted #126.
pub(in super::super::super) fn peel_php_java_js_depth_126_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::when")
            || low.contains("http::unless")
            || low.contains("uricomponentsbuilder")
            || low.contains("fromhttpurl")
            || low.contains("fromuristring")
            || low.contains("new uribuilder")
            || low.contains("document.url")
            || low.contains("new request")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WHEN_UNLESS,
        &*re_cache::JAVA_URI_COMPONENTS_BUILDER,
        &*re_cache::DOTNET_URI_BUILDER,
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

/// PHP Http::withHeader + Java WebTestClient + .NET UriKind.Absolute — budgeted #127.
pub(in super::super::super) fn peel_php_java_js_depth_127_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withheader(")
            || low.contains("webtestclient")
            || low.contains("bindtoserver")
            || low.contains("urikind.absolute")
            || low.contains("urikind.relativeorabsolute")
            || low.contains("document.documenturi")
            || low.contains("window.name")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITH_HEADER,
        &*re_cache::JAVA_WEBTESTCLIENT_BASEURL,
        &*re_cache::DOTNET_URI_KIND_ABSOLUTE,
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

/// PHP Http::maxRedirects/retryUntil + Java RestTemplateBuilder.rootUri + .NET Uri.TryCreate — budgeted #128.
pub(in super::super::super) fn peel_php_java_js_depth_128_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::maxredirects")
            || low.contains("http::retryuntil")
            || low.contains("resttemplatebuilder")
            || low.contains(".rooturi(")
            || low.contains("uri.trycreate")
            || low.contains("document.baseuri")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_MAX_REDIRECTS,
        &*re_cache::JAVA_RESTTEMPLATE_ROOT_URI,
        &*re_cache::DOTNET_URI_TRY_CREATE,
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

/// PHP Http::withoutVerifying/asMultipart + Java RestAssured.baseURI + .NET WebProxy — budgeted #129.
pub(in super::super::super) fn peel_php_java_js_depth_129_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withoutverifying")
            || low.contains("http::asmultipart")
            || low.contains("restassured.baseuri")
            || low.contains(".baseuri(")
            || low.contains("new webproxy")
            || low.contains("location.origin")
            || low.contains("contentwindow.location")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITHOUT_VERIFYING,
        &*re_cache::JAVA_RESTASSURED_BASE_URI,
        &*re_cache::DOTNET_WEB_PROXY,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            // JAVA may capture group 1 (baseURI=) or group 2 (.baseUri())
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

/// PHP Http::withoutRedirecting + Java ClassicRequestBuilder/DefaultUriBuilderFactory + .NET UploadData — budgeted #130.
pub(in super::super::super) fn peel_php_java_js_depth_130_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withoutredirecting")
            || low.contains("classicrequestbuilder")
            || low.contains("defaulturibuilderfactory")
            || low.contains("uploaddata")
            || low.contains("uploadvalues")
            || low.contains("object.assign")
            || low.contains("contentdocument.location")
            || low.contains("form.action")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITHOUT_REDIRECTING,
        &*re_cache::JAVA_CLASSIC_REQUEST_BUILDER,
        &*re_cache::JAVA_DEFAULT_URI_BUILDER_FACTORY,
        &*re_cache::DOTNET_UPLOAD_DATA_VALUES,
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

/// PHP Http::withResponseHandler/bodyFormat/asString + Java UriTemplate/ServletUriComponentsBuilder + .NET UploadFile — budgeted #131.
pub(in super::super::super) fn peel_php_java_js_depth_131_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withresponsehandler")
            || low.contains("http::bodyformat")
            || low.contains("http::asstring")
            || low.contains("new uritemplate")
            || low.contains("servleturicomponentsbuilder")
            || low.contains("uploadfile")
            || low.contains("openwrite")
            || low.contains("axios.defaults")
            || low.contains("ky.create")
            || low.contains("ofetch.create")
            || low.contains("location.host")
            || low.contains("location.hostname")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_RESPONSE_HANDLER,
        &*re_cache::JAVA_URI_TEMPLATE,
        &*re_cache::JAVA_SERVLET_URI_COMPONENTS,
        &*re_cache::DOTNET_UPLOAD_FILE_OPENWRITE,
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

/// PHP Http::globalOptions base_uri + Java HttpUrl/RestAssured.basePath + .NET OpenRead — budgeted #132.
pub(in super::super::super) fn peel_php_java_js_depth_132_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::globaloptions")
            || low.contains("httpurl.parse")
            || low.contains("httpurl.get")
            || low.contains("restassured.basepath")
            || low.contains("openread")
            || low.contains("url.canparse")
            || low.contains("location.hash")
            || low.contains("location.search")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_GLOBAL_OPTIONS,
        &*re_cache::JAVA_HTTPURL_PARSE,
        &*re_cache::JAVA_RESTASSURED_BASE_PATH,
        &*re_cache::DOTNET_OPENREAD_ASYNC,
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

/// PHP Http::replaceOptions + Java Jsoup/basePath + .NET RestClient.Execute — budgeted #133.
pub(in super::super::super) fn peel_php_java_js_depth_133_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::replaceoptions")
            || low.contains("jsoup.connect")
            || low.contains(".basepath(")
            || low.contains("restrequest")
            || low.contains("ky.extend")
            || low.contains("registerprotocolhandler")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_REPLACE_OPTIONS,
        &*re_cache::JAVA_JSOUP_CONNECT,
        &*re_cache::JAVA_RESTASSURED_BASE_PATH_FN,
        &*re_cache::DOTNET_RESTCLIENT_EXECUTE,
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

/// PHP Http::stubUrl + Java Unirest.get/post + .NET GetJsonAsync — budgeted #134.
pub(in super::super::super) fn peel_php_java_js_depth_134_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::stuburl")
            || low.contains("unirest.get")
            || low.contains("unirest.post")
            || low.contains("unirest.put")
            || low.contains("unirest.delete")
            || low.contains("getjsonasync")
            || low.contains("postjsonasync")
            || low.contains("putjsonasync")
            || low.contains("patchjsonasync")
            || low.contains("serviceworker.register")
            || low.contains("import.meta.url")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_STUB_URL,
        &*re_cache::JAVA_KONG_UNIREST,
        &*re_cache::DOTNET_GETJSON_ASYNC,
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

/// PHP Http::assertSent + Java Unirest.config.defaultBaseUrl + .NET PatchAsJsonAsync — budgeted #135.
pub(in super::super::super) fn peel_php_java_js_depth_135_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::assertsent")
            || low.contains("http::assertnotsent")
            || low.contains("http::assertsentinorder")
            || low.contains("unirest.config")
            || low.contains("defaultbaseurl")
            || low.contains("patchasjsonasync")
            || low.contains("caches.match")
            || low.contains("document.domain")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_ASSERT_SENT,
        &*re_cache::JAVA_UNIREST_DEFAULT_BASE,
        &*re_cache::DOTNET_PATCH_AS_JSON,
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

/// PHP Http::withOptions proxy + Java Unirest.spawnInstance + .NET Flurl AllowAnyHttpStatus — budgeted #136.
pub(in super::super::super) fn peel_php_java_js_depth_136_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        (low.contains("http::withoptions") && low.contains("proxy"))
            || low.contains("unirest.spawninstance")
            || low.contains("allowanyhttpstatus")
            || low.contains("withtimeout")
            || low.contains("caches.add")
            || low.contains("respondwith")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITH_OPTIONS_PROXY,
        &*re_cache::JAVA_UNIREST_SPAWN_INSTANCE,
        &*re_cache::DOTNET_FLURL_ALLOW_ANY,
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

/// PHP Http::dd/dump + Java Unirest.primaryInstance + .NET DeleteAsJson/DownloadFile — budgeted #137.
pub(in super::super::super) fn peel_php_java_js_depth_137_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::dd")
            || low.contains("http::dump")
            || low.contains("unirest.primaryinstance")
            || low.contains("deleteasjsonasync")
            || low.contains("downloadfiletaskasync")
            || low.contains("uploadstringtaskasync")
            || low.contains("new notification")
            || low.contains("shownotification")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_DD_DUMP,
        &*re_cache::JAVA_UNIREST_PRIMARY_INSTANCE,
        &*re_cache::DOTNET_DELETE_DOWNLOAD_UPLOAD,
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

/// PHP Http::withOptions chain + Java Unirest.request + .NET FlurlHttp/OAuth — budgeted #138.
pub(in super::super::super) fn peel_php_java_js_depth_138_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        (low.contains("http::withoptions") && low.contains("->"))
            || low.contains("unirest.request")
            || low.contains("flurlhttp.configureclient")
            || low.contains("withoauthbearertoken")
            || (low.contains("prefetch") && low.contains("href"))
            || (low.contains("preload") && low.contains("href"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITH_OPTIONS_CHAIN,
        &*re_cache::JAVA_UNIREST_REQUEST,
        &*re_cache::DOTNET_FLURL_CFG_OAUTH,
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

/// PHP Http::sink + Java Unirest.options + .NET *TaskAsync IO — budgeted #139.
pub(in super::super::super) fn peel_php_java_js_depth_139_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::sink")
            || low.contains("unirest.options")
            || low.contains("downloaddatataskasync")
            || low.contains("openwritetaskasync")
            || low.contains("openreadtaskasync")
            || low.contains("uploaddatataskasync")
            || low.contains("navigator.share")
            || low.contains("fetchlater")
            || low.contains("speculationrules")
            || (low.contains("urls") && low.contains("http") && low.contains("prefetch"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_SINK,
        &*re_cache::JAVA_UNIREST_OPTIONS,
        &*re_cache::DOTNET_TASK_IO_ASYNC,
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
