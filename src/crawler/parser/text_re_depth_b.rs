//! Multi-stack IR depth peel regex cache — modular segment (#2131).
//!
//! Split from monolithic `text_re_depth.rs` for file-size / maintainability.
//! Keyword-gated peels consume these `LazyLock`s. Defensive absolute-URL recovery only.
//! **No new patterns in this slice.**

use regex::Regex;
use std::sync::LazyLock;

/// ASP/VBS CreateObject/Server.CreateObject WinHttp|MSXML .Open absolute — #160.
pub static ASP_CREATEOBJECT_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:CreateObject|Server\.CreateObject)\s*\(\s*["'](?:WinHttp\.WinHttpRequest[^"']{0,24}|Msxml2\.[^"']{0,48}|MSXML2\.[^"']{0,48}|Microsoft\.XMLHTTP)["'][\s\S]{0,280}?\.(?:Open|open)\s*\(?\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java/Android Intent.ACTION_VIEW + Uri.parse absolute — #160.
pub static JAVA_INTENT_VIEW_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bIntent\.ACTION_VIEW[\s\S]{0,160}?Uri\.parse\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// WinINet InternetOpenUrl absolute (native IR leftover) — #160.
pub static DOTNET_INTERNETOPENURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bInternetOpenUrl[AW]?\s*\([^;]{0,100}?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// ASP/VBS InternetExplorer.Application Navigate/Navigate2 absolute — #161.
pub static ASP_IE_NAVIGATE: LazyLock<Regex> = LazyLock::new(|| {
    // Keyword-gated peel supplies IE context; match each Navigate/Navigate2 absolute independently.
    Regex::new(r#"(?is)\.(?:Navigate|Navigate2)\s*(?:\(?\s*|\s+)["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Java/Android CustomTabsIntent + Uri.parse absolute — #161.
pub static JAVA_CUSTOM_TABS_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bCustomTabsIntent[\s\S]{0,200}?Uri\.parse\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// URLMON URLOpenStream / URLOpenBlockingStream absolute — #161.
pub static DOTNET_URLOPENSTREAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bURLOpen(?:Stream|BlockingStream)[AW]?\s*\([^;]{0,120}?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ASP/VBS WScript.Shell / WshShell .Run absolute URL — #162.
pub static ASP_WSCRIPT_SHELL_RUN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:WScript\.Shell|WshShell)[\s\S]{0,160}?\.Run\s*(?:\(?\s*|\s+)["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java/Groovy new URL("https://...").text / getText / getContent — #162.
pub static JAVA_URL_GETTEXT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+URL\s*\(\s*["'](https?://[^"']{8,300})["']\s*\)\s*\.(?:text|getText|getContent)\b"#).unwrap()
});

/// Native ShellExecute / ShellExecuteEx absolute URL open — #162.
pub static DOTNET_SHELLEXECUTE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bShellExecute(?:Ex)?[AW]?\s*\([^;]{0,160}?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Python webbrowser.open / open_new / open_new_tab absolute — #163 (IR script leftover).
pub static PY_WEBBROWSER_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bwebbrowser\.open(?:_new(?:_tab)?)?\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Python requests.get/post/... absolute — #163 (IR script leftover).
pub static PY_REQUESTS_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\brequests\.(?:get|post|put|delete|head|patch|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// JavaFX WebEngine.load absolute — #163.
pub static JAVA_WEBENGINE_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWebEngine\b[\s\S]{0,120}?\.load\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// PowerShell Start-Process absolute URL — #163.
pub static DOTNET_START_PROCESS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bStart-Process\b\s+(?:-FilePath\s+|-Uri\s+)?["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Native LOLBAS certutil / mshta absolute URL download/open — #164 (IR dropper leftover).
pub static NATIVE_LOLBAS_CERT_MSHTA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bcertutil(?:\.exe)?\b[\s\S]{0,160}?(?:-urlcache|-split|-f)\b[\s\S]{0,100}?|\bmshta(?:\.exe)?\s+)["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// Native bitsadmin /transfer absolute URL — #164.
pub static NATIVE_BITSADMIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bbitsadmin(?:\.exe)?\b[\s\S]{0,200}?/transfer\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Android/Java WebView.loadUrl absolute — #164.
pub static JAVA_WEBVIEW_LOADURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.loadUrl\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PowerShell Invoke-WebRequest / Invoke-RestMethod -Uri absolute — #164.
pub static DOTNET_PS_INVOKE_WEB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Invoke-WebRequest|Invoke-RestMethod|IWR|IRM)\b[^;\n]{0,200}?(?:-Uri|-URI)\s+["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native curl/wget CLI absolute URL download — #165 (IR shell leftover).
pub static NATIVE_CURL_WGET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:curl|wget)(?:\.exe)?\b[\s\S]{0,200}?["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Swift Alamofire.request/download/upload absolute — #165.
pub static SWIFT_ALAMOFIRE_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bAlamofire\.(?:request|download|upload)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Swift URL(string:) absolute — #165 (URLSession / openURL carrier).
pub static SWIFT_URL_STRING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bURL\s*\(\s*string\s*:\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Swift URLSession dataTask/downloadTask/uploadTask absolute URL arg — #165.
pub static SWIFT_URLSESSION_TASK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bURLSession(?:\.shared)?[\s\S]{0,120}?\.(?:dataTask|downloadTask|uploadTask)\s*\(\s*(?:with\s*:\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Browser-extension chrome/browser.tabs create/update url absolute — #165.
pub static JS_TABS_CREATE_UPDATE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:chrome|browser)\.tabs\.(?:create|update)\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native rundll32 FileProtocolHandler / regsvr32 /i: absolute URL — #166 (LOLBAS IR leftover).
pub static NATIVE_RUNDLL32_REGSVR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\brundll32(?:\.exe)?\b[\s\S]{0,200}?FileProtocolHandler\s+["']?(https?://[^\s"'<>]{8,300})|\bregsvr32(?:\.exe)?\b[\s\S]{0,160}?/i\s*:\s*["']?(https?://[^\s"'<>]{8,300}))"#).unwrap()
});

/// Swift UIApplication.open / openURL absolute — #166.
pub static SWIFT_UIAPPLICATION_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUIApplication(?:\.shared)?\.(?:open|openURL)\s*\(\s*(?:URL\s*\(\s*string\s*:\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Swift WKWebView load(URLRequest) / loadRequest absolute — #166.
pub static SWIFT_WKWEBVIEW_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.load(?:Request)?\s*\(\s*URLRequest\s*\(\s*url\s*:\s*(?:URL\s*\(\s*string\s*:\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Swift SFSafariViewController(url:) absolute — #166.
pub static SWIFT_SFSAFARI_VC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bSFSafariViewController\s*\(\s*url\s*:\s*(?:URL\s*\(\s*string\s*:\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Kotlin Ktor client get/post absolute — #166.
pub static KOTLIN_KTOR_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:client|httpClient|ktorClient)\.(?:get|post|put|delete|patch|head)\s*(?:<[^>]{0,60}>)?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native msiexec / hh.exe absolute URL open/install — #167 (LOLBAS IR leftover).
pub static NATIVE_MSIEXEC_HH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bmsiexec(?:\.exe)?\b[\s\S]{0,120}?(?:/i|/package)\s+["']?(https?://[^\s"'<>]{8,300})|\bhh(?:\.exe)?\s+["']?(https?://[^\s"'<>]{8,300}))"#).unwrap()
});

/// Swift ASWebAuthenticationSession(url:) absolute — #167.
pub static SWIFT_ASWEB_AUTH_SESSION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bASWebAuthenticationSession\s*\(\s*url\s*:\s*(?:URL\s*\(\s*string\s*:\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// macOS NSWorkspace.shared.open absolute — #167.
pub static MACOS_NSWORKSPACE_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bNSWorkspace(?:\.shared)?\.open\s*\(\s*(?:URL\s*\(\s*string\s*:\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// .NET HttpClient.GetAsync/PostAsync absolute — #167.
pub static DOTNET_HTTPCLIENT_GETASYNC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:GetAsync|PostAsync|PutAsync|DeleteAsync|PatchAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Android Picasso/Glide/Volley absolute image/HTTP load — #167.
pub static ANDROID_IMAGE_HTTP_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bPicasso\b[\s\S]{0,80}?\.load\s*\(|\bGlide\b[\s\S]{0,100}?\.load\s*\(|\bStringRequest\s*\(\s*[^,]{0,80},\s*)["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native cmstp / odbcconf absolute URL — #168 (LOLBAS IR leftover).
pub static NATIVE_CMSTP_ODBCCONF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bcmstp(?:\.exe)?\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|\bodbcconf(?:\.exe)?\b[\s\S]{0,160}?(?:/a\s+\{|REGSVR\s+)[\s\S]{0,80}?["'](https?://[^"']{8,300})["'])"#).unwrap()
});

/// .NET WebView2/WebBrowser NavigateToString absolute URL inside HTML payload — #168.
pub static DOTNET_NAVIGATE_TO_STRING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.NavigateToString\s*\(\s*["']([^"']{0,400}https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// .NET CefSharp Load / LoadUrl absolute — #168.
pub static DOTNET_CEFSHARP_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ChromiumWebBrowser|IWebBrowser)\b[\s\S]{0,120}?\.(?:Load|LoadUrl)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Android Coil image load absolute — #168.
pub static ANDROID_COIL_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:coil|imageLoader|ImageRequest\.Builder)\b[\s\S]{0,120}?(?:\.load|data)\s*[(\s]+["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Swift Kingfisher / SDWebImage absolute — #168.
pub static SWIFT_KINGFISHER_SDWEB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bkingfisher\b[\s\S]{0,120}?|\.kf\.setImage\s*\(\s*with\s*:\s*|\bsd_setImage\s*\(\s*with\s*:\s*|\bSDWebImage\b[\s\S]{0,100}?)(?:URL\s*\(\s*string\s*:\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native wmic process call / forfiles absolute URL — #171 (LOLBAS IR leftover).
pub static NATIVE_WMIC_FORFILES: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bwmic(?:\.exe)?\b[\s\S]{0,200}?process\b[\s\S]{0,120}?call\b[\s\S]{0,120}?["']([^"']{0,200}https?://[^"']{8,300})["']|\bforfiles(?:\.exe)?\b[\s\S]{0,160}?/c\s+["']([^"']{0,200}https?://[^"']{8,300})["'])"#).unwrap()
});

/// Native InfDefaultInstall absolute INF URL — #171.
pub static NATIVE_INFDEFAULTINSTALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bInfDefaultInstall(?:\.exe)?\b\s+["']?(https?://[^\s"'<>]{8,300})"#)
        .unwrap()
});

/// .NET WebBrowser.Navigate absolute — #171.
pub static DOTNET_WEBBROWSER_NAVIGATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bWebBrowser\b[\s\S]{0,80}?\.Navigate\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// PowerShell New-Object Net.WebClient DownloadString/File absolute — #171.
pub static PS_NET_WEBCLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:New-Object\s+(?:Net|System\.Net)\.WebClient|\(New-Object\s+(?:Net|System\.Net)\.WebClient\))[\s\S]{0,120}?\.(?:DownloadString|DownloadFile|DownloadData)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Perl LWP::Simple get/getstore absolute — #171.
pub static PERL_LWP_SIMPLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:LWP::Simple::)?(?:get|getstore|getprint)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Ruby open-uri / URI.open absolute — #171.
pub static RUBY_OPEN_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:URI\.open|OpenURI\.open_uri)\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Go net/http Get/Post absolute — #171.
pub static GO_HTTP_GET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhttp\.(?:Get|Post|Head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Rust reqwest/ureq get/post absolute — #172.
pub static RUST_REQWEST_UREQ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:reqwest|ureq)::(?:get|post|put|delete|head|request)\s*(?:::\w+\s*)?\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java 11+ HttpRequest.newBuilder().uri absolute — #172.
pub static JAVA_HTTPCLIENT_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHttpRequest\.newBuilder\s*\([^\)]{0,40}\)\s*[\s\S]{0,120}?\.uri\s*\(\s*(?:URI\.create\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Apache HttpGet/HttpPost absolute — #172.
pub static JAVA_APACHE_HTTPGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+)?Http(?:Get|Post|Put|Delete|Head|Patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ASP/VBS Shell.Application ShellExecute/Open absolute — #172.
pub static ASP_SHELL_APPLICATION_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bShell\.Application\b[\s\S]{0,120}?(?:\.ShellExecute|\.Open|\.Explore)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PowerShell Start-BitsTransfer -Source absolute — #172.
pub static PS_START_BITSTRANSFER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bStart-BitsTransfer\b[\s\S]{0,160}?(?:-Source|-source)\s+["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ObjC NSURLSession URLWithString absolute — #172.
pub static OBJC_NSURLSESSION_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bNSURL\b[\s\S]{0,40}?URLWithString\s*:\s*@?["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Browser-extension chrome/browser.downloads.download url — #172.
pub static JS_CHROME_DOWNLOADS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:chrome|browser)\.downloads\.download\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Rust isahc/surf/hyper get absolute — #173.
pub static RUST_ISAH_SURF_HYPER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:isahc|surf)::(?:get|post|put|delete|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Android Ion.with().load absolute — #173.
pub static JAVA_ION_WITH_LOAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bIon\.with\s*\([^\)]{0,40}\)\s*[\s\S]{0,80}?\.load\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

///  .NET FtpWebRequest/WebRequest.Create ftp|http absolute — #173.
pub static DOTNET_FTPWEBREQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FtpWebRequest|WebRequest)\.Create(?:Http)?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// PowerShell IEX/Invoke-Expression near remote download absolute — #173.
pub static PS_IEX_DOWNLOAD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:IEX|Invoke-Expression)\b[\s\S]{0,200}?(?:DownloadString|DownloadFile|Invoke-RestMethod|Invoke-WebRequest|IRM|IWR)\b[\s\S]{0,120}?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ObjC NSURLConnection requestWithURL absolute — #173.
pub static OBJC_NSURLCONNECTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bNSURLConnection\b[\s\S]{0,160}?(?:requestWithURL|URLWithString)\s*:?\s*@?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Java new URL(...).openStream/openConnection absolute — #173.
pub static JAVA_URL_OPENSTREAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+URL\s*\(\s*["'](https?://[^"']{8,300})["']\s*\)\s*\.\s*(?:openStream|openConnection)\s*\("#).unwrap()
});

/// ColdFusion cfhttp url absolute — #173.
pub static CF_CFHTTP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)<cfhttp\b[^>]{0,200}?\burl\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Rust minreq/attohttpc get/post absolute — #174.
pub static RUST_MINREQ_ATTOHTTPC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:minreq|attohttpc)::(?:get|post|put|delete|head)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native xdg-open / mac open / cmd start absolute URL — #174.
pub static NATIVE_XDG_OPEN_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bxdg-open\s+|\bopen\s+(?:-a\s+\S+\s+)?|\bstart\s+(?:/?\w+\s+)*)["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// .NET ProcessStartInfo FileName/Arguments absolute URL — #174.
pub static DOTNET_PROCESSSTARTINFO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bProcessStartInfo\b[\s\S]{0,160}?(?:FileName|Arguments|fileName)\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Android Volley StringRequest absolute — #174.
pub static JAVA_VOLLEY_STRINGREQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+StringRequest\s*\(\s*[^,]{0,80},\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// .NET ProcessStartInfo UseShellExecute URL launch — #174.
pub static DOTNET_USESHELLEXECUTE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bUseShellExecute\s*=\s*true\b[\s\S]{0,120}?(?:FileName|fileName)\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Rust reqwest::blocking get/post absolute — #174.
pub static RUST_REQWEST_BLOCKING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\breqwest::blocking::(?:get|Client)[\s\S]{0,80}?(?:get|post|put|delete|head)?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Rust hyper::Request / Client absolute URL - #175.
pub static RUST_HYPER_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhyper::(?:Request|Client)(?:::[A-Za-z_]+)*\s*(?:::(?:get|post|put|delete|head|builder)\s*)?\(?\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Ruby Faraday / HTTParty absolute - #175.
pub static RUBY_FARADAY_HTTPARTY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Faraday|HTTParty)\.(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Go colly Visit absolute - #175.
pub static GO_COLLY_VISIT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r#"(?is)\.Visit\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap());

/// Go resty R().Get/SetURL absolute - #175.
pub static GO_RESTY_R: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bresty\b[\s\S]{0,120}?\.(?:R\s*\(\s*\)\s*\.)?(?:Get|Post|Put|Delete|Head|SetURL)\s*\(\s*["'](https?://[^"']{8,300})["']|\.SetURL\s*\(\s*["'](https?://[^"']{8,300})["'])"#).unwrap()
});

/// Python scrapy.Request absolute - #175.
pub static PY_SCRAPY_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bscrapy\.Request\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Perl LWP::UserAgent get/post absolute - #175.
pub static PERL_LWP_USERAGENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bLWP::UserAgent\b[\s\S]{0,200}?->(?:get|post|head|put|request)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Perl Mojo::UserAgent get/post absolute - #175.
pub static PERL_MOJO_USERAGENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bMojo::UserAgent\b[\s\S]{0,160}?->(?:get|post|head|put|delete)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Native libcurl curl_easy_setopt CURLOPT_URL absolute - #175.
pub static NATIVE_CURL_EASY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bcurl_easy_setopt\s*\([^,]{0,80},\s*CURLOPT_URL\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Capacitor / Ionic Http request absolute - #175.
pub static MOBILE_CAPACITOR_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Capacitor\.Plugins\.)?Http\.(?:get|post|request|put|delete)\s*\(\s*\{[\s\S]{0,200}?\burl\s*:\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Perl WWW::Mechanize get/post absolute - #176.
pub static PERL_WWW_MECHANIZE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWWW::Mechanize\b[\s\S]{0,200}?->(?:get|post|put|head|submit_form)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Ruby Typhoeus get/post absolute - #176.
pub static RUBY_TYPHOEUS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bTyphoeus\.(?:get|post|put|delete|head|patch)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Python pycurl CURLOPT_URL absolute - #176.
pub static PY_PYCURL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:pycurl|c)\.(?:setopt|PERFORM)[\s\S]{0,80}?(?:URL|pycurl\.URL)\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Python httplib2.Http request absolute - #176.
pub static PY_HTTPLIB2_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bhttplib2\.Http\b[\s\S]{0,160}?\.request\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Workbox registerRoute / NetworkFirst absolute - #176.
pub static JS_WORKBOX_ROUTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bworkbox\b[\s\S]{0,200}?(?:registerRoute|precacheAndRoute|setCatchHandler)[\s\S]{0,120}?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Cordova / advanced-http absolute - #176.
pub static MOBILE_CORDOVA_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:cordova\.plugin\.http|cordovaHTTP|http)\.(?:get|post|put|delete|sendRequest)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// React Native Linking.openURL absolute - #176.
pub static MOBILE_RN_LINKING_OPENURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bLinking\.openURL\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Greasemonkey/Tampermonkey unsafeWindow location/href assign absolute - #176.
pub static JS_UNSAFEWINDOW_LOCATION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bunsafeWindow\s*(?:\[[\"']location[\"']\]|\.location)(?:\.href)?\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Dart Dio get/post absolute - #177.
pub static DART_DIO_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dio\s*\(\s*\)\s*\.)?(?:dio\.)?(?:get|post|put|delete|head|patch|download)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Dart http.get/post Uri.parse absolute - #177.
pub static DART_HTTP_GET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhttp\.(?:get|post|put|delete|head|patch|read)\s*\(\s*(?:Uri\.parse\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Elixir HTTPoison / Tesla get absolute - #177.
pub static ELIXIR_HTTPOISON_TESLA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:HTTPoison|Tesla)\.(?:get|post|put|delete|head|patch|request)\!?\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Scala sttp uri"..." / Uri absolute - #177.
pub static SCALA_STTP_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\buri\s*\"(https?://[^\"]{8,300})\"|\bUri\s*\(\s*\"(https?://[^\"]{8,300})\"\s*\))"#).unwrap()
});

/// Clojure clj-http client get/post absolute - #177.
pub static CLOJURE_CLJ_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:client/|http/|clj-http\.client/)(?:get|post|put|delete|head|request)\s+["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// R httr GET/POST absolute - #177.
pub static R_HTTR_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhttr::(?:GET|POST|PUT|DELETE|HEAD|PATCH|VERB)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Julia HTTP.get/post absolute - #177.
pub static JULIA_HTTP_GET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHTTP\.(?:get|post|put|delete|head|request|open)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Crystal HTTP::Client get/post absolute - #177.
pub static CRYSTAL_HTTP_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bHTTP::Client\.(?:get|post|put|delete|head|patch)\s+(?:["'](https?://[^"']{8,300})["']|\(\s*["'](https?://[^"']{8,300})["'])"#).unwrap()
});

/// Native aria2c absolute URL download - #178.
pub static NATIVE_ARIA2C_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\baria2c(?:\.exe)?\b[\s\S]{0,160}?["']?(https?://[^\s"'<>]{8,300})"#)
        .unwrap()
});

/// Swift Alamofire AF.request absolute - #178.
pub static SWIFT_AF_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bAF\.(?:request|download|upload)\s*\(\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// .NET Convert.FromBase64String / FromBase64String payload capture - #178 (decode in peel).
pub static DOTNET_FROMBASE64_B64: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:Convert\.)?FromBase64String\s*\(\s*["']([A-Za-z0-9+/=\s]{16,8000})["']"#,
    )
    .unwrap()
});

/// PowerShell -EncodedCommand / -enc base64 payload - #178 (UTF-16LE decode in peel).
pub static PS_ENCODED_COMMAND_B64: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:powershell(?:\.exe)?|pwsh(?:\.exe)?)\b[\s\S]{0,120}?-(?:EncodedCommand|enc)\s+["']?([A-Za-z0-9+/=]{24,12000})"#).unwrap()
});

/// JS location.href / window.location assign absolute quote - #178.
pub static JS_LOCATION_HREF_ASSIGN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:window\.)?location(?:\.href)?\s*=\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// JS document.location assign absolute quote - #178.
pub static JS_DOCUMENT_LOCATION_ASSIGN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bdocument\.location(?:\.href)?\s*=\s*["'](https?://[^"']{8,300})["']"#)
        .unwrap()
});

/// Android Volley ImageRequest / JsonObjectRequest absolute - #178.
pub static JAVA_VOLLEY_IMAGE_JSON_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+(?:ImageRequest|JsonObjectRequest|JsonArrayRequest|StringRequest)\s*\(\s*(?:Request\.Method\.[A-Z]+,\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Go net/http NewRequest absolute - #178 (complements http.Get).
pub static GO_HTTP_NEWREQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhttp\.NewRequest(?:WithContext)?\s*\(\s*["'][A-Za-z]{3,8}["']\s*,\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Go fasthttp Get/Post absolute - #179.
pub static GO_FASTHTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bfasthttp\.(?:Get|Post|GetTimeout|PostTimeout)\s*\(\s*[^,]{0,40},\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Python urllib3 request/urlopen absolute - #179.
pub static PY_URLLIB3_REQUEST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\burllib3\b[\s\S]{0,160}?\.(?:request|urlopen)\s*\(\s*(?:["'][A-Za-z]{3,8}["']\s*,\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// git clone absolute http(s) - #179 (IR supply-chain leftover).
pub static NATIVE_GIT_CLONE_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bgit(?:\.exe)?\s+clone\b[\s\S]{0,80}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// pip install absolute URL / wheel - #179.
pub static NATIVE_PIP_INSTALL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bpip(?:3)?(?:\.exe)?\s+install\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#)
        .unwrap()
});

/// npm install absolute tarball/git URL - #179.
pub static NATIVE_NPM_INSTALL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bnpm(?:\.cmd)?\s+(?:i|install|add)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#,
    )
    .unwrap()
});

/// JS top/self/parent.location(.href) assign absolute quote - #179.
pub static JS_FRAME_LOCATION_ASSIGN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:top|self|parent)\.location(?:\.href)?\s*=\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// CSS background-image / background url absolute - #179 (SEO hide / inject).
pub static CSS_BACKGROUND_IMAGE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bbackground(?:-image)?\s*:\s*[^;]{0,80}?url\s*\(\s*["']?(https?://[^"')\s]{8,300})"#).unwrap()
});

/// Win32 WinExec absolute URL argument - #179 (LOLBAS-ish IR leftover).
pub static NATIVE_WINEXEC_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWinExec\s*\(\s*["'][^"']{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// yarn / pnpm / bun add absolute package URL - #180.
pub static NATIVE_YARN_PNPM_BUN_ADD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:yarn(?:\.cmd|\.js)?|pnpm(?:\.cmd)?|bun(?:\.exe)?)\s+(?:add|install)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// cargo install --git absolute - #180.
pub static NATIVE_CARGO_INSTALL_GIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bcargo(?:\.exe)?\s+install\b[\s\S]{0,80}?--git\s+["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// go get / go install absolute module URL - #180.
pub static NATIVE_GO_GET_INSTALL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bgo(?:\.exe)?\s+(?:get|install)\b[\s\S]{0,80}?(https?://[^\s"'<>]{8,300})"#)
        .unwrap()
});

/// composer require / create-project absolute VCS URL - #180.
pub static NATIVE_COMPOSER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bcomposer(?:\.phar|\.bat)?\s+(?:require|create-project)\b[\s\S]{0,160}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// gem install absolute gem/source URL - #180.
pub static NATIVE_GEM_INSTALL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bgem(?:\.cmd)?\s+install\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#)
        .unwrap()
});

/// CreateProcessA/W cmdline absolute URL - #180.
pub static NATIVE_CREATEPROCESS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bCreateProcess[AW]?\s*\([^;]{0,200}?["'][^"']{0,160}?(https?://[^\s"'<>]{8,300})"#,
    )
    .unwrap()
});

/// deno run / deno install absolute URL - #180.
pub static NATIVE_DENO_RUN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bdeno(?:\.exe)?\s+(?:run|install|eval)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// JS WebTransport absolute - #180.
pub static JS_WEBTRANSPORT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bnew\s+WebTransport\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#)
        .unwrap()
});

/// winget / choco / scoop install absolute URL package source - #181.
pub static NATIVE_WINGET_CHOCO_SCOOP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:winget(?:\.exe)?|choco(?:\.exe)?|scoop(?:\.cmd)?)\s+(?:install|add|upgrade)\b[\s\S]{0,160}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// helm repo add / install absolute chart URL - #181.
pub static NATIVE_HELM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhelm(?:\.exe)?\s+(?:repo\s+add|install|upgrade|pull|show)\b[\s\S]{0,160}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// kubectl apply/create -f absolute manifest URL - #181.
pub static NATIVE_KUBECTL_APPLY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bkubectl(?:\.exe)?\s+(?:apply|create|replace|get)\b[\s\S]{0,80}?(?:-f|--filename)\s+["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// explorer.exe / start msedge|chrome|firefox absolute URL - #181.
pub static NATIVE_EXPLORER_BROWSER_START: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:\bexplorer(?:\.exe)?\s+|\bstart\s+(?:/?\w+\s+)*(?:msedge|chrome|firefox|iexplore|brave|opera)(?:\.exe)?\s+)["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// gRPC Dial/NewClient absolute target - #181.
pub static GO_GRPC_DIAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bgrpc\.(?:Dial|DialContext|NewClient)\s*\(\s*["']((?:https?|dns)://[^"']{4,300})["']"#).unwrap()
});

/// mqtt.connect absolute ws/wss/http - #181.
pub static JS_MQTT_CONNECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bmqtt\.connect\s*\(\s*["']((?:https?|wss?)://[^"']{8,300})["']"#).unwrap()
});

/// dotnet tool / nuget install absolute source URL - #181.
pub static NATIVE_DOTNET_NUGET_SOURCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:dotnet(?:\.exe)?\s+tool\s+install|nuget(?:\.exe)?\s+install|dotnet(?:\.exe)?\s+add\s+package)\b[\s\S]{0,200}?(?:--add-source|-Source|--source)\s+["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// PowerShell -Command/-c near remote download absolute URL - #181.
pub static PS_COMMAND_DOWNLOAD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:powershell(?:\.exe)?|pwsh(?:\.exe)?)\s+(?:-NoProfile\s+)?(?:-Command|-c)\s+["'][^"']{0,300}?(?:DownloadString|DownloadFile|Invoke-WebRequest|Invoke-RestMethod|IWR|IRM)\b[^"']{0,200}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// docker/podman pull/run absolute registry or URL leftover - #182.
pub static NATIVE_DOCKER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:docker|podman)(?:\.exe)?\s+(?:pull|run|build|load|import)\b[\s\S]{0,160}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// brew / conda install absolute channel or formula URL - #182.
pub static NATIVE_BREW_CONDA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:brew(?:\.exe)?\s+install|conda(?:\.exe)?\s+install|mamba(?:\.exe)?\s+install)\b[\s\S]{0,160}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// .NET Assembly.LoadFrom/LoadFile absolute URL - #182 (IR remote assembly).
pub static DOTNET_ASSEMBLY_LOAD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bAssembly\.(?:LoadFrom|LoadFile|Load)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// Cordova/Ionic/Expo InAppBrowser / WebBrowser open absolute - #182.
pub static MOBILE_INAPPBROWSER_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:InAppBrowser|WebBrowser|Browser)\.(?:open|openBrowserAsync|openAuthSessionAsync)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// nats.connect / amqp.connect absolute - #182.
pub static JS_NATS_AMQP_CONNECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:nats|amqp(?:\.connect)?)\.connect\s*\(\s*["']((?:https?|wss?|amqp|nats)://[^"']{8,300})["']"#).unwrap()
});

/// redis.createClient url absolute - #182.
pub static JS_REDIS_CREATE_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bredis\.createClient\s*\(\s*(?:\{[\s\S]{0,120}?\burl\s*:\s*)?["']((?:https?|redis|rediss)://[^"']{8,300})["']"#).unwrap()
});

/// chromium/chrome/msedge/firefox --app=/-url absolute - #182.
pub static NATIVE_BROWSER_APP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:chromium|chrome|google-chrome|msedge|firefox|brave)(?:\.exe)?\b[\s\S]{0,80}?(?:--app=|-url\s+)["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// Android WebView loadDataWithBaseURL absolute base - #182.
pub static JAVA_LOAD_DATA_BASE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.loadDataWithBaseURL\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ansible-galaxy install/role absolute git/http URL - #183.
pub static NATIVE_ANSIBLE_GALAXY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bansible-galaxy\b[\s\S]{0,80}?(?:install|role\s+install|collection\s+install)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// terraform module/backend source absolute URL - #183.
pub static NATIVE_TERRAFORM_SOURCE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:source|backend)\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// snap / flatpak / pipx install absolute URL - #183.
pub static NATIVE_SNAP_FLATPAK_PIPX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:snap(?:\.exe)?|flatpak(?:\.exe)?|pipx)\s+install\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// Electron/NW shell.openExternal absolute - #183.
pub static JS_SHELL_OPEN_EXTERNAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:shell|nw\.Shell|require\(["']electron["']\))\.(?:openExternal|openItem)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// Electron BrowserWindow/webview loadURL absolute - #183.
pub static JS_ELECTRON_LOAD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\.(?:loadURL|loadFile)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// React useNavigate / navigate absolute URL - #183.
pub static JS_USE_NAVIGATE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:navigate|useNavigate\s*\(\s*\)\s*)\s*\(\s*["'](https?://[^"']{8,300})["']"#,
    )
    .unwrap()
});

