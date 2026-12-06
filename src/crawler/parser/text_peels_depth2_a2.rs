//! Multi-stack IR depth peels — depth2 band A subsegment (#2141).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_a` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// PHP Http::accept + Java ClientBuilder.target + .NET UploadValues/OpenWriteAsync — budgeted #140.
pub(in super::super::super) fn peel_php_java_js_depth_140_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::accept")
            || low.contains("clientbuilder.newclient")
            || low.contains("uploadvaluestaskasync")
            || low.contains("openwriteasync")
            || low.contains("postmessage")
            || low.contains("replacewith")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_ACCEPT,
        &*re_cache::JAVA_CLIENTBUILDER_TARGET,
        &*re_cache::DOTNET_UPLOADVALUES_OPENWRITE_ASYNC,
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

/// PHP Http::throwUnlessStatus/throwIfStatus + Java ClientBuilder.newBuilder + .NET CreateHttp — budgeted #141.
pub(in super::super::super) fn peel_php_java_js_depth_141_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::throwunlessstatus")
            || low.contains("http::throwifstatus")
            || low.contains("clientbuilder.newbuilder")
            || low.contains("webrequest.createhttp")
            || low.contains("new url(")
            || low.contains("new url (")
            || low.contains("replacechildren")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_THROW_STATUS,
        &*re_cache::JAVA_CLIENTBUILDER_NEWBUILDER,
        &*re_cache::DOTNET_WEBREQUEST_CREATEHTTP,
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

/// PHP Http::createPendingRequest + Java Unirest.head/delete + .NET UploadFileTaskAsync — budgeted #142.
pub(in super::super::super) fn peel_php_java_js_depth_142_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::creatependingrequest")
            || low.contains("unirest.head")
            || low.contains("unirest.delete")
            || low.contains("uploadfiletaskasync")
            || low.contains("broadcastchannel")
            || low.contains("clients.matchall")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_CREATE_PENDING,
        &*re_cache::JAVA_UNIREST_HEAD_DELETE,
        &*re_cache::DOTNET_UPLOADFILE_TASK_ASYNC,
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

