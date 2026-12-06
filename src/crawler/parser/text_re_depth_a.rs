//! Multi-stack IR depth peel regex cache — modular segment (#2131).
//!
//! Split from monolithic `text_re_depth.rs` for file-size / maintainability.
//! Keyword-gated peels consume these `LazyLock`s. Defensive absolute-URL recovery only.
//! **No new patterns in this slice.**

use regex::Regex;
use std::sync::LazyLock;

/// PHP heredoc/nowdoc body absolute URL dump (malware/loader IR) — #102.
pub static PHP_HEREDOC_ABS: LazyLock<Regex> = LazyLock::new(|| {
    // <<<LABEL ... LABEL; or nowdoc <<<'LABEL'
    Regex::new(r#"(?is)<<<['"]?[A-Za-z_][A-Za-z0-9_]*['"]?\s*\r?\n([\s\S]{0,4000}?https?://[^\s"'<>]{8,300}[\s\S]{0,200}?)\r?\n[A-Za-z_][A-Za-z0-9_]*\s*;"#).unwrap()
});

/// .NET HttpClient BaseAddress = new Uri("https://...") — #102.
pub static DOTNET_BASE_ADDRESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.BaseAddress\s*=\s*(?:new\s+Uri\s*\(\s*)?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// .NET HttpClient PostAsync/PutAsync/SendAsync absolute URL — #102.
pub static DOTNET_HTTP_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:PostAsync|PutAsync|DeleteAsync|PatchAsync|SendAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP get_headers absolute URL (RFI / probe IR) — #103.
pub static PHP_GET_HEADERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bget_headers\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java URI.create absolute URL (standalone, not only Paths.get) — #103.
pub static JAVA_URI_CREATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bURI\.create\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// OkHttp Request.Builder().url("https://...") — #103.
pub static JAVA_OKHTTP_BUILDER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRequest\.Builder\s*\(\s*\)[\s\S]{0,120}?\.url\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP stream_context http wrapper absolute URL leftover — #103.
pub static PHP_STREAM_HTTP_HEADER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)["'](?:GET|POST|HEAD|PUT|DELETE)\s+(https?://[^\s"']{8,300})\s+HTTP/"#)
        .unwrap()
});

/// PHP Guzzle base_uri / Client construct absolute URL — #104.
pub static PHP_GUZZLE_BASE_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)['"]base_uri['"]\s*=>\s*['"](https?://[^'"]{8,300})['"]"#).unwrap()
});

/// PHP GuzzleHttp\Client("https://...") single-arg style — #104.
pub static PHP_GUZZLE_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:new\s+)?(?:\\?GuzzleHttp\\)?Client\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Java 11+ HttpClient.newHttpClient / send with URI string leftover — #104.
pub static JAVA_HTTPCLIENT_NEW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttpClient\.newHttpClient\s*\(\s*\)[\s\S]{0,200}?(?:URI\.create\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java HttpRequest.newBuilder().uri(URI.create|string) — #104 dedicated.
pub static JAVA_HTTP_REQUEST_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttpRequest\.newBuilder\s*\([^\)]{0,40}\)[\s\S]{0,120}?\.uri\s*\(\s*(?:URI\.create\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP simple_html_dom file_get_html remote — #105.
pub static PHP_FILE_GET_HTML: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bfile_get_html\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP Httpful Request::get/post absolute URL — #105.
pub static PHP_HTTPFUL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\\?Httpful\\Request::(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring WebClient.builder().baseUrl("https://...") — #105.
pub static JAVA_WEBCLIENT_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWebClient\.builder\s*\(\s*\)[\s\S]{0,120}?\.baseUrl\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// OpenFeign Feign.builder().target(..., "https://...") — #105.
pub static JAVA_FEIGN_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bFeign\.builder\s*\(\s*\)[\s\S]{0,200}?\.target\s*\([^,)]{0,80},\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Symfony HttpClient::create()->request absolute URL — #106.
pub static PHP_SYMFONY_HTTP_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttpClient::create\s*\(\s*\)[\s\S]{0,160}?->request\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP Unirest Request::get/post absolute URL — #106.
pub static PHP_UNIREST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\\?Unirest\\Request::(?:get|post|put|delete|patch|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Retrofit @GET/@POST("https://...") interface absolute path leftover — #106.
pub static JAVA_RETROFIT_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)@(?:GET|POST|PUT|DELETE|PATCH|HEAD)\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// OkHttpClient.Builder().url / .newCall absolute URL — #106.
pub static JAVA_OKHTTP_CLIENT_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bOkHttpClient\.Builder\s*\(\s*\)[\s\S]{0,200}?\.url\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP Buzz Browser get/post absolute URL — #107.
pub static PHP_BUZZ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?(?:\\?Buzz\\)?Browser\s*\(\s*\)[\s\S]{0,120}?->(?:get|post|put|delete|head|submit)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP stream_socket_client("ssl://host:443" | "tcp://..." | full https leftover) — #107.
pub static PHP_STREAM_SOCKET_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bstream_socket_client\s*\(\s*["'](?:ssl|tcp|tls)://([^"']{4,200})["']"#)
        .unwrap()
});

/// Java URL.openStream absolute — #107.
pub static JAVA_URL_OPEN_STREAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bnew\s+URL\s*\(\s*["'](https?://[^"']{8,300})["']\s*\)\s*\.openStream\s*\("#,
    )
    .unwrap()
});