/// curl -o/-O/--output and wget -O absolute URL - #183.
pub static NATIVE_CURL_WGET_OUTPUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:curl(?:\.exe)?\s+(?:-[^\s]+\s+){0,6}(?:-o|-O|--output)\s+\S+\s+|wget(?:\.exe)?\s+(?:-[^\s]+\s+){0,6}-O\s+\S+\s+)["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// curl|sh / wget|bash pipe IR leftover absolute - #183.
pub static NATIVE_CURL_PIPE_SHELL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:curl|wget)(?:\.exe)?\b[\s\S]{0,120}?(https?://[^\s"'|<>]{8,300})[\s\S]{0,40}?\|[\s\S]{0,20}?(?:sh|bash|zsh|powershell|pwsh)\b"#).unwrap()
});

/// vagrant box add absolute box URL - #184.
pub static NATIVE_VAGRANT_BOX_ADD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bvagrant(?:\.exe)?\s+box\s+add\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#)
        .unwrap()
});

/// packer iso_url / iso_urls absolute - #184.
pub static NATIVE_PACKER_ISO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\biso_urls?\s*=\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// nix-env / nix profile / nix-shell absolute install URL - #184.
pub static NATIVE_NIX_INSTALL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:nix-env|nix(?:\.exe)?\s+profile|nix-shell)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// apt/apt-get install absolute .deb URL - #184.
pub static NATIVE_APT_DEB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:apt-get|apt)(?:\.exe)?\s+install\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#,
    )
    .unwrap()
});