/// PHP Http::fakeSequence + Java Unirest.patch + .NET WithClient — budgeted #143.
pub(in super::super::super) fn peel_php_java_js_depth_143_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::fakesequence")
            || low.contains("unirest.patch")
            || low.contains("withclient")
            || low.contains("port1.postmessage")
            || low.contains("port2.postmessage")
            || (low.contains("keepalive") && low.contains("fetch"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_FAKE_SEQUENCE,
        &*re_cache::JAVA_UNIREST_PATCH,
        &*re_cache::DOTNET_FLURL_WITH_CLIENT,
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

/// PHP Http::withDefaultHeaders + Java ResteasyClientBuilder + .NET DeleteFromJsonAsync — budgeted #144.
pub(in super::super::super) fn peel_php_java_js_depth_144_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::withdefaultheaders")
            || low.contains("resteasyclientbuilder")
            || low.contains("deletefromjsonasync")
            || low.contains("requestidlecallback")
            || low.contains("scheduler.posttask")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_WITH_DEFAULT_HEADERS,
        &*re_cache::JAVA_RESTEASY_TARGET,
        &*re_cache::DOTNET_DELETE_FROM_JSON,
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

/// PHP Http::send + Java new URI (#116 reuse) + .NET UploadStringAsync — budgeted #145.
pub(in super::super::super) fn peel_php_java_js_depth_145_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::send")
            || low.contains("new uri(")
            || low.contains("new uri (")
            || low.contains("uploadstringasync")
            || (low.contains("priority") && low.contains("fetch"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_SEND,
        &*re_cache::JAVA_NEW_URI,
        &*re_cache::DOTNET_UPLOAD_STRING_ASYNC,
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

/// PHP Http::acceptJson + Java new URL + .NET PostAsXmlAsync — budgeted #146.
pub(in super::super::super) fn peel_php_java_js_depth_146_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::acceptjson")
            || low.contains("new url(")
            || low.contains("new url (")
            || low.contains("postasxmlasync")
            || (low.contains("credentials") && low.contains("fetch"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_ACCEPT_JSON,
        &*re_cache::JAVA_NEW_URL,
        &*re_cache::DOTNET_POST_AS_XML_ASYNC,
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

/// PHP Http::asMultipart + Java BasicHttpRequest + .NET PutAsXmlAsync — budgeted #147.
pub(in super::super::super) fn peel_php_java_js_depth_147_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("http::asmultipart")
            || low.contains("basichttprequest")
            || low.contains("putasxmlasync")
            || (low.contains("mode:") && low.contains("fetch"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_HTTP_AS_MULTIPART,
        &*re_cache::JAVA_BASIC_HTTP_REQUEST,
        &*re_cache::DOTNET_PUT_AS_XML_ASYNC,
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

/// PHP Guzzle requestAsync/verbAsync + Java Feign @RequestLine + .NET PostAsFormAsync — budgeted #148.
pub(in super::super::super) fn peel_php_java_js_depth_148_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("requestasync")
            || low.contains("getasync")
            || low.contains("postasync")
            || low.contains("putasync")
            || low.contains("deleteasync")
            || low.contains("patchasync")
            || low.contains("headasync")
            || low.contains("@requestline")
            || low.contains("requestline")
            || low.contains("postasformasync")
            || low.contains("putasformasync")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_GUZZLE_REQUEST_ASYNC,
        &*re_cache::PHP_GUZZLE_VERB_ASYNC,
        &*re_cache::JAVA_FEIGN_REQUEST_LINE,
        &*re_cache::DOTNET_POST_AS_FORM_ASYNC,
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

/// PHP download_url/media_sideload + Java Vert.x *Abs + .NET Refit RestService.For — budgeted #149.
pub(in super::super::super) fn peel_php_java_js_depth_149_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        low.contains("download_url")
            || low.contains("media_sideload_image")
            || low.contains("getabs")
            || low.contains("postabs")
            || low.contains("putabs")
            || low.contains("deleteabs")
            || low.contains("patchabs")
            || low.contains("headabs")
            || low.contains("restservice.for")
            || low.contains("restservice")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_DOWNLOAD_URL,
        &*re_cache::PHP_MEDIA_SIDELOAD_IMAGE,
        &*re_cache::JAVA_VERTX_ABS,
        &*re_cache::DOTNET_REFIT_REST_SERVICE,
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

/// PHP copy/WP_Http::request + Java URI.create + .NET GetByteArrayAsync/GetStreamAsync — budgeted #150.
pub(in super::super::super) fn peel_php_java_js_depth_150_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && low.contains("copy("))
            || low.contains("wp_http::request")
            || (has_http && low.contains("uri.create"))
            || low.contains("getbytearrayasync")
            || low.contains("getstreamasync")
            || low.contains("getstringasync")
            || low.contains("new request")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_COPY_REMOTE,
        &*re_cache::PHP_WP_HTTP_REQUEST,
        &*re_cache::JAVA_URI_CREATE,
        &*re_cache::DOTNET_GET_BYTE_STREAM_ASYNC,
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

/// PHP wp_remote_request + Java setRequestProperty Referer + .NET Headers Referer — budgeted #151.
pub(in super::super::super) fn peel_php_java_js_depth_151_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        low.contains("wp_remote_request")
            || (has_http && low.contains("setrequestproperty"))
            || (has_http
                && low.contains(".headers")
                && (low.contains("referer") || low.contains("location") || low.contains("origin")))
            || low.contains("navigation.navigate")
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_WP_REMOTE_REQUEST,
        &*re_cache::JAVA_SET_REQUEST_PROPERTY,
        &*re_cache::DOTNET_WEBCLIENT_HEADERS_REFERER,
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

/// PHP CURLOPT_REFERER + Java header/set Referer + .NET TryAddWithoutValidation — budgeted #152.
pub(in super::super::super) fn peel_php_java_js_depth_152_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        low.contains("curlopt_referer")
            || low.contains("tryaddwithoutvalidation")
            || (has_http
                && (low.contains("setrequestheader")
                    || (low.contains(".header(")
                        && (low.contains("referer")
                            || low.contains("origin")
                            || low.contains("location")))
                    || (low.contains(".set(")
                        && (low.contains("referer")
                            || low.contains("\"origin\"")
                            || low.contains("'origin'")))))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_CURL_REFERER,
        &*re_cache::JAVA_HEADER_REFERER,
        &*re_cache::DOTNET_TRY_ADD_WITHOUT_VALIDATION,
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

/// PHP CURLOPT_HTTPHEADER ref + Java setHeader/addHeader + .NET DefaultRequestHeaders — budgeted #153.
pub(in super::super::super) fn peel_php_java_js_depth_153_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        low.contains("curlopt_httpheader")
            || low.contains("defaultrequestheaders")
            || (has_http
                && (low.contains("referer") || low.contains("origin") || low.contains("location"))
                && (low.contains("setheader")
                    || low.contains("addheader")
                    || low.contains(".append(")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_CURL_HTTPHEADER_REF,
        &*re_cache::JAVA_SET_ADD_HEADER_REF,
        &*re_cache::DOTNET_DEFAULT_REQUEST_HEADERS,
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

/// PHP imagecreatefrom/getimagesize + Java ImageIO.read + .NET BitmapImage.UriSource — budgeted #154.
pub(in super::super::super) fn peel_php_java_js_depth_154_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && low.contains("imagecreatefrom"))
            || (has_http && low.contains("getimagesize"))
            || (has_http && low.contains("imageio.read"))
            || low.contains("urisource")
            || (has_http && low.contains("new image") && low.contains(".src"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_IMAGECREATEFROM_REMOTE,
        &*re_cache::PHP_GETIMAGESIZE_REMOTE,
        &*re_cache::JAVA_IMAGEIO_READ_URL,
        &*re_cache::DOTNET_BITMAPIMAGE_URISOURCE,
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

/// PHP Imagick/exif + Java Commons URL fetch + .NET MagickImage — budgeted #155.
pub(in super::super::super) fn peel_php_java_js_depth_155_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && (low.contains("imagick") || low.contains("readimage")))
            || (has_http && low.contains("exif_read_data"))
            || (has_http
                && (low.contains("fileutils.copyurltofile") || low.contains("ioutils.tobytearray")))
            || (has_http && low.contains("magickimage"))
            || (has_http && low.contains("openwindow"))
            || (has_http && low.contains("window.open"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_IMAGICK_REMOTE,
        &*re_cache::PHP_EXIF_READ_DATA,
        &*re_cache::JAVA_COMMONS_URL_FETCH,
        &*re_cache::DOTNET_MAGICKIMAGE,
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

/// PHP str_get_html + Java Toolkit.createImage + .NET Process.Start URL — budgeted #156.
pub(in super::super::super) fn peel_php_java_js_depth_156_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && low.contains("str_get_html"))
            || (has_http && low.contains("createimage"))
            || (has_http && low.contains("process.start"))
            || (has_http && low.contains("importscripts"))
            || (has_http && (low.contains("new worker") || low.contains("new sharedworker")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_STR_GET_HTML,
        &*re_cache::JAVA_TOOLKIT_CREATEIMAGE,
        &*re_cache::DOTNET_PROCESS_START_URL,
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

/// PHP wp_remote_fopen + Java Jsoup.parse URL + .NET LaunchUriAsync/CoreWebView2.Navigate — budgeted #157.
pub(in super::super::super) fn peel_php_java_js_depth_157_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && low.contains("wp_remote_fopen"))
            || (has_http && low.contains("jsoup.parse"))
            || (has_http
                && (low.contains("launchuriasync") || low.contains("corewebview2.navigate")))
            || (has_http
                && (low.contains("location.assign")
                    || low.contains("location.replace")
                    || low.contains("location.href")
                    || low.contains("location=`")
                    || low.contains("location =`")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_WP_REMOTE_FOPEN,
        &*re_cache::JAVA_JSOUP_PARSE_URL,
        &*re_cache::DOTNET_LAUNCH_NAVIGATE_URL,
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

/// PHP/COM WinHttp Open + Java Fuel + URLDownloadToFile — budgeted #158.
pub(in super::super::super) fn peel_php_java_js_depth_158_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http && low.contains("winhttp"))
            || (has_http
                && (low.contains("fuel.get")
                    || low.contains("fuel.post")
                    || low.contains("fuel.put")
                    || low.contains("fuel.delete")
                    || low.contains("fuel.head")
                    || low.contains("fuel.patch")))
            || (has_http && low.contains("urldownloadtofile"))
            || (has_http
                && (low.contains("pushstate")
                    || low.contains("replacestate")
                    || low.contains("router.push")
                    || low.contains("router.replace")
                    || low.contains("router.navigate")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_WINHTTP_OPEN,
        &*re_cache::JAVA_FUEL_HTTP,
        &*re_cache::DOTNET_URLDOWNLOADTOFILE,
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

/// PHP/COM MSXML ->Open + Java Desktop.browse + URLDownloadToCacheFile — budgeted #159.
pub(in super::super::super) fn peel_php_java_js_depth_159_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        (has_http
            && (low.contains("msxml") || low.contains("microsoft.xmlhttp"))
            && low.contains("->open"))
            || (has_http && low.contains("desktop") && low.contains("browse"))
            || (has_http && low.contains("urldownloadtocachefile"))
            || (has_http && (low.contains("sendbeacon") || low.contains("cache.add")))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_MSXML_OPEN,
        &*re_cache::JAVA_DESKTOP_BROWSE,
        &*re_cache::DOTNET_URLDOWNLOADTOCACHEFILE,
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