/// Java CloseableHttpClient execute HttpGet absolute — #107.
pub static JAVA_CLOSEABLE_HTTP_GET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bCloseableHttpClient\b[\s\S]{0,160}?\.execute\s*\(\s*new\s+HttpGet\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP PSR-7 Request("GET", "https://...") / Guzzle Psr7 — #108.
pub static PHP_PSR7_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+(?:\\?GuzzleHttp\\Psr7\\)?Request\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP axios-style not applicable; WP options absolute URL dump — #108.
pub static PHP_UPDATE_OPTION_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bupdate_option\s*\(\s*["'][^"']{0,60}["']\s*,\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Java HttpClient send + BodyHandlers absolute URI leftover — #108.
pub static JAVA_HTTP_SEND_BODYHANDLERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.send\s*\(\s*HttpRequest\.newBuilder[\s\S]{0,160}?\.uri\s*\(\s*(?:URI\.create\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// JS axios.create({ baseURL: "https://..." }) — #108.
pub static JS_AXIOS_BASEURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\baxios\.create\s*\(\s*\{[\s\S]{0,160}?baseURL\s*:\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress WP_Http::request absolute URL — #109.
pub static PHP_WP_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bWP_Http::(?:request|get|post|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Symfony HttpFoundation Request::create absolute URL — #109.
pub static PHP_HTTPFOUNDATION_CREATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRequest::create\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java HttpURLConnection setRequestMethod + URL absolute leftover — #109.
pub static JAVA_HTTPURLCONNECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:HttpURLConnection|URLConnection)\b[\s\S]{0,160}?(?:new\s+URL\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Node got.extend({ prefixUrl }) / undici request absolute — #109.
pub static JS_GOT_PREFIX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bgot\.extend\s*\(\s*\{[\s\S]{0,160}?prefixUrl\s*:\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP PEAR HTTP_Request2 constructor / setURL absolute — #110.
pub static PHP_HTTP_REQUEST2: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?HTTP_Request2\s*(?:\(\s*["'](https?://[^"']{8,300})["']|->setURL\s*\(\s*["'](https?://[^"']{8,300})["'])"#).unwrap()
});

/// PHP-HTTP / Httplug createRequest absolute URL — #110.
pub static PHP_HTTPLUG_CREATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bcreateRequest\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring RestClient .uri absolute leftover — #110.
pub static JAVA_RESTCLIENT_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRestClient\b[\s\S]{0,200}?\.uri\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Apache HttpClient RequestBuilder.get/post absolute — #110.
pub static JAVA_REQUEST_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRequestBuilder\.(?:get|post|put|delete|patch|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP DOMDocument loadHTMLFile / load absolute URL — #111.
pub static PHP_DOM_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:->|::)?load(?:HTMLFile|HTML|XML)?\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// PHP copy()/readfile/fopen absolute remote — #111.
pub static PHP_COPY_READFILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:copy|readfile|fopen)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// JAX-RS client.target("https://...") absolute — #111.
pub static JAVA_WEB_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.target\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// AsyncHttpClient/Ning prepareGet absolute — #111.
pub static JAVA_ASYNC_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bprepare(?:Get|Post|Put|Delete|Head|Request)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP Amp\Http\Client\Request absolute URL — #112.
pub static PHP_AMP_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?(?:\\?Amp\\Http\\Client\\)?Request\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PECL HttpRequest absolute URL — #112.
pub static PHP_PECL_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?HttpRequest\s*(?:\(\s*["'](https?://[^"']{8,300})["']|::(?:get|post|put|delete|head)\s*\(\s*["'](https?://[^"']{8,300})["'])"#).unwrap()
});

/// Java URIBuilder absolute — #112.
pub static JAVA_URI_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?URIBuilder\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET WebRequest.Create / HttpWebRequest.CreateHttp absolute — #112.
pub static DOTNET_WEBREQUEST_CREATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:WebRequest|HttpWebRequest)\.Create(?:Http)?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP file() remote absolute stream — #113.
pub static PHP_FILE_REMOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\bfile\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap());

/// Apache HttpClient Fluent Request.Get/Post absolute — #113.
pub static JAVA_FLUENT_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Request\.(?:Get|Post|Put|Delete|Head)|Fluent\.(?:get|post|put|delete|head))\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET WebClient Download* absolute — #113.
pub static DOTNET_WEBCLIENT_DOWNLOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DownloadString|DownloadFile|DownloadData|DownloadStringAsync|DownloadFileAsync|DownloadDataAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Guzzle Pool yield new Request absolute — #113 (complements #108 PSR-7).
pub static PHP_GUZZLE_POOL_REQ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\byield\s+new\s+(?:\\?GuzzleHttp\\Psr7\\)?Request\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::async()->get/post absolute — #114.
pub static PHP_LARAVEL_HTTP_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::async\s*\(\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::pool $pool->get/post absolute — #114.
pub static PHP_LARAVEL_POOL_GET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\$pool\s*->\s*(?:get|post|put|delete|head|patch|as)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring WebClient.create absolute base — #114.
pub static JAVA_WEBCLIENT_CREATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWebClient\.create\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Apache classic new HttpGet/HttpPost absolute — #114.
pub static JAVA_HTTP_GET_CTOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+(?:HttpGet|HttpPost|HttpPut|HttpDelete|HttpHead|HttpPatch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withOptions base_uri absolute — #115.
pub static PHP_LARAVEL_WITH_OPTIONS_BASE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::withOptions\s*\(\s*\[[\s\S]{0,200}?['"]base_uri['"]\s*=>\s*['"](https?://[^'"]{8,300})['"]"#).unwrap()
});

/// Laravel Http::baseUrl absolute — #115.
pub static PHP_LARAVEL_BASEURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::baseUrl\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java HttpClients.custom / Pooling client execute HttpGet absolute — #115.
pub static JAVA_HTTPCLIENTS_CUSTOM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttpClients\.(?:custom|createDefault|createSystem)\b[\s\S]{0,220}?(?:new\s+HttpGet\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET HttpClient GetStringAsync/GetAsync absolute — #115.
pub static DOTNET_GETSTRING_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:GetStringAsync|GetByteArrayAsync|GetStreamAsync|GetAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress wp_remote_get/post with array context absolute — #116.
pub static PHP_WP_REMOTE_GET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bwp_remote_(?:get|post|head|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// PHP file_put_contents remote URL as data source (file_get_contents nested) — #116.
pub static PHP_FILE_PUT_REMOTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bfile_put_contents\s*\(\s*[^,)]{0,80},\s*(?:@?\s*)?(?:file_get_contents\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java new URI("https://...") absolute leftover — #116.
pub static JAVA_NEW_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+URI\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET DownloadStringTaskAsync absolute — #116.
pub static DOTNET_DOWNLOAD_TASK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bDownloadStringTaskAsync\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress wp_safe_remote_get/post absolute — #118.
pub static PHP_WP_SAFE_REMOTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bwp_safe_remote_(?:get|post|head|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// WordPress/Requests request_multiple absolute URL entries — #118.
pub static PHP_REQUESTS_MULTI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Requests::request_multiple|WpOrg\\Requests\\Requests::request_multiple)\s*\(\s*\[[\s\S]{0,400}?['"]url['"]\s*=>\s*['"](https?://[^'"]{8,300})['"]"#).unwrap()
});

/// Spring RestTemplate.exchange absolute — #118.
pub static JAVA_RESTTEMPLATE_EXCHANGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bRestTemplate\b[\s\S]{0,160}?\.exchange\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// .NET new HttpRequestMessage(HttpMethod.*, "https://...") — #118.
pub static DOTNET_HTTP_REQUEST_MESSAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+HttpRequestMessage\s*\(\s*HttpMethod\.[A-Za-z]+\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP curl_setopt CURLOPT_URL near curl_multi absolute — #119.
pub static PHP_CURL_MULTI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bcurl_setopt\s*\(\s*\$\w+\s*,\s*CURLOPT_URL\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// GuzzleHttp Pool::batch / new Pool absolute Request URL — #119.
pub static PHP_GUZZLE_POOL_BATCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:Pool::batch|new\s+Pool)\b[\s\S]{0,300}?["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Spring RequestEntity.get/post absolute URI — #119.
pub static JAVA_REQUEST_ENTITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRequestEntity\.(?:get|post|put|delete|head|patch)\s*\(\s*(?:URI\.create\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET IHttpClientFactory CreateClient().GetAsync absolute — #119.
pub static DOTNET_CREATE_CLIENT_GET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.CreateClient\s*\(\s*[^)]{0,40}\)\s*\.\s*(?:GetAsync|GetStringAsync|GetByteArrayAsync|PostAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withHeaders(...)->get/post absolute — #120.
pub static PHP_HTTP_WITH_HEADERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::withHeaders\s*\(\s*\[[\s\S]{0,200}?\]\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress add_query_arg absolute URL dump — #120.
pub static PHP_ADD_QUERY_ARG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\badd_query_arg\s*\(\s*(?:[^,]{0,120},){1,3}\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Spring WebClient.mutate().baseUrl absolute — #120.
pub static JAVA_WEBCLIENT_MUTATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWebClient\b[\s\S]{0,80}?\.mutate\s*\(\s*\)[\s\S]{0,120}?\.baseUrl\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET new Uri("https://...") absolute leftover — #120.
pub static DOTNET_NEW_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+Uri\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::attach(...)->post absolute — #121.
pub static PHP_HTTP_ATTACH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::attach\s*\([\s\S]{0,200}?\)\s*->\s*(?:post|put|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::sequence fake absolute URL dump — #121.
pub static PHP_HTTP_SEQUENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:fake|sequence|preventStrayRequests)\b[\s\S]{0,300}?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// OkHttp newCall(Request.Builder().url(...)) absolute — #121.
pub static JAVA_OKHTTP_NEWCALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\.newCall\s*\(\s*[\s\S]{0,160}?\.url\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// .NET StringContent / FormUrlEncodedContent near absolute URL leftover — #121.
pub static DOTNET_STRING_CONTENT_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?(?:StringContent|FormUrlEncodedContent|MultipartFormDataContent)\b[\s\S]{0,200}?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withToken/withBasicAuth -> get/post absolute — #122.
pub static PHP_HTTP_WITH_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:withToken|withBasicAuth)\s*\([^)]{0,120}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::asForm/asJson -> post absolute — #122.
pub static PHP_HTTP_AS_FORM_JSON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:asForm|asJson|acceptJson|contentType)\s*\([^)]{0,80}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Retrofit.Builder().baseUrl absolute — #122.
pub static JAVA_RETROFIT_BASEURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?Retrofit\.Builder\s*\(\s*\)[\s\S]{0,120}?\.baseUrl\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET HttpClient.SendAsync absolute URL leftover — #122.
pub static DOTNET_SEND_ASYNC_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.SendAsync\s*\(\s*(?:new\s+HttpRequestMessage\s*\([^,)]{0,60},\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::retry/timeout/withBody/withCookies/withQueryParameters -> get/post absolute — #123.
pub static PHP_HTTP_RETRY_TIMEOUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:retry|timeout|connectTimeout|withBody|withCookies|withQueryParameters|throw|baseUrl)\s*\([^)]{0,160}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// RestAssured fluent given().when().get/post absolute — #123.
pub static JAVA_RESTASSURED_GIVEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RestAssured\.)?given\s*\(\s*\)[\s\S]{0,200}?\.when\s*\(\s*\)\s*\.\s*(?:get|post|put|delete|patch|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET GetFromJsonAsync / PostAsJsonAsync absolute leftovers — #123.
pub static DOTNET_JSON_EXT_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:GetFromJsonAsync(?:\s*<[^>]{0,80}>)?|PostAsJsonAsync|PutAsJsonAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withUserAgent/withMiddleware/withDigestAuth -> get/post absolute — #124.
pub static PHP_HTTP_USERAGENT_MW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:withUserAgent|withMiddleware|withDigestAuth|withRequestMiddleware|withResponseMiddleware)\s*\([^)]{0,160}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java HttpClient.Builder / newBuilder().baseUri absolute — #124.
pub static JAVA_HTTPCLIENT_BASEURI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:HttpClient\.)?newBuilder\s*\(\s*\)[\s\S]{0,160}?\.baseUri\s*\(\s*(?:URI\.create\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET ReadFromJsonAsync absolute leftovers near request URI — #124.
pub static DOTNET_READ_FROM_JSON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:ReadFromJsonAsync(?:\s*<[^>]{0,80}>)?)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::beforeSending/withUrlParameters/replaceHeaders -> get/post absolute — #125.
pub static PHP_HTTP_BEFORE_SENDING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:beforeSending|withUrlParameters|replaceHeaders|withUrlParameter|globalRequestMiddleware|globalResponseMiddleware)\s*\([\s\S]{0,220}?\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring RestClient.create / RestClient.builder().baseUrl absolute — #125.
pub static JAVA_RESTCLIENT_CREATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRestClient\.(?:create\s*\(\s*["'](https?://[^"']{8,300})["']|builder\s*\(\s*\)[\s\S]{0,120}?\.baseUrl\s*\(\s*["'](https?://[^"']{8,300})["'])"#).unwrap()
});

/// .NET HttpRequestMessage.RequestUri / RequestUri = new Uri absolute — #125.
pub static DOTNET_REQUEST_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.RequestUri\s*=\s*(?:new\s+Uri\s*\(\s*)?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Laravel Http::when/unless conditional chain -> get/post absolute — #126.
pub static PHP_HTTP_WHEN_UNLESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:when|unless)\s*\([\s\S]{0,220}?\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring UriComponentsBuilder.fromHttpUrl / fromUriString absolute — #126.
pub static JAVA_URI_COMPONENTS_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUriComponentsBuilder\.(?:fromHttpUrl|fromUriString|fromUri)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET new UriBuilder absolute — #126.
pub static DOTNET_URI_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+UriBuilder\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withHeader singular -> get/post absolute — #127.
pub static PHP_HTTP_WITH_HEADER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::withHeader\s*\([^)]{0,160}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring WebTestClient.bindToServer().baseUrl absolute — #127.
pub static JAVA_WEBTESTCLIENT_BASEURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWebTestClient\.(?:bindToServer\s*\(\s*\)[\s\S]{0,160}?\.baseUrl|create)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET new Uri(..., UriKind.Absolute) absolute leftover — #127.
pub static DOTNET_URI_KIND_ABSOLUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+Uri\s*\(\s*["'](https?://[^"']{8,300})["']\s*,\s*UriKind\.(?:Absolute|RelativeOrAbsolute)\s*\)"#).unwrap()
});

/// Laravel Http::maxRedirects/retryUntil -> get/post absolute — #128.
pub static PHP_HTTP_MAX_REDIRECTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:maxRedirects|retryUntil)\s*\([\s\S]{0,220}?\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring RestTemplateBuilder.rootUri absolute — #128.
pub static JAVA_RESTTEMPLATE_ROOT_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?RestTemplateBuilder\s*\(\s*\)[\s\S]{0,160}?\.rootUri\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET Uri.TryCreate absolute leftover — #128.
pub static DOTNET_URI_TRY_CREATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUri\.TryCreate\s*\(\s*["'](https?://[^"']{8,300})["']\s*,\s*UriKind\.(?:Absolute|RelativeOrAbsolute)"#).unwrap()
});

/// Laravel Http::withoutVerifying/asMultipart -> get/post absolute — #129.
pub static PHP_HTTP_WITHOUT_VERIFYING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:withoutVerifying|asMultipart)\s*\(\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// RestAssured.baseURI / given().baseUri absolute — #129.
pub static JAVA_RESTASSURED_BASE_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bRestAssured\.baseURI\s*=\s*["'](https?://[^"']{8,300})["']|\.baseUri\s*\(\s*["'](https?://[^"']{8,300})["'])"#).unwrap()
});

/// .NET new WebProxy absolute — #129.
pub static DOTNET_WEB_PROXY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+WebProxy\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withoutRedirecting -> get/post absolute — #130.
pub static PHP_HTTP_WITHOUT_REDIRECTING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::withoutRedirecting\s*\(\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Apache HttpClient 5 ClassicRequestBuilder.get/post absolute — #130.
pub static JAVA_CLASSIC_REQUEST_BUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bClassicRequestBuilder\.(?:get|post|put|delete|patch|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring DefaultUriBuilderFactory absolute base — #130.
pub static JAVA_DEFAULT_URI_BUILDER_FACTORY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:new\s+)?DefaultUriBuilderFactory\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// .NET WebClient UploadData/UploadValues absolute — #130.
pub static DOTNET_UPLOAD_DATA_VALUES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:UploadData|UploadValues)(?:Async|TaskAsync)?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withResponseHandler/bodyFormat/asString -> get/post absolute — #131.
pub static PHP_HTTP_RESPONSE_HANDLER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:withResponseHandler|bodyFormat|asString)\s*\([\s\S]{0,220}?\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Spring/Java new UriTemplate absolute — #131.
pub static JAVA_URI_TEMPLATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+UriTemplate\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ServletUriComponentsBuilder.fromHttpUrl/fromUriString absolute — #131.
pub static JAVA_SERVLET_URI_COMPONENTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bServletUriComponentsBuilder\.(?:fromHttpUrl|fromUriString|fromCurrentContextPath)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET WebClient UploadFile / OpenWrite absolute — #131.
pub static DOTNET_UPLOAD_FILE_OPENWRITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:UploadFile|OpenWrite)(?:Async|TaskAsync)?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::globalOptions base_uri absolute — #132.
pub static PHP_HTTP_GLOBAL_OPTIONS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::globalOptions\s*\(\s*\[[\s\S]{0,240}?['"]base_uri['"]\s*=>\s*['"](https?://[^'"]{8,300})['"]"#).unwrap()
});

/// OkHttp HttpUrl.parse/get absolute — #132.
pub static JAVA_HTTPURL_PARSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttpUrl\.(?:parse|get)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// RestAssured.basePath absolute leftover — #132.
pub static JAVA_RESTASSURED_BASE_PATH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRestAssured\.basePath\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET WebClient OpenRead/OpenReadAsync absolute — #132.
pub static DOTNET_OPENREAD_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bOpenRead(?:Async|TaskAsync)?\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Laravel Http::replaceOptions base_uri absolute — #133.
pub static PHP_HTTP_REPLACE_OPTIONS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::replaceOptions\s*\(\s*\[[\s\S]{0,240}?['"]base_uri['"]\s*=>\s*['"](https?://[^'"]{8,300})['"]"#).unwrap()
});

/// Jsoup.connect absolute URL — #133.
pub static JAVA_JSOUP_CONNECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bJsoup\.connect\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// RestAssured given().basePath absolute leftover — #133.
pub static JAVA_RESTASSURED_BASE_PATH_FN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.basePath\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// RestSharp RestClient.Execute/ExecuteAsync absolute RestRequest leftover — #133.
pub static DOTNET_RESTCLIENT_EXECUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Execute(?:Async|GetAsync|PostAsync)?|ExecuteGet|ExecutePost)\s*\(\s*(?:new\s+)?RestRequest\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::stubUrl absolute — #134.
pub static PHP_HTTP_STUB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::stubUrl\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java kong.unirest Unirest.get/post absolute (not PHP Unirest\Request) — #134.
pub static JAVA_KONG_UNIREST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.(?:get|post|put|delete|patch|head)\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// .NET GetJsonAsync/PostJsonAsync absolute leftovers — #134.
pub static DOTNET_GETJSON_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:GetJsonAsync|PostJsonAsync|PutJsonAsync|PatchJsonAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::assertSent/assertNotSent absolute URL leftover — #135.
pub static PHP_HTTP_ASSERT_SENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:assertSent|assertNotSent|assertSentInOrder)\s*\([\s\S]{0,260}?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// kong.unirest Unirest.config().defaultBaseUrl absolute — #135.
pub static JAVA_UNIREST_DEFAULT_BASE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.config\s*\(\s*\)[\s\S]{0,120}?\.defaultBaseUrl\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET PatchAsJsonAsync absolute leftover — #135.
pub static DOTNET_PATCH_AS_JSON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.PatchAsJsonAsync\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withOptions proxy absolute — #136.
pub static PHP_HTTP_WITH_OPTIONS_PROXY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::withOptions\s*\(\s*\[[\s\S]{0,240}?['"]proxy['"]\s*=>\s*['"](https?://[^'"]{8,300})['"]"#).unwrap()
});

/// kong.unirest Unirest.spawnInstance().get/post absolute — #136.
pub static JAVA_UNIREST_SPAWN_INSTANCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.spawnInstance\s*\(\s*\)\s*\.(?:get|post|put|delete|patch|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Flurl absolute URL.AllowAnyHttpStatus/WithTimeout chain — #136.
pub static DOTNET_FLURL_ALLOW_ANY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)["'](https?://[^"']{8,300})["']\s*\.\s*(?:AllowAnyHttpStatus|WithTimeout)\s*\("#,
    )
    .unwrap()
});

/// Laravel Http::dd()/dump() chain -> get/post absolute — #137.
pub static PHP_HTTP_DD_DUMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:dd|dump)\s*\(\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// kong.unirest Unirest.primaryInstance().get/post absolute — #137.
pub static JAVA_UNIREST_PRIMARY_INSTANCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.primaryInstance\s*\(\s*\)\s*\.(?:get|post|put|delete|patch|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET DeleteAsJsonAsync / DownloadFileTaskAsync / UploadStringTaskAsync absolute — #137.
pub static DOTNET_DELETE_DOWNLOAD_UPLOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:DeleteAsJsonAsync(?:\s*<[^>]{0,80}>)?|DownloadFileTaskAsync|UploadStringTaskAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::withOptions([...])->get/post absolute — #138.
pub static PHP_HTTP_WITH_OPTIONS_CHAIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::withOptions\s*\(\s*\[[\s\S]{0,240}?\]\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// kong.unirest Unirest.request method + absolute URL — #138.
pub static JAVA_UNIREST_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.request\s*\(\s*(?:["'](?:GET|POST|PUT|DELETE|PATCH|HEAD|OPTIONS)["']|HttpMethod\.[A-Z]+)\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// FlurlHttp.ConfigureClient absolute + WithOAuthBearerToken chain — #138.
pub static DOTNET_FLURL_CFG_OAUTH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bFlurlHttp\.ConfigureClient\s*\(\s*["'](https?://[^"']{8,300})["']|["'](https?://[^"']{8,300})["']\s*\.\s*WithOAuthBearerToken\s*\()"#).unwrap()
});

/// Laravel Http::sink(...)->get/post absolute — #139.
pub static PHP_HTTP_SINK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::sink\s*\([^)]{0,120}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// kong.unirest Unirest.options absolute — #139.
pub static JAVA_UNIREST_OPTIONS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.options\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET DownloadDataTaskAsync / OpenWriteTaskAsync / OpenReadTaskAsync / UploadDataTaskAsync absolute — #139.
pub static DOTNET_TASK_IO_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:DownloadDataTaskAsync|OpenWriteTaskAsync|OpenReadTaskAsync|UploadDataTaskAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::accept(...)->get/post absolute — #140.
pub static PHP_HTTP_ACCEPT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::accept\s*\([^)]{0,80}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// JAX-RS ClientBuilder.newClient().target absolute — #140.
pub static JAVA_CLIENTBUILDER_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bClientBuilder\.newClient\s*\(\s*\)\s*\.\s*target\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET UploadValuesTaskAsync / OpenWriteAsync absolute — #140.
pub static DOTNET_UPLOADVALUES_OPENWRITE_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\.(?:UploadValuesTaskAsync|OpenWriteAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Laravel Http::throwUnlessStatus/throwIfStatus chain -> get/post absolute — #141.
pub static PHP_HTTP_THROW_STATUS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::(?:throwUnlessStatus|throwIfStatus)\s*\([^)]{0,80}\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// JAX-RS ClientBuilder.newBuilder().build().target absolute — #141.
pub static JAVA_CLIENTBUILDER_NEWBUILDER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bClientBuilder\.newBuilder\s*\(\s*\)[\s\S]{0,120}?\.build\s*\(\s*\)\s*\.\s*target\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET WebRequest.CreateHttp absolute — #141.
pub static DOTNET_WEBREQUEST_CREATEHTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWebRequest\.CreateHttp\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::createPendingRequest()->get/post absolute — #142.
pub static PHP_HTTP_CREATE_PENDING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::createPendingRequest\s*\(\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// kong.unirest Unirest.head/delete absolute — #142.
pub static JAVA_UNIREST_HEAD_DELETE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.(?:head|delete)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET UploadFileTaskAsync absolute — #142.
pub static DOTNET_UPLOADFILE_TASK_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.UploadFileTaskAsync\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::fakeSequence absolute URL — #143.
pub static PHP_HTTP_FAKE_SEQUENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::fakeSequence\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// kong.unirest Unirest.patch absolute — #143.
pub static JAVA_UNIREST_PATCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUnirest\.patch\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Flurl absolute URL.WithClient chain — #143.
pub static DOTNET_FLURL_WITH_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)["'](https?://[^"']{8,300})["']\s*\.\s*WithClient\s*\("#).unwrap()
});

/// Laravel Http::withDefaultHeaders([...])->get/post absolute — #144.
pub static PHP_HTTP_WITH_DEFAULT_HEADERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::withDefaultHeaders\s*\(\s*\[[\s\S]{0,240}?\]\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ResteasyClientBuilder...target absolute — #144.
pub static JAVA_RESTEASY_TARGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bResteasyClientBuilder\b[\s\S]{0,160}?\.target\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET DeleteFromJsonAsync absolute — #144.
pub static DOTNET_DELETE_FROM_JSON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\.DeleteFromJsonAsync(?:\s*<[^>]{0,80}>)?\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Laravel Http::send method + absolute URL — #145.
pub static PHP_HTTP_SEND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::send\s*\(\s*["'](?:GET|POST|PUT|DELETE|PATCH|HEAD|OPTIONS)["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});
// Java new URI absolute leftover reuses JAVA_NEW_URI from #116 (do not redefine).

/// .NET UploadStringAsync absolute — #145.
pub static DOTNET_UPLOAD_STRING_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.UploadStringAsync\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Laravel Http::acceptJson()->get/post absolute — #146.
pub static PHP_HTTP_ACCEPT_JSON: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::acceptJson\s*\(\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java new URL absolute leftover — #146.
pub static JAVA_NEW_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+URL\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET PostAsXmlAsync absolute — #146.
pub static DOTNET_POST_AS_XML_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\.PostAsXmlAsync(?:\s*<[^>]{0,80}>)?\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Laravel Http::asMultipart()->get/post absolute — #147.
pub static PHP_HTTP_AS_MULTIPART: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttp::asMultipart\s*\(\s*\)\s*->\s*(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Apache BasicHttpRequest method + absolute URI — #147.
pub static JAVA_BASIC_HTTP_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?BasicHttpRequest\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET PutAsXmlAsync absolute — #147.
pub static DOTNET_PUT_AS_XML_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.PutAsXmlAsync(?:\s*<[^>]{0,80}>)?\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Guzzle/PSR ->requestAsync("GET", "https://...") — #148.
pub static PHP_GUZZLE_REQUEST_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)->requestAsync\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Guzzle getAsync/postAsync/putAsync/deleteAsync/patchAsync/headAsync absolute — #148.
pub static PHP_GUZZLE_VERB_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)->(?:get|post|put|delete|patch|head)Async\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// OpenFeign @RequestLine("GET https://...") absolute — #148.
pub static JAVA_FEIGN_REQUEST_LINE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)@RequestLine\s*\(\s*["'][A-Za-z]{3,8}\s+(https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// .NET PostAsFormAsync / PutAsFormAsync absolute — #148.
pub static DOTNET_POST_AS_FORM_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:PostAsFormAsync|PutAsFormAsync)(?:\s*<[^>]{0,80}>)?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress download_url("https://...") malware/dropper leftover — #149.
pub static PHP_DOWNLOAD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bdownload_url\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress media_sideload_image("https://...") remote inject — #149.
pub static PHP_MEDIA_SIDELOAD_IMAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bmedia_sideload_image\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Vert.x WebClient getAbs/postAbs absolute — #149.
pub static JAVA_VERTX_ABS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:getAbs|postAbs|putAbs|deleteAbs|patchAbs|headAbs)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Refit RestService.For<T>("https://...") base address — #149.
pub static DOTNET_REFIT_REST_SERVICE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bRestService\.For(?:\s*<[^>]{0,80}>)?\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// PHP copy("https://...", $dest) remote dropper leftover — #150.
pub static PHP_COPY_REMOTE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\bcopy\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap());

/// WordPress WP_Http::request("https://...") absolute — #150.
pub static PHP_WP_HTTP_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWP_Http::request\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// (Java URI.create already covered by JAVA_URI_CREATE @ #103; reused by peel_150.)
/// .NET HttpClient GetByteArrayAsync / GetStreamAsync / GetStringAsync absolute — #150.
pub static DOTNET_GET_BYTE_STREAM_ASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:GetByteArrayAsync|GetStreamAsync|GetStringAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress wp_remote_request("https://...") absolute — #151.
pub static PHP_WP_REMOTE_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bwp_remote_request\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java URLConnection setRequestProperty Referer/Location/Origin absolute — #151.
pub static JAVA_SET_REQUEST_PROPERTY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.setRequestProperty\s*\(\s*["'](?:Referer|Location|Origin)["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET WebClient Headers Referer/Location absolute — #151.
pub static DOTNET_WEBCLIENT_HEADERS_REFERER: LazyLock<Regex> = LazyLock::new(|| {
    // Headers.Add("Referer","https://...") OR Headers["Referer"]="https://..."
    Regex::new(r#"(?is)\.Headers(?:\.Add\s*\(\s*["'](?:Referer|Location|Origin)["']\s*,\s*|\s*\[\s*["'](?:Referer|Location|Origin)["']\s*\]\s*=\s*)["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP curl_setopt CURLOPT_REFERER absolute — #152 (SEO cloaking leftover).
pub static PHP_CURL_REFERER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bcurl_setopt\s*\(\s*\$\w+\s*,\s*CURLOPT_REFERER\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java/Spring builder .header/.set("Referer|Origin|Location", "https://...") — #152.
pub static JAVA_HEADER_REFERER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:header|set)\s*\(\s*["'](?:Referer|Origin|Location)["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET HttpHeaders TryAddWithoutValidation Referer/Origin/Location absolute — #152.
pub static DOTNET_TRY_ADD_WITHOUT_VALIDATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.TryAddWithoutValidation\s*\(\s*["'](?:Referer|Origin|Location)["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP curl_setopt CURLOPT_HTTPHEADER Referer/Location/Origin absolute — #153 (SEO cloaking leftover).
pub static PHP_CURL_HTTPHEADER_REF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bCURLOPT_HTTPHEADER[\s\S]{0,320}?["'](?:Referer|Location|Origin)\s*:\s*(https?://[^"'\s]{8,300})["']"#).unwrap()
});

/// Java HttpMessage setHeader/addHeader Referer/Origin/Location absolute — #153.
pub static JAVA_SET_ADD_HEADER_REF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:setHeader|addHeader)\s*\(\s*["'](?:Referer|Origin|Location)["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET HttpClient DefaultRequestHeaders.Referrer / .Add Referer|Origin|Location absolute — #153.
pub static DOTNET_DEFAULT_REQUEST_HEADERS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.DefaultRequestHeaders(?:\.Referrer\s*=\s*(?:new\s+Uri\s*\(\s*)?|\.Add\s*\(\s*["'](?:Referer|Origin|Location)["']\s*,\s*)["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP imagecreatefrom* remote URL (SEO pixel / cloaking leftover) — #154.
pub static PHP_IMAGECREATEFROM_REMOTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bimagecreatefrom(?:jpeg|jpg|png|gif|webp|bmp|xbm|wbmp|avif|string)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP getimagesize remote URL probe leftover — #154.
pub static PHP_GETIMAGESIZE_REMOTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bgetimagesize\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java ImageIO.read(new URL("https://...")) absolute — #154.
pub static JAVA_IMAGEIO_READ_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bImageIO\.read\s*\(\s*(?:new\s+URL\s*\(\s*)?["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// .NET WPF BitmapImage.UriSource = new Uri("https://...") absolute — #154.
pub static DOTNET_BITMAPIMAGE_URISOURCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.UriSource\s*=\s*(?:new\s+Uri\s*\(\s*)?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// PHP Imagick construct / readImage remote absolute — #155 (SEO pixel / dropper leftover).
pub static PHP_IMAGICK_REMOTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)(?:new\s+Imagick\s*\(\s*|->\s*readImage\s*\(\s*)["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// PHP exif_read_data remote absolute probe leftover — #155.
pub static PHP_EXIF_READ_DATA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bexif_read_data\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java Apache Commons FileUtils.copyURLToFile / IOUtils.toByteArray remote — #155.
pub static JAVA_COMMONS_URL_FETCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FileUtils\.copyURLToFile|IOUtils\.toByteArray)\s*\(\s*(?:new\s+URL\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET Magick.NET MagickImage("https://...") absolute — #155.
pub static DOTNET_MAGICKIMAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+MagickImage\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PHP simple_html_dom str_get_html remote absolute — #156.
pub static PHP_STR_GET_HTML: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bstr_get_html\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java AWT Toolkit.createImage remote absolute — #156.
pub static JAVA_TOOLKIT_CREATEIMAGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.createImage\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET Process.Start absolute URL (browser open leftover) — #156.
pub static DOTNET_PROCESS_START_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bProcess\.Start\s*\(\s*(?:new\s+ProcessStartInfo\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WordPress legacy wp_remote_fopen("https://...") absolute — #157.
pub static PHP_WP_REMOTE_FOPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bwp_remote_fopen\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java Jsoup.parse(new URL("https://..."), timeout) absolute — #157.
pub static JAVA_JSOUP_PARSE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bJsoup\.parse\s*\(\s*(?:new\s+URL\s*\(\s*)?["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// .NET LaunchUriAsync / CoreWebView2.Navigate absolute — #157.
pub static DOTNET_LAUNCH_NAVIGATE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bLaunchUriAsync\s*\(\s*(?:new\s+Uri\s*\(\s*)?|\bCoreWebView2\.Navigate\s*\(\s*)["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Windows COM WinHttp.WinHttpRequest Open absolute (PHP/ASP IR leftover) — #158.
pub static PHP_WINHTTP_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:WinHttp\.WinHttpRequest|WinHttpRequest)[\s\S]{0,220}?->Open\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java Fuel.get/post/... absolute — #158.
pub static JAVA_FUEL_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bFuel\.(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Native/URLMON URLDownloadToFile absolute (dropper leftover in IR dumps) — #158.
pub static DOTNET_URLDOWNLOADTOFILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bURLDownloadToFile[AW]?\s*\([^;]{0,120}?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// PHP/ASP COM MSXML/Microsoft.XMLHTTP ->Open absolute — #159 (complements WinHttp #158 / SERVER_INJECT .open).
pub static PHP_MSXML_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:Msxml2\.(?:Server)?XMLHTTP|MSXML2\.(?:Server)?XMLHTTP|Microsoft\.XMLHTTP)[\s\S]{0,220}?->Open\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java Desktop.browse(new URI("https://...")) absolute — #159.
pub static JAVA_DESKTOP_BROWSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bDesktop\.(?:getDesktop\s*\(\s*\)\s*\.)?browse\s*\(\s*(?:new\s+URI\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native URLMON URLDownloadToCacheFile absolute — #159.
pub static DOTNET_URLDOWNLOADTOCACHEFILE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bURLDownloadToCacheFile[AW]?\s*\([^;]{0,120}?["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});