/// .NET WebView2.Source absolute URL assign - #184.
pub static DOTNET_WEBVIEW2_SOURCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:WebView2|CoreWebView2)\.?Source\s*=\s*(?:new\s+Uri\s*\(\s*)?["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// azcopy / rclone copy absolute http(s) - #184.
pub static NATIVE_AZCOPY_RCLONE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:azcopy(?:\.exe)?|rclone(?:\.exe)?)\s+(?:copy|sync|cp)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// node/bun -e fetch absolute - #184.
pub static JS_NODE_E_FETCH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:node|bun)(?:\.exe)?\s+-e\s+["'][^"']{0,200}?fetch\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// python -c urllib/urlopen absolute - #184.
pub static PY_C_URLOPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bpython(?:3)?(?:\.exe)?\s+-c\s+["'][^"']{0,240}?(?:urlopen|urlretrieve)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// schtasks /TR absolute URL leftover - #185 (Windows persistence IR).
pub static NATIVE_SCHTASKS_TR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bschtasks(?:\.exe)?\b[\s\S]{0,320}?(?:/TR|/tr)\b[\s\S]{0,240}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// mshta javascript: payload embedding absolute http(s) - #185 (LOLBAS variant).
pub static NATIVE_MSHTA_JS_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bmshta(?:\.exe)?\s+["']?javascript:[^"'<\n]{0,400}?(https?://[^\s"'<>]{8,300})"#,
    )
    .unwrap()
});

