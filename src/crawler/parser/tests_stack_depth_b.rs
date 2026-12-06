//! Depth #160–199 multi-stack regression (#2132).
//!
//! Split from monolithic `tests_stack.rs` for file-size / maintainability.
//! **No new peels / no new fixtures in this slice** — relocate only.

use super::super::*;
use std::path::PathBuf;

#[test]
fn multi_stack_depth_160_asp_createobj_java_intent_native_inet_js_cache() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-160.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m160-asp-createobject-winhttp.bad.example",
        "m160-asp-createobject-msxml.bad.example",
        "m160-java-intent-view.bad.example",
        "m160-native-internetopenurl.bad.example",
        "m160-js-cache-put.bad.example",
        "m160-js-cache-add-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_161_asp_ie_java_tabs_native_urlopen_js_ws() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-161.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m161-asp-ie-navigate.bad.example",
        "m161-asp-ie-navigate2.bad.example",
        "m161-java-customtabs.bad.example",
        "m161-native-urlopenstream.bad.example",
        "m161-native-urlopenblocking.bad.example",
        "m161-js-websocket-tpl.bad.example",
        "m161-js-eventsource-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_162_asp_wscript_java_urltext_native_shell_js_modal() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-162.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m162-asp-wscript-run.bad.example",
        "m162-asp-wscript-run-paren.bad.example",
        "m162-java-url-text.bad.example",
        "m162-java-url-getcontent.bad.example",
        "m162-native-shellexecute.bad.example",
        "m162-js-showmodaldialog.bad.example",
        "m162-js-showmodaldialog-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_163_py_web_req_java_engine_ps_start_js_rph() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-163.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m163-py-webbrowser-open.bad.example",
        "m163-py-webbrowser-opennew.bad.example",
        "m163-py-requests-get.bad.example",
        "m163-py-requests-post.bad.example",
        "m163-java-webengine-load.bad.example",
        "m163-java-webengine-load2.bad.example",
        "m163-ps-start-process.bad.example",
        "m163-ps-start-process-fp.bad.example",
        "m163-js-rph-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_164_lolbas_webview_ps_invoke_js_share() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-164.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m164-native-certutil.bad.example",
        "m164-native-mshta.bad.example",
        "m164-native-bitsadmin.bad.example",
        "m164-java-webview-loadurl.bad.example",
        "m164-ps-invoke-webrequest.bad.example",
        "m164-ps-invoke-restmethod.bad.example",
        "m164-js-import-meta-resolve.bad.example",
        "m164-js-navigator-share.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_165_curl_swift_tabs() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-165.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m165-native-curl.bad.example",
        "m165-native-wget.bad.example",
        "m165-swift-alamofire.bad.example",
        "m165-swift-url-string.bad.example",
        "m165-swift-urlsession.bad.example",
        "m165-js-chrome-tabs-create.bad.example",
        "m165-js-browser-tabs-update.bad.example",
        "m165-js-chrome-tabs-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_166_rundll_swift_ktor_axios_tpl() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-166.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m166-native-rundll32.bad.example",
        "m166-native-regsvr32.bad.example",
        "m166-swift-uiapplication-open.bad.example",
        "m166-swift-wkwebview-load.bad.example",
        "m166-swift-sfsafarivc.bad.example",
        "m166-kotlin-ktor-get.bad.example",
        "m166-js-axios-get-tpl.bad.example",
        "m166-js-axios-cfg-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_167_msiexec_asweb_nsws_getasync_android_js_tpl() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-167.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m167-native-msiexec.bad.example",
        "m167-native-hh.bad.example",
        "m167-swift-aswebauth.bad.example",
        "m167-macos-nsworkspace.bad.example",
        "m167-dotnet-httpclient-getasync.bad.example",
        "m167-android-picasso.bad.example",
        "m167-android-glide.bad.example",
        "m167-js-jquery-get-tpl.bad.example",
        "m167-js-gm-xmlhttp-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_168_cmstp_navstr_cef_coil_king_proc() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-168.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m168-native-cmstp.bad.example",
        "m168-native-odbcconf.bad.example",
        "m168-dotnet-navigate-to-string.bad.example",
        "m168-dotnet-cefsharp-load.bad.example",
        "m168-android-coil.bad.example",
        "m168-swift-kingfisher.bad.example",
        "m168-dotnet-process-start.bad.example",
        "m168-js-superagent-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_171_wmic_wb_ps_perl_ruby_go_ky() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-171.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m171-native-wmic.bad.example",
        "m171-native-forfiles.bad.example",
        "m171-native-infdefault.bad.example",
        "m171-dotnet-webbrowser-nav.bad.example",
        "m171-ps-webclient.bad.example",
        "m171-perl-lwp.bad.example",
        "m171-ruby-openuri.bad.example",
        "m171-go-http-get.bad.example",
        "m171-js-ky-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_172_reqwest_java_shell_bits_nsurl_downloads() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-172.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m172-rust-reqwest.bad.example",
        "m172-rust-ureq.bad.example",
        "m172-java-httpclient.bad.example",
        "m172-java-httpget.bad.example",
        "m172-asp-shell-app.bad.example",
        "m172-ps-bits-transfer.bad.example",
        "m172-objc-nsurlsession.bad.example",
        "m172-js-chrome-downloads.bad.example",
        "m172-js-browser-downloads.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_173_isahc_ion_ftp_iex_nsurl_cfhttp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-173.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m173-rust-isahc.bad.example",
        "m173-rust-surf.bad.example",
        "m173-android-ion.bad.example",
        "m173-dotnet-ftpweb.bad.example",
        "m173-ps-iex-download.bad.example",
        "m173-objc-nsurlconnection.bad.example",
        "m173-java-url-openstream.bad.example",
        "m173-cf-cfhttp.bad.example",
        "m173-js-sendbeacon-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_174_minreq_desktop_xdg_psi_volley() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-174.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m174-rust-minreq.bad.example",
        "m174-rust-attohttpc.bad.example",
        "m174-java-desktop-browse.bad.example",
        "m174-native-xdg-open.bad.example",
        "m174-native-cmd-start.bad.example",
        "m174-native-mac-open.bad.example",
        "m174-dotnet-processstartinfo.bad.example",
        "m174-android-volley-string.bad.example",
        "m174-js-http-request.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_175_hyper_faraday_colly_scrapy_curl() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-175.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m175-rust-hyper.bad.example",
        "m175-rust-hyper-req.bad.example",
        "m175-ruby-faraday.bad.example",
        "m175-ruby-httparty.bad.example",
        "m175-go-colly.bad.example",
        "m175-go-resty.bad.example",
        "m175-py-scrapy.bad.example",
        "m175-perl-lwp-ua.bad.example",
        "m175-perl-mojo.bad.example",
        "m175-native-curl-easy.bad.example",
        "m175-mobile-capacitor.bad.example",
        "m175-js-tabs-create-tpl.bad.example",
        "m175-js-capacitor-http-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_176_mechanize_typhoeus_workbox_cordova() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-176.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m176-perl-mechanize.bad.example",
        "m176-ruby-typhoeus.bad.example",
        "m176-py-pycurl.bad.example",
        "m176-py-httplib2.bad.example",
        "m176-js-workbox.bad.example",
        "m176-mobile-cordova.bad.example",
        "m176-mobile-rn-linking.bad.example",
        "m176-js-rn-linking-tpl.bad.example",
        "m176-js-unsafewindow-tpl.bad.example",
        "m176-js-unsafewindow.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_177_dart_elixir_scala_r_julia() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-177.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m177-dart-dio.bad.example",
        "m177-dart-http.bad.example",
        "m177-elixir-httpoison.bad.example",
        "m177-elixir-tesla.bad.example",
        "m177-scala-sttp.bad.example",
        "m177-clojure-cljhttp.bad.example",
        "m177-r-httr.bad.example",
        "m177-julia-http.bad.example",
        "m177-crystal-http.bad.example",
        "m177-js-location-assign.bad.example",
        "m177-js-location-replace.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_178_aria2_af_fromb64_psenc_location() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-178.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m178-native-aria2c.bad.example",
        "m178-swift-af-request.bad.example",
        "m178-dotnet-fromb64.bad.example",
        "m178-ps-enc.bad.example",
        "m178-js-location-href.bad.example",
        "m178-js-document-location.bad.example",
        "m178-android-volley-image.bad.example",
        "m178-android-volley-json.bad.example",
        "m178-go-http-newrequest.bad.example",
        "m178-js-location-href-tpl.bad.example",
        "m178-js-document-location-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_179_fasthttp_urllib3_git_pip_frame_css() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-179.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m179-css-bg-image.bad.example",
        "m179-css-bg-shorthand.bad.example",
        "m179-go-fasthttp.bad.example",
        "m179-py-urllib3.bad.example",
        "m179-native-git-clone.bad.example",
        "m179-native-pip-install.bad.example",
        "m179-native-npm-install.bad.example",
        "m179-native-winexec.bad.example",
        "m179-js-top-location.bad.example",
        "m179-js-self-location.bad.example",
        "m179-js-parent-location.bad.example",
        "m179-js-top-location-tpl.bad.example",
        "m179-js-self-replace-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_180_pkg_mgr_createprocess_deno_webtransport() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-180.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m180-native-yarn-add.bad.example",
        "m180-native-pnpm-add.bad.example",
        "m180-native-bun-add.bad.example",
        "m180-native-cargo-git.bad.example",
        "m180-native-go-get.bad.example",
        "m180-native-go-install.bad.example",
        "m180-native-composer.bad.example",
        "m180-native-gem-install.bad.example",
        "m180-native-createprocess.bad.example",
        "m180-native-deno-run.bad.example",
        "m180-js-webtransport.bad.example",
        "m180-js-webtransport-tpl.bad.example",
        "m180-js-top-open-tpl.bad.example",
        "m180-js-self-open-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_181_winget_helm_kubectl_grpc_mqtt() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-181.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m181-native-winget.bad.example",
        "m181-native-choco.bad.example",
        "m181-native-scoop.bad.example",
        "m181-native-helm.bad.example",
        "m181-native-kubectl.bad.example",
        "m181-native-explorer.bad.example",
        "m181-native-msedge.bad.example",
        "m181-native-chrome.bad.example",
        "m181-go-grpc.bad.example",
        "m181-native-nuget.bad.example",
        "m181-native-dotnet-tool.bad.example",
        "m181-ps-command.bad.example",
        "m181-js-mqtt.bad.example",
        "m181-js-mqtt-tpl.bad.example",
        "m181-js-grpc-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_182_docker_assembly_inapp_nats_redis() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-182.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m182-native-docker.bad.example",
        "m182-native-podman.bad.example",
        "m182-native-brew.bad.example",
        "m182-native-conda.bad.example",
        "m182-dotnet-assembly.bad.example",
        "m182-mobile-inappbrowser.bad.example",
        "m182-mobile-webbrowser.bad.example",
        "m182-js-nats.bad.example",
        "m182-js-amqp.bad.example",
        "m182-js-redis.bad.example",
        "m182-js-redis-tls.bad.example",
        "m182-native-chrome-app.bad.example",
        "m182-native-msedge-app.bad.example",
        "m182-native-firefox-url.bad.example",
        "m182-android-loaddata.bad.example",
        "m182-js-inapp-tpl.bad.example",
        "m182-js-nats-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_183_ansible_tf_electron_curl_pipe() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-183.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m183-native-ansible.bad.example",
        "m183-native-terraform.bad.example",
        "m183-native-tf-backend.bad.example",
        "m183-native-snap.bad.example",
        "m183-native-flatpak.bad.example",
        "m183-native-pipx.bad.example",
        "m183-js-openexternal.bad.example",
        "m183-js-nw-openexternal.bad.example",
        "m183-js-loadurl.bad.example",
        "m183-js-navigate.bad.example",
        "m183-native-curl-o.bad.example",
        "m183-native-wget-o.bad.example",
        "m183-native-curl-pipe.bad.example",
        "m183-native-wget-pipe.bad.example",
        "m183-js-openexternal-tpl.bad.example",
        "m183-js-loadurl-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_184_vagrant_nix_apt_webview2_azcopy_nodee() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-184.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m184-native-vagrant.bad.example",
        "m184-native-packer.bad.example",
        "m184-native-nix.bad.example",
        "m184-native-nix-profile.bad.example",
        "m184-native-apt.bad.example",
        "m184-native-apt2.bad.example",
        "m184-dotnet-webview2.bad.example",
        "m184-dotnet-corewebview2.bad.example",
        "m184-native-azcopy.bad.example",
        "m184-native-rclone.bad.example",
        "m184-js-node-e.bad.example",
        "m184-js-bun-e.bad.example",
        "m184-py-c-urlopen.bad.example",
        "m184-py-c-urlretrieve.bad.example",
        "m184-js-url-parse-tpl.bad.example",
        "m184-js-url-parse.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_185_schtasks_mshta_iex_psrepo_php_ruby_r_axel() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-185.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m185-native-schtasks.bad.example",
        "m185-native-mshta-js.bad.example",
        "m185-native-curl-iex.bad.example",
        "m185-native-wget-iex.bad.example",
        "m185-ps-repo.bad.example",
        "m185-php-r.bad.example",
        "m185-ruby-e.bad.example",
        "m185-r-download.bad.example",
        "m185-native-axel.bad.example",
        "m185-native-puppet.bad.example",
        "m185-js-new-url-tpl.bad.example",
        "m185-js-new-url.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_186_cloudcli_vcs_sched_pkg_cpan_lua() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-186.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m186-native-ossutil.bad.example",
        "m186-native-coscmd.bad.example",
        "m186-native-qshell.bad.example",
        "m186-native-mc.bad.example",
        "m186-native-svn.bad.example",
        "m186-native-hg.bad.example",
        "m186-native-submodule.bad.example",
        "m186-ps-sched.bad.example",
        "m186-ps-pkg.bad.example",
        "m186-native-cpanm.bad.example",
        "m186-native-luarocks.bad.example",
        "m186-native-obsutil.bad.example",
        "m186-native-bcecmd.bad.example",
        "m186-js-canparse-tpl.bad.example",
        "m186-js-rph-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_187_lolbas_busybox_psmod_salt_kustomize_ansible_db() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-187.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\\n");
    for host in [
        "m187-native-installutil.bad.example",
        "m187-native-regasm.bad.example",
        "m187-native-regsvcs.bad.example",
        "m187-native-msbuild.bad.example",
        "m187-native-syncappv.bad.example",
        "m187-native-busybox.bad.example",
        "m187-ps-install-module.bad.example",
        "m187-ps-install-script.bad.example",
        "m187-native-salt.bad.example",
        "m187-native-kustomize.bad.example",
        "m187-native-ansible-pb.bad.example",
        "m187-native-flyway.bad.example",
        "m187-native-liquibase.bad.example",
        "m187-js-fontface-tpl.bad.example",
        "m187-js-audio-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_188_pcalua_bolt_chef_poetry_npx_scoop_conan() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-188.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m188-native-pcalua.bad.example",
        "m188-native-msdt.bad.example",
        "m188-native-bolt.bad.example",
        "m188-native-chef.bad.example",
        "m188-native-knife.bad.example",
        "m188-native-poetry.bad.example",
        "m188-native-uv.bad.example",
        "m188-js-npx.bad.example",
        "m188-js-bunx.bad.example",
        "m188-js-pnpm-dlx.bad.example",
        "m188-native-scoop-bucket.bad.example",
        "m188-native-choco-src.bad.example",
        "m188-native-conan.bad.example",
        "m188-native-vcpkg.bad.example",
        "m188-native-presentationhost.bad.example",
        "m188-native-ieexec.bad.example",
        "m188-js-image-src-tpl.bad.example",
        "m188-js-create-script-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_189_mshta_vbs_wscript_ftp_crane_helm_docwrite() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-189.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m189-native-mshta-vbs.bad.example",
        "m189-native-wscript.bad.example",
        "m189-native-cscript.bad.example",
        "m189-native-ftp.bad.example",
        "m189-native-tftp.bad.example",
        "m189-native-certreq.bad.example",
        "m189-native-extrac32.bad.example",
        "m189-native-replace.bad.example",
        "m189-native-print.bad.example",
        "m189-native-crane.bad.example",
        "m189-native-skopeo.bad.example",
        "m189-native-oras.bad.example",
        "m189-native-pulumi.bad.example",
        "m189-native-serverless.bad.example",
        "m189-native-helm-pull.bad.example",
        "m189-js-doc-write-tpl.bad.example",
        "m189-js-doc-writeln-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_190_mshta_about_scriptrunner_wsl_esentutl_bginfo() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-190.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m190-native-mshta-about.bad.example",
        "m190-native-scriptrunner.bad.example",
        "m190-native-appvlp.bad.example",
        "m190-native-mavinject.bad.example",
        "m190-native-wsl.bad.example",
        "m190-native-bash.bad.example",
        "m190-native-esentutl.bad.example",
        "m190-native-diskshadow.bad.example",
        "m190-native-xwizard.bad.example",
        "m190-native-openwith.bad.example",
        "m190-native-launchwinapp.bad.example",
        "m190-native-bginfo.bad.example",
        "m190-native-cdb.bad.example",
        "m190-js-eval-tpl.bad.example",
        "m190-js-settimeout-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_191_uac_regedit_gitops_mesh_helm_kubectl() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-191.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m191-native-fodhelper.bad.example",
        "m191-native-eventvwr.bad.example",
        "m191-native-wsreset.bad.example",
        "m191-native-sdclt.bad.example",
        "m191-native-computerdefaults.bad.example",
        "m191-native-slui.bad.example",
        "m191-native-regedit.bad.example",
        "m191-native-reg-import.bad.example",
        "m191-native-argocd.bad.example",
        "m191-native-flux.bad.example",
        "m191-native-nomad.bad.example",
        "m191-native-consul.bad.example",
        "m191-native-vault.bad.example",
        "m191-native-istioctl.bad.example",
        "m191-native-linkerd.bad.example",
        "m191-native-helm-upgrade.bad.example",
        "m191-native-kubectl-run.bad.example",
        "m191-native-pcwrun.bad.example",
        "m191-native-msconfig.bad.example",
        "m191-js-function-tpl.bad.example",
        "m191-js-setinterval-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_192_psexec_tunnel_php_include_wasm() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-192.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let urls: Vec<String> = links
        .iter()
        .filter_map(|l| l.resolved_url.clone())
        .collect();
    let joined = urls.join("\n");
    for host in [
        "m192-native-psexec.bad.example",
        "m192-native-paexec.bad.example",
        "m192-native-ngrok.bad.example",
        "m192-native-cloudflared.bad.example",
        "m192-native-chisel.bad.example",
        "m192-native-ligolo.bad.example",
        "m192-native-frpc.bad.example",
        "m192-php-include.bad.example",
        "m192-php-include-once.bad.example",
        "m192-php-require.bad.example",
        "m192-php-require-once.bad.example",
        "m192-php-eval-fget.bad.example",
        "m192-php-assert-fget.bad.example",
        "m192-php-proc-open.bad.example",
        "m192-php-popen.bad.example",
        "m192-php-simplepie.bad.example",
        "m192-php-fetch-rss.bad.example",
        "m192-native-v2ray.bad.example",
        "m192-native-xray.bad.example",
        "m192-native-clash.bad.example",
        "m192-js-wasm-inst-tpl.bad.example",
        "m192-js-wasm-compile-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_193_java_runtime_jdbc_jndi_build_tools() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-193.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m193-java-runtime-exec.bad.example",
        "m193-java-jdbc.bad.example",
        "m193-java-jdbc-http.bad.example",
        "m193-java-urlclassloader.bad.example",
        "m193-java-mlet.bad.example",
        "m193-java-jarinput.bad.example",
        "m193-java-ldap.bad.example",
        "m193-java-rmi.bad.example",
        "m193-native-gradle.bad.example",
        "m193-native-mvn.bad.example",
        "m193-native-mvnw.bad.example",
        "m193-native-jbang.bad.example",
        "m193-native-jshell.bad.example",
        "m193-native-sbt.bad.example",
        "m193-native-lein.bad.example",
        "m193-native-coursier.bad.example",
        "m193-native-groovy-e.bad.example",
        "m193-native-kotlin-e.bad.example",
        "m193-js-eventsource-tpl.bad.example",
        "m193-js-websocket-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_194_php_probe_java_xml_script_rsync() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-194.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m194-php-readgzfile.bad.example",
        "m194-php-parse-ini.bad.example",
        "m194-php-get-meta.bad.example",
        "m194-php-md5-file.bad.example",
        "m194-php-sha1-file.bad.example",
        "m194-php-hash-file.bad.example",
        "m194-java-documentbuilder.bad.example",
        "m194-java-saxbuilder.bad.example",
        "m194-java-saxparser.bad.example",
        "m194-java-groovyshell.bad.example",
        "m194-java-scriptengine.bad.example",
        "m194-native-rsync.bad.example",
        "m194-native-wget-r.bad.example",
        "m194-native-curl-O.bad.example",
        "m194-js-createscripturl-tpl.bad.example",
        "m194-js-system-import-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_195_php_xml_gz_java_deser_lftp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-195.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m195-php-xmlreader.bad.example",
        "m195-php-gzopen.bad.example",
        "m195-php-bzopen.bad.example",
        "m195-php-gzfile.bad.example",
        "m195-java-objectmapper.bad.example",
        "m195-java-objectmapper-url.bad.example",
        "m195-java-yaml.bad.example",
        "m195-java-xstream.bad.example",
        "m195-java-jaxb.bad.example",
        "m195-java-objectinput.bad.example",
        "m195-native-lftp.bad.example",
        "m195-native-ncftp.bad.example",
        "m195-js-createhtml-tpl.bad.example",
        "m195-js-importshim-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_196_php_ftp_ssh_ldap_mongo_scp() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-196.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m196-php-ftp-get.bad.example",
        "m196-php-ftp-put.bad.example",
        "m196-php-ftp-ssl.bad.example",
        "m196-php-ssh2-connect.bad.example",
        "m196-php-ssh2-scp.bad.example",
        "m196-php-ldap.bad.example",
        "m196-php-mysqli.bad.example",
        "m196-php-pg.bad.example",
        "m196-java-dircontext.bad.example",
        "m196-java-mongo.bad.example",
        "m196-java-mongo-srv.bad.example",
        "m196-native-scp.bad.example",
        "m196-native-pscp.bad.example",
        "m196-native-winscp.bad.example",
        "m196-native-sftp.bad.example",
        "m196-native-socat.bad.example",
        "m196-native-ncat.bad.example",
        "m196-js-globalthis-fetch-tpl.bad.example",
        "m196-js-self-fetch-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_197_php_redis_es_cassandra_solr() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-197.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m197-php-predis.bad.example",
        "m197-php-redis-connect.bad.example",
        "m197-php-redis-static.bad.example",
        "m197-java-jedis.bad.example",
        "m197-java-redisuri.bad.example",
        "m197-java-lettuce.bad.example",
        "m197-java-es-rest.bad.example",
        "m197-java-es-hlc.bad.example",
        "m197-java-cassandra.bad.example",
        "m197-php-solr.bad.example",
        "m197-native-redis-cli.bad.example",
        "m197-java-couchbase.bad.example",
        "m197-php-memcached.bad.example",
        "m197-js-import-meta-resolve-tpl.bad.example",
        "m197-js-url-parse-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_198_s3_neo4j_influx_oss_blob() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-198.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m198-java-s3.bad.example",
        "m198-java-minio.bad.example",
        "m198-php-s3.bad.example",
        "m198-java-neo4j.bad.example",
        "m198-java-neo4j-s.bad.example",
        "m198-java-influx.bad.example",
        "m198-php-oss.bad.example",
        "m198-php-cos.bad.example",
        "m198-dotnet-blob.bad.example",
        "m198-native-s3-bucket.bad.example",
        "m198-native-aws-https.bad.example",
        "m198-java-clickhouse.bad.example",
        "m198-js-navigator-share-tpl.bad.example",
        "m198-js-navigator-share-q.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}

#[test]
fn multi_stack_depth_199_etcd_nacos_apollo_zk_config() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("examples/fixtures");
    let html = std::fs::read_to_string(root.join("static/ir-multi-stack-depth-199.html")).unwrap();
    let links = extract_links(&html, "https://www.example.com/");
    let mut urls: Vec<String> = Vec::new();
    for l in &links {
        urls.push(l.href.clone());
        if let Some(r) = &l.resolved_url {
            urls.push(r.clone());
        }
    }
    let joined = urls.join("\n");
    for host in [
        "m199-java-etcd.bad.example",
        "m199-java-jetcd.bad.example",
        "m199-java-nacos.bad.example",
        "m199-java-nacos-naming.bad.example",
        "m199-java-apollo.bad.example",
        "m199-java-apollo-meta.bad.example",
        "m199-java-zk.bad.example",
        "m199-java-zookeeper.bad.example",
        "m199-java-spring-config.bad.example",
        "m199-java-spring-config-json.bad.example",
        "m199-native-etcdctl.bad.example",
        "m199-php-nacos.bad.example",
        "m199-java-consul.bad.example",
        "m199-js-worker-tpl.bad.example",
        "m199-js-sharedworker-tpl.bad.example",
    ] {
        assert!(
            urls.iter().any(|u| u.contains(host)),
            "missing {host}: {joined}"
        );
    }
}