/// curl|wget absolute | iex / Invoke-Expression - #185 (PS pipe IR).
pub static NATIVE_CURL_PIPE_IEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:curl|wget)(?:\.exe)?\b[\s\S]{0,120}?(https?://[^\s"'|<>]{8,300})[\s\S]{0,40}?\|[\s\S]{0,24}?(?:iex|Invoke-Expression)\b"#).unwrap()
});

/// Register-PSRepository -SourceLocation absolute - #185 (PSGallery hijack leftover).
pub static PS_REGISTER_PSREPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRegister-PSRepository\b[\s\S]{0,220}?(?:-SourceLocation|-PublishLocation|-ScriptSourceLocation)\s+["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// php -r file_get_contents/fopen/readfile absolute - #185.
pub static PHP_R_REMOTE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bphp(?:\.exe)?\s+-r\s+["'][\s\S]{0,280}?(?:file_get_contents|fopen|readfile|curl_init)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// ruby -e open/URI.open absolute - #185.
pub static RUBY_E_OPEN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bruby(?:\.exe)?\s+-e\s+["'][\s\S]{0,240}?(?:URI\.open|URI\.parse|open)\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// R download.file absolute - #185.
pub static R_DOWNLOAD_FILE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bdownload\.file\s*\(\s*["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// axel absolute URL download - #185.
pub static NATIVE_AXEL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\baxel(?:\.exe)?\b[\s\S]{0,100}?["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// puppet module install absolute - #185 (config-mgmt supply chain).
pub static NATIVE_PUPPET_MODULE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bpuppet(?:\.exe)?\s+module\s+install\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#,
    )
    .unwrap()
});

/// CN cloud CLI ossutil/coscmd/qshell absolute http(s) - #186.
pub static NATIVE_OSSUTIL_COSCMD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ossutil(?:64)?|coscmd|qshell)(?:\.exe)?\b[\s\S]{0,160}?(?:cp|get|download|sync|getobject|put)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// minio mc cp/mirror absolute http(s) - #186.
pub static NATIVE_MC_MINIO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bmc(?:\.exe)?\s+(?:cp|mirror|pipe)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#,
    )
    .unwrap()
});

/// svn checkout/export + hg clone absolute - #186.
pub static NATIVE_SVN_HG_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:svn(?:\.exe)?\s+(?:checkout|co|export)|hg(?:\.exe)?\s+clone)\b[\s\S]{0,80}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// git submodule add absolute - #186.
pub static NATIVE_GIT_SUBMODULE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bgit(?:\.exe)?\s+submodule\s+add\b[\s\S]{0,80}?(https?://[^\s"'<>]{8,300})"#,
    )
    .unwrap()
});

/// New-ScheduledTaskAction -Argument absolute URL leftover - #186.
pub static PS_NEW_SCHEDULED_TASK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bNew-ScheduledTaskAction\b[\s\S]{0,220}?(?:-Argument|-Arguments)\s+["'][\s\S]{0,280}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// Install-Package / Install-PackageProvider -Source absolute - #186.
pub static PS_INSTALL_PACKAGE_SRC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Install-Package|Install-PackageProvider)\b[\s\S]{0,200}?(?:-Source|-source)\s+["'](https?://[^"']{8,300})["']"#).unwrap()
});

/// cpanm / luarocks install absolute - #186.
pub static NATIVE_CPANM_LUAROCKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:cpanm(?:\.bat)?|luarocks(?:\.exe)?)\b[\s\S]{0,80}?(?:install\s+)?["']?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// obsutil / bcecmd absolute transfer - #186 (CN cloud IR leftover).
pub static NATIVE_OBSUTIL_BCECMD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:obsutil|bcecmd)(?:\.exe)?\b[\s\S]{0,160}?(?:cp|copy|get|download|sync)\b[\s\S]{0,120}?(https?://[^\s"'<>]{8,300})"#).unwrap()
});

/// installutil / regasm / regsvcs absolute URL - #187 (LOLBAS IR leftover).
pub static NATIVE_INSTALLUTIL_REGASM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:installutil|regasm|regsvcs)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// msbuild absolute project/import URL - #187.
pub static NATIVE_MSBUILD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bmsbuild(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// SyncAppvPublishingServer absolute - #187 (LOLBAS).
pub static NATIVE_SYNCAPPV_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bSyncAppvPublishingServer(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// busybox wget absolute - #187.
pub static NATIVE_BUSYBOX_WGET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bbusybox(?:\.exe)?\s+wget\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// Install-Module / Install-Script absolute URI leftover - #187.
pub static PS_INSTALL_MODULE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:Install-Module|Install-Script)\b[\s\S]{0,220}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// salt-call / salt cp.get_url / cmd.script absolute - #187.
pub static NATIVE_SALT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:salt-call|salt)(?:\.exe)?\b[\s\S]{0,140}?(?:state\.apply|cp\.get_url|cmd\.script)\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// kustomize build absolute remote - #187.
pub static NATIVE_KUSTOMIZE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bkustomize(?:\.exe)?\s+build\b[\s\S]{0,80}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// ansible-playbook absolute playbook URL - #187.
pub static NATIVE_ANSIBLE_PLAYBOOK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bansible-playbook(?:\.exe)?\b[\s\S]{0,80}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// flyway / liquibase absolute migrate URL - #187.
pub static NATIVE_FLYWAY_LIQUIBASE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:flyway|liquibase)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// pcalua / msdt absolute URL - #188 (LOLBAS IR leftover).
pub static NATIVE_PCALUA_MSDT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:pcalua|msdt)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// puppet bolt command/plan/script absolute - #188.
pub static NATIVE_BOLT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bbolt(?:\.exe)?\s+(?:command|plan|script|apply|file)\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// chef-client / knife absolute URL - #188.
pub static NATIVE_CHEF_KNIFE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:chef-client|knife)(?:\.bat|\.exe)?\b[\s\S]{0,140}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// poetry add / uv add|pip install absolute - #188.
pub static NATIVE_POETRY_UV_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:poetry(?:\.exe)?\s+add|uv(?:\.exe)?\s+(?:add|pip\s+install|tool\s+install))\b[\s\S]{0,100}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// npx / bunx / pnpm dlx / yarn dlx absolute - #188.
pub static NATIVE_NPX_BUNX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:npx|bunx|pnpm(?:\.cmd)?\s+dlx|yarn(?:\.cmd)?\s+dlx)(?:\.cmd)?\b[\s\S]{0,100}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// scoop bucket add / choco source add absolute - #188.
pub static NATIVE_SCOOP_BUCKET_CHOCO_SRC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:scoop(?:\.cmd)?\s+bucket\s+add|choco(?:\.exe)?\s+source\s+add)\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// conan install / vcpkg absolute - #188.
pub static NATIVE_CONAN_VCPKG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:conan(?:\.exe)?\s+(?:install|download|create)|vcpkg(?:\.exe)?\s+(?:install|x-set-installed))\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// presentationhost / ieexec absolute - #188 (LOLBAS).
pub static NATIVE_PRESENTATIONHOST_IEEXEC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:presentationhost|ieexec)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// mshta vbscript: payload embedding absolute http(s) - #189.
pub static NATIVE_MSHTA_VBS_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bmshta(?:\.exe)?\s+[\"']?vbscript:[^\"'<\n]{0,400}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// wscript/cscript absolute remote script - #189.
pub static NATIVE_WSCRIPT_CSCRIPT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:wscript|cscript)(?:\.exe)?\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// ftp/tftp absolute URL transfer - #189.
pub static NATIVE_FTP_TFTP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ftp|tftp)(?:\.exe)?\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// certreq absolute URL leftover - #189.
pub static NATIVE_CERTREQ_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bcertreq(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// extrac32/replace/print LOLBAS absolute - #189.
pub static NATIVE_EXTRAC32_REPLACE_PRINT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:extrac32(?:\.exe)?|(?:replace|print)\.exe)\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// crane/skopeo/oras absolute registry URL - #189.
pub static NATIVE_CRANE_SKOPEO_ORAS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:crane|skopeo|oras)(?:\.exe)?\s+(?:copy|pull|push|fetch|attach|blob)\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// pulumi/serverless absolute URL leftover - #189.
pub static NATIVE_PULUMI_SERVERLESS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:pulumi|serverless)(?:\.exe|\.cmd)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// helm pull absolute chart URL - #189.
pub static NATIVE_HELM_PULL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhelm(?:\.exe)?\s+pull\b[\s\S]{0,100}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// mshta about: payload embedding absolute http(s) - #190.
pub static NATIVE_MSHTA_ABOUT_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bmshta(?:\.exe)?\s+[\"']?about:[\s\S]{0,400}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// scriptrunner absolute URL - #190 (LOLBAS).
pub static NATIVE_SCRIPTRUNNER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bScriptRunner(?:\.exe)?\b[\s\S]{0,160}?(?:-appvscript\s+)?[\"']?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// AppVLP absolute URL leftover - #190 (LOLBAS).
pub static NATIVE_APPVLP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bAppVLP(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// mavinject absolute URL leftover - #190 (LOLBAS).
pub static NATIVE_MAVINJECT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bmavinject(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// wsl/bash -c absolute URL leftover - #190.
pub static NATIVE_WSL_BASH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:wsl(?:\.exe)?|bash(?:\.exe)?)\b[\s\S]{0,40}?(?:-c|--\s+|/c)\s+[\"'][\s\S]{0,200}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// esentutl/diskshadow absolute URL - #190.
pub static NATIVE_ESENTUTL_DISKSHADOW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:esentutl|diskshadow)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// xwizard/OpenWith/LaunchWinApp absolute - #190.
pub static NATIVE_XWIZARD_OPENWITH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:xwizard|OpenWith|LaunchWinApp)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// bginfo/cdb absolute URL leftover - #190 (LOLBAS).
pub static NATIVE_BGINFO_CDB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:bginfo|cdb|windbg)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// fodhelper/eventvwr/wsreset/sdclt/computerdefaults/slui absolute - #191 (UAC LOLBAS IR).
pub static NATIVE_UAC_LOLBAS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:fodhelper|eventvwr|wsreset|sdclt|computerdefaults|slui)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// regedit/reg import absolute - #191.
pub static NATIVE_REGEDIT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:regedit(?:\.exe)?|reg(?:\.exe)?\s+(?:import|add))\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// argocd/flux absolute URL leftover - #191.
pub static NATIVE_ARGOCD_FLUX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:argocd|flux)(?:\.exe|\.cmd)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// nomad/consul/vault absolute - #191.
pub static NATIVE_NOMAD_CONSUL_VAULT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:nomad|consul|vault)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// istioctl/linkerd absolute - #191.
pub static NATIVE_ISTIOCTL_LINKERD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:istioctl|linkerd)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// helm upgrade absolute chart URL - #191.
pub static NATIVE_HELM_UPGRADE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bhelm(?:\.exe)?\s+upgrade\b[\s\S]{0,120}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// kubectl run/create absolute image URL - #191.
pub static NATIVE_KUBECTL_RUN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bkubectl(?:\.exe)?\s+(?:run|create|apply)\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// pcwrun/msconfig absolute - #191 (LOLBAS).
pub static NATIVE_PCWRUN_MSCONFIG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:pcwrun|msconfig)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// psexec/paexec absolute URL leftover - #192.
pub static NATIVE_PSEXEC_PAEXEC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:psexec|paexec)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s"\'<>]{8,300})"#)
        .unwrap()
});

/// ngrok/cloudflared/localtunnel absolute - #192.
pub static NATIVE_TUNNEL_NGROK_CF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ngrok|cloudflared|lt(?:\.cmd)?|localtunnel)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s"\'<>]{8,300})"#).unwrap()
});

/// chisel/ligolo/frp absolute - #192 (tunnel IR leftover).
pub static NATIVE_CHISEL_LIGOLO_FRP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:chisel|ligolo-ng|ligolo|frpc|frps|frp)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s"\'<>]{8,300})"#).unwrap()
});

/// PHP include/include_once/require remote absolute - #192.
pub static PHP_INCLUDE_REMOTE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:include|include_once|require|require_once)\s*(?:\(?\s*)["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP eval/assert file_get_contents absolute - #192.
pub static PHP_EVAL_FGET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:eval|assert)\s*\(\s*(?:@?\s*)?file_get_contents\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP proc_open/popen/pcntl_exec absolute - #192.
pub static PHP_PROC_OPEN_POPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:proc_open|popen|pcntl_exec)\s*\(\s*["\'][^"\']{0,200}?(https?://[^\s"\'<>]{8,300})"#).unwrap()
});

/// SimplePie/MagpieRSS feed absolute - #192 (SEO feed hijack).
pub static PHP_SIMPLEPIE_MAGPIE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SimplePie|MagpieRSS|fetch_rss|fetch_feed)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// v2ray/xray/clash config absolute - #192.
pub static NATIVE_V2RAY_XRAY_CLASH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:v2ray|xray|clash|mihomo|sing-box)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s"\'<>]{8,300})"#).unwrap()
});

/// Runtime.getRuntime().exec absolute URL leftover - #193.
pub static JAVA_RUNTIME_EXEC_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bRuntime\.getRuntime\s*\(\s*\)\s*\.exec\s*\(\s*[\"'][^\"']{0,200}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// DriverManager.getConnection absolute URL - #193.
pub static JAVA_JDBC_DRIVER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bDriverManager\.getConnection\s*\(\s*[\"']((?:https?|jdbc):[^\"']{8,300})[\"']"#,
    )
    .unwrap()
});

/// URLClassLoader/MLet/JarInputStream absolute - #193.
pub static JAVA_JAR_MLET_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+URLClassLoader|MLet|JarInputStream|new\s+JarFile)\b[\s\S]{0,160}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// ldap/rmi/jndi absolute lookup leftover - #193.
pub static JAVA_JNDI_LDAP_RMI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)[\"']((?:ldap|rmi|iiop|jndi)://[^\"']{6,300})[\"']"#).unwrap()
});

/// gradle/mvn/mvnw absolute URL leftover - #193.
pub static NATIVE_GRADLE_MVN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:gradle(?:w)?|mvn|mvnw)(?:\.bat|\.cmd)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// jbang/jshell absolute URL leftover - #193.
pub static NATIVE_JBANG_JSHELL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:jbang|jshell)(?:\.exe|\.cmd)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// sbt/lein/coursier absolute URL leftover - #193.
pub static NATIVE_SBT_LEIN_COURSIER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:sbt|lein|coursier)(?:\.bat|\.cmd|\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// groovy -e / kotlin -e absolute URL leftover - #193.
pub static NATIVE_GROOVY_KOTLIN_E: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:groovy|kotlin)(?:\.exe|\.bat)?\s+-e\s+[\"'][\s\S]{0,240}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// PHP readgzfile absolute remote - #194 (IR dropper / SEO seed).
pub static PHP_READGZFILE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\breadgzfile\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP parse_ini_file / get_meta_tags absolute remote - #194.
pub static PHP_PARSE_INI_META_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:parse_ini_file|get_meta_tags)\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#,
    )
    .unwrap()
});

/// PHP md5_file / sha1_file / hash_file absolute remote - #194 (probe leftover).
pub static PHP_HASH_FILE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:md5_file|sha1_file|hash_file)\s*\(\s*(?:[\"'][a-z0-9,-]{3,32}[\"']\s*,\s*)?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java DocumentBuilder.parse absolute URL - #194 (XXE/SSRF IR leftover).
pub static JAVA_DOCUMENTBUILDER_PARSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bDocumentBuilder(?:Factory)?\b[\s\S]{0,160}?\.parse\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java SAXBuilder.build / SAXParser.parse absolute - #194.
pub static JAVA_SAX_BUILD_PARSE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SAXBuilder|SAXParser|XMLReader)\b[\s\S]{0,120}?\.(?:build|parse)\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java GroovyShell.evaluate absolute URL leftover - #194.
pub static JAVA_GROOVYSHELL_EVAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bGroovyShell\b[\s\S]{0,160}?\.(?:evaluate|parse)\s*\(\s*[\"'][^\"']{0,240}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// Java ScriptEngine / engine.eval absolute URL leftover - #194.
pub static JAVA_SCRIPTENGINE_EVAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ScriptEngine(?:Manager)?|getEngineByName)\b[\s\S]{0,200}?\.eval\s*\(\s*["\'][^"\']{0,240}?(https?://[^\s"\'<>]{8,300})"#).unwrap()
});

/// rsync / wget -r / curl --remote-name absolute - #194 (mass mirror IR).
pub static NATIVE_RSYNC_WGET_RECURSIVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:rsync(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s"\'<>]{8,300})|wget(?:\.exe)?\b[\s\S]{0,80}?-[a-zA-Z]*r[a-zA-Z]*\b[\s\S]{0,80}?(https?://[^\s"\'<>]{8,300})|curl(?:\.exe)?\s+(?:--remote-name|-O)\s+["\']?(https?://[^\s"\'<>]{8,300}))"#).unwrap()
});

/// PHP XMLReader::open absolute remote - #195 (XXE/SSRF IR leftover).
pub static PHP_XMLREADER_OPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bXMLReader::open\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP gzopen/bzopen absolute remote stream - #195.
pub static PHP_GZOPEN_BZOPEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:gzopen|bzopen|gzfile)\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#)
        .unwrap()
});

/// Java ObjectMapper readValue/readTree absolute URL - #195.
pub static JAVA_OBJECTMAPPER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bObjectMapper\b[\s\S]{0,160}?\.(?:readValue|readTree|readValues)\s*\(\s*(?:new\s+URL\s*\(\s*)?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java SnakeYAML/Yaml.load from URL openStream leftover - #195.
pub static JAVA_YAML_LOAD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Yaml|SnakeYAML)\b[\s\S]{0,200}?(?:new\s+URL\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']|\.load(?:As)?\s*\(\s*[\"'](https?://[^\"']{8,300})[\"'])"#).unwrap()
});

/// Java XStream.fromXML absolute URL leftover - #195.
pub static JAVA_XSTREAM_FROMXML: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bXStream\b[\s\S]{0,160}?\.fromXML\s*\(\s*(?:new\s+URL\s*\(\s*)?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java JAXB Unmarshaller.unmarshal absolute URL - #195.
pub static JAVA_JAXB_UNMARSHAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Unmarshaller|JAXBContext)\b[\s\S]{0,160}?\.unmarshal\s*\(\s*(?:new\s+URL\s*\(\s*)?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// lftp/ncftpget absolute URL leftover - #195.
pub static NATIVE_LFTP_NCFTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:lftp(?:\.exe)?|ncftpget(?:\.exe)?|ncftp(?:\.exe)?)\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// Java ObjectInputStream from URL.openStream absolute - #195 (deser IR leftover).
pub static JAVA_OBJECTINPUT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bObjectInputStream\b[\s\S]{0,160}?new\s+URL\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP ftp_get/ftp_put/ftp_nb_* absolute ftp/http leftover - #196.
pub static PHP_FTP_GET_PUT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ftp_(?:get|put|nb_get|nb_put|fget|fput|ssl_connect|connect))\s*\(\s*[^\)]{0,120}?[\"']((?:https?|ftp)://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP ssh2_connect / ssh2_scp_recv absolute host/url leftover - #196.
pub static PHP_SSH2_CONNECT_SCP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ssh2_connect\s*\(\s*[\"']([^\"']{4,200})[\"']|ssh2_scp_(?:recv|send)\s*\(\s*[^,)]{0,40},\s*[\"']([^\"']{4,300})[\"'])"#).unwrap()
});

/// PHP ldap_connect absolute ldap/http leftover - #196.
pub static PHP_LDAP_CONNECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bldap_connect\s*\(\s*[\"']((?:ldap|ldaps|https?)://[^\"']{6,300})[\"']"#)
        .unwrap()
});

/// scp/pscp/winscp/sftp absolute URL leftover - #196.
pub static NATIVE_SCP_PSCP_WINSCP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\b(?:scp|pscp|winscp|sftp)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#,
    )
    .unwrap()
});

/// socat/ncat/nc absolute URL or OPENSSL/TCP host leftover - #196.
pub static NATIVE_SOCAT_NCAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:socat|ncat|nc)(?:\.exe)?\b[\s\S]{0,160}?(https?://[^\s\"'<>]{8,300})"#)
        .unwrap()
});

/// Java InitialDirContext/ldap URL leftover complement - #196.
pub static JAVA_JNDI_LDAP_CONNECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:InitialDirContext|InitialLdapContext|DirContext)\b[\s\S]{0,160}?[\"']((?:ldap|ldaps)://[^\"']{6,300})[\"']"#).unwrap()
});

/// PHP mysqli_connect/pg_connect DSN absolute leftover - #196.
pub static PHP_MYSQLI_CONNECT_HOST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:mysqli_connect|pg_connect|pg_pconnect)\s*\(\s*[\"']((?:https?|pgsql|mysql)://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java MongoClients.create / MongoClientURI absolute - #196.
pub static JAVA_MONGO_CLIENT_URI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MongoClients\.create|new\s+MongoClientURI|MongoClientURI)\s*\(\s*[\"']((?:mongodb(?:\+srv)?|https?)://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP Predis/Redis connect absolute redis/http leftover - #197.
pub static PHP_PREDIS_REDIS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+Predis\\Client|Predis\\Client|new\s+Redis\s*\(|Redis::connect|->connect)\s*\(\s*[\"']((?:redis|rediss|https?)://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java Jedis/Lettuce/RedisURI absolute redis leftover - #197.
pub static JAVA_JEDIS_LETTUCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:new\s+Jedis|Jedis\s*\(|RedisURI\.create|RedisClient\.create|Lettuce)\b[\s\S]{0,120}?[\"']((?:redis|rediss|https?)://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java Elasticsearch RestClient/RestHighLevelClient absolute - #197.
pub static JAVA_ELASTICSEARCH_REST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RestHighLevelClient|RestClient\.builder|ElasticsearchClient|HttpHost)\b[\s\S]{0,160}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java CqlSession/Cassandra contact or secure-connect URL - #197.
pub static JAVA_CASSANDRA_CQL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CqlSession\.builder|Cluster\.builder|withCloudSecureConnectBundle)\b[\s\S]{0,200}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP SolrClient / Apache_Solr_Service absolute - #197.
pub static PHP_SOLR_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SolrClient|Apache_Solr_Service|Solr\s*\()\b[\s\S]{0,120}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// redis-cli -u absolute redis/http leftover - #197.
pub static NATIVE_REDIS_CLI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bredis-cli(?:\.exe)?\b[\s\S]{0,80}?(?:-u\s+)?[\"']?((?:redis|rediss|https?)://[^\s\"'<>]{8,300})"#).unwrap()
});

/// Java Couchbase Cluster.connect absolute - #197.
pub static JAVA_COUCHBASE_CLUSTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bCluster\.connect\s*\(\s*[\"']((?:couchbase|couchbases|https?)://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP Memcached addServer with scheme leftover / absolute URL dump - #197.
pub static PHP_MEMCACHED_SERVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Memcached|Memcache)::?(?:addServer|connect|pconnect)\s*\(\s*[\"']((?:https?|tcp|udp)://[^\"']{6,300}|[^\"'\s:]{4,200})[\"']"#).unwrap()
});

/// Java AmazonS3/S3Client/MinioClient endpoint absolute - #198.
pub static JAVA_S3_MINIO_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AmazonS3|AmazonS3Client|S3Client\.builder|MinioClient(?:\.builder)?|S3Presigner)\b[\s\S]{0,200}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP Aws\S3\S3Client / endpoint absolute - #198.
pub static PHP_S3_AWS_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:S3Client|Aws\\S3\\S3Client|League\\Flysystem\\AwsS3V3)\b[\s\S]{0,200}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java Neo4j GraphDatabase.driver bolt/neo4j absolute - #198.
pub static JAVA_NEO4J_BOLT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:GraphDatabase\.driver|SessionFactory\.driver)\b[\s\S]{0,80}?[\"']((?:bolt|neo4j|neo4j\+s|neo4j\+ssc|https?)://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java InfluxDBClientFactory absolute - #198.
pub static JAVA_INFLUX_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:InfluxDBClientFactory|InfluxDBFactory)\b[\s\S]{0,120}?(?:\.create|\.connect)?\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// PHP Aliyun OSS / Tencent COS / Qiniu endpoint absolute - #198.
pub static PHP_OSS_COS_QINIU: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OssClient|Qcloud\\Cos\\Client|Qiniu\\Storage\\UploadManager|new\s+OssClient)\b[\s\S]{0,200}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// NET BlobServiceClient / CloudBlobClient absolute - #198.
pub static DOTNET_BLOB_SERVICE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:BlobServiceClient|CloudBlobClient|CloudStorageAccount)\b[\s\S]{0,160}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// aws s3 cp/sync absolute https or s3 URL leftover - #198.
pub static NATIVE_AWS_S3_CLI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\baws(?:\.exe)?\s+s3\s+(?:cp|sync|mv|presign)\b[\s\S]{0,160}?((?:https?|s3)://[^\s\"'<>]{8,300})"#).unwrap()
});

/// Java ClickHouse JDBC URL leftover - #198.
pub static JAVA_CLICKHOUSE_JDBC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bClickHouseDataSource\b\s*\(\s*[\"']((?:jdbc:clickhouse|https?)://[^\"']{8,300})[\"']|(?is)[\"'](jdbc:clickhouse://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java etcd Client/ClientBuilder endpoints absolute - #199.
pub static JAVA_ETCD_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Client\.builder|ClientBuilder|io\.etcd\.jetcd\.Client)\b[\s\S]{0,160}?(?:endpoints|target)\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java Nacos ConfigService/NamingService server absolute - #199.
pub static JAVA_NACOS_CONFIG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NacosFactory|ConfigService|NamingService|NacosConfigProperties)\b[\s\S]{0,200}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java Apollo ConfigService meta/config service absolute - #199.
pub static JAVA_APOLLO_META: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ConfigService\.setMetaDomain|setMetaServerDomains)\b\s*\(\s*[\"'](https?://[^\"']{8,300})[\"']|(?is)[\"']apollo\.meta[\"']\s*[,=:]\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java CuratorFrameworkFactory connectString with scheme leftover - #199.
pub static JAVA_ZK_CURATOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CuratorFrameworkFactory|new\s+ZooKeeper)\b[\s\S]{0,160}?[\"']((?:https?|zk|zookeeper)://[^\"']{8,300})[\"']"#).unwrap()
});

/// Spring Cloud Config uri absolute - #199.
pub static JAVA_SPRING_CLOUD_CONFIG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)spring\.cloud\.config\.uri\s*[=:]\s*[\"']?(https?://[^\"\s]{8,300})|(?is)[\"']spring\.cloud\.config\.uri[\"']\s*[=:]\s*[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// etcdctl --endpoints absolute - #199.
pub static NATIVE_ETCDCTL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\betcdctl(?:\.exe)?\b[\s\S]{0,120}?--endpoints[=\s]+[\"']?(https?://[^\s\"'<>]{8,300})"#).unwrap()
});

/// PHP alibaba/nacos or Nacos client absolute - #199.
pub static PHP_NACOS_SDK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NacosClient|Alibaba\\Nacos|nacos\\NacosClient)\b[\s\S]{0,160}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});

/// Java Consul client / ConsulClient absolute URL - #199 (complements CLI #191).
pub static JAVA_CONSUL_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Consul\.builder|ConsulClient|com\.orbitz\.consul\.Consul)\b[\s\S]{0,160}?[\"'](https?://[^\"']{8,300})[\"']"#).unwrap()
});
