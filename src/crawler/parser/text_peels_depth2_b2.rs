//! Multi-stack IR depth peels — depth2 band B subsegment (#2140).
//!
//! Keyword-gated, budgeted via `resource::MAX_PEEL_MATCHES`. Defensive absolute-URL
//! recovery only. Nested under `text_peels_depth2_b` orchestrator.
//! **No new peels** — relocate only.

use url::Url;

use super::super::super::super::text::re_cache;
use super::super::super::super::util::*;
use crate::model::*;

/// yarn/pnpm/bun add + cargo/go/composer/gem install URL + CreateProcess + deno run + WebTransport - budgeted #180.
pub(in super::super::super) fn peel_php_java_js_depth_180_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http =
            low.contains("http://") || low.contains("https://") || low.contains("wss://");
        has_http
            && (low.contains("yarn ")
                || low.contains("pnpm ")
                || low.contains("bun ")
                || low.contains("cargo install")
                || low.contains("go get")
                || low.contains("go install")
                || low.contains("composer ")
                || low.contains("gem install")
                || low.contains("createprocess")
                || low.contains("deno ")
                || low.contains("webtransport")
                || low.contains("top.open")
                || low.contains("self.open"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_YARN_PNPM_BUN_ADD,
        &*re_cache::NATIVE_CARGO_INSTALL_GIT,
        &*re_cache::NATIVE_GO_GET_INSTALL,
        &*re_cache::NATIVE_COMPOSER_URL,
        &*re_cache::NATIVE_GEM_INSTALL_URL,
        &*re_cache::NATIVE_CREATEPROCESS_URL,
        &*re_cache::NATIVE_DENO_RUN_URL,
        &*re_cache::JS_WEBTRANSPORT,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://") || u.starts_with("https://") || u.starts_with("wss://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// winget/choco/scoop + helm/kubectl + explorer/browser start + grpc/mqtt + nuget/dotnet + PS -Command - budgeted #181.
pub(in super::super::super) fn peel_php_java_js_depth_181_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://")
            || low.contains("https://")
            || low.contains("wss://")
            || low.contains("dns://");
        has_http
            && (low.contains("winget")
                || low.contains("choco ")
                || low.contains("scoop ")
                || low.contains("helm ")
                || low.contains("kubectl")
                || low.contains("explorer")
                || low.contains("msedge")
                || low.contains("start chrome")
                || low.contains("start firefox")
                || low.contains("grpc.")
                || low.contains("mqtt.connect")
                || low.contains("nuget")
                || low.contains("dotnet tool")
                || low.contains("dotnet add package")
                || low.contains("powershell")
                || low.contains("pwsh "))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_WINGET_CHOCO_SCOOP,
        &*re_cache::NATIVE_HELM_URL,
        &*re_cache::NATIVE_KUBECTL_APPLY_URL,
        &*re_cache::NATIVE_EXPLORER_BROWSER_START,
        &*re_cache::GO_GRPC_DIAL,
        &*re_cache::JS_MQTT_CONNECT,
        &*re_cache::NATIVE_DOTNET_NUGET_SOURCE,
        &*re_cache::PS_COMMAND_DOWNLOAD_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://")
                || u.starts_with("https://")
                || u.starts_with("wss://")
                || u.starts_with("dns://")
            {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// docker/podman + brew/conda + Assembly.LoadFrom + InAppBrowser + nats/amqp/redis + browser --app + loadDataWithBaseURL - budgeted #182.
pub(in super::super::super) fn peel_php_java_js_depth_182_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://")
            || low.contains("https://")
            || low.contains("wss://")
            || low.contains("amqp://")
            || low.contains("nats://")
            || low.contains("redis://")
            || low.contains("rediss://");
        has_http
            && (low.contains("docker")
                || low.contains("podman")
                || low.contains("brew install")
                || low.contains("conda install")
                || low.contains("mamba install")
                || low.contains("assembly.load")
                || low.contains("inappbrowser")
                || low.contains("webbrowser.open")
                || low.contains("browser.open")
                || low.contains("nats.connect")
                || low.contains("amqp.connect")
                || low.contains("redis.createclient")
                || low.contains("--app=")
                || low.contains("-url ")
                || low.contains("loaddatawithbaseurl"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_DOCKER_URL,
        &*re_cache::NATIVE_BREW_CONDA_URL,
        &*re_cache::DOTNET_ASSEMBLY_LOAD_URL,
        &*re_cache::MOBILE_INAPPBROWSER_OPEN,
        &*re_cache::JS_NATS_AMQP_CONNECT,
        &*re_cache::JS_REDIS_CREATE_CLIENT,
        &*re_cache::NATIVE_BROWSER_APP_URL,
        &*re_cache::JAVA_LOAD_DATA_BASE_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            if u.starts_with("http://")
                || u.starts_with("https://")
                || u.starts_with("wss://")
                || u.starts_with("ws://")
                || u.starts_with("amqp://")
                || u.starts_with("nats://")
                || u.starts_with("redis://")
                || u.starts_with("rediss://")
            {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// ansible-galaxy + terraform source + snap/flatpak/pipx + Electron openExternal/loadURL + navigate + curl -o + curl|sh - budgeted #183.
pub(in super::super::super) fn peel_php_java_js_depth_183_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("ansible-galaxy")
                || low.contains("terraform")
                || (low.contains("source") && (low.contains("module") || low.contains("backend")))
                || low.contains("snap install")
                || low.contains("flatpak install")
                || low.contains("pipx install")
                || low.contains("openexternal")
                || low.contains("openitem")
                || low.contains("loadurl")
                || low.contains("usenavigate")
                || low.contains("navigate(")
                || low.contains("curl ")
                || low.contains("wget ")
                || low.contains("| sh")
                || low.contains("| bash")
                || low.contains("|sh")
                || low.contains("|bash"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_ANSIBLE_GALAXY_URL,
        &*re_cache::NATIVE_TERRAFORM_SOURCE_URL,
        &*re_cache::NATIVE_SNAP_FLATPAK_PIPX,
        &*re_cache::JS_SHELL_OPEN_EXTERNAL,
        &*re_cache::JS_ELECTRON_LOAD_URL,
        &*re_cache::JS_USE_NAVIGATE_URL,
        &*re_cache::NATIVE_CURL_WGET_OUTPUT,
        &*re_cache::NATIVE_CURL_PIPE_SHELL,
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

/// vagrant/packer + nix + apt deb + WebView2.Source + azcopy/rclone + node -e fetch + python -c urlopen - budgeted #184.
pub(in super::super::super) fn peel_php_java_js_depth_184_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("vagrant")
                || low.contains("iso_url")
                || low.contains("nix-env")
                || low.contains("nix profile")
                || low.contains("nix-shell")
                || low.contains("apt-get install")
                || low.contains("apt install")
                || low.contains("webview2")
                || low.contains("corewebview2")
                || low.contains("azcopy")
                || low.contains("rclone")
                || low.contains("node -e")
                || low.contains("bun -e")
                || low.contains("python -c")
                || low.contains("python3 -c")
                || low.contains("urlparse")
                || low.contains("url.open")
                || low.contains("urlopen")
                || low.contains("urlretrieve"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_VAGRANT_BOX_ADD,
        &*re_cache::NATIVE_PACKER_ISO_URL,
        &*re_cache::NATIVE_NIX_INSTALL_URL,
        &*re_cache::NATIVE_APT_DEB_URL,
        &*re_cache::DOTNET_WEBVIEW2_SOURCE,
        &*re_cache::NATIVE_AZCOPY_RCLONE,
        &*re_cache::JS_NODE_E_FETCH,
        &*re_cache::PY_C_URLOPEN,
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

/// schtasks/mshta-js + curl|iex + PS repo + php/ruby -r/-e + R download.file + axel + puppet - budgeted #185.
pub(in super::super::super) fn peel_php_java_js_depth_185_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("schtasks")
                || low.contains("mshta")
                || low.contains("| iex")
                || low.contains("|iex")
                || low.contains("invoke-expression")
                || low.contains("register-psrepository")
                || low.contains("php -r")
                || low.contains("ruby -e")
                || low.contains("download.file")
                || low.contains("axel")
                || low.contains("puppet module"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_SCHTASKS_TR_URL,
        &*re_cache::NATIVE_MSHTA_JS_HTTP,
        &*re_cache::NATIVE_CURL_PIPE_IEX,
        &*re_cache::PS_REGISTER_PSREPO,
        &*re_cache::PHP_R_REMOTE_URL,
        &*re_cache::RUBY_E_OPEN_URL,
        &*re_cache::R_DOWNLOAD_FILE_URL,
        &*re_cache::NATIVE_AXEL_URL,
        &*re_cache::NATIVE_PUPPET_MODULE_URL,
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

/// CN cloud CLIs + minio mc + svn/hg + git submodule + ScheduledTask + Install-Package + cpanm/luarocks - budgeted #186.
pub(in super::super::super) fn peel_php_java_js_depth_186_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("ossutil")
                || low.contains("coscmd")
                || low.contains("qshell")
                || low.contains("obsutil")
                || low.contains("bcecmd")
                || low.contains("mc cp")
                || low.contains("mc mirror")
                || low.contains("svn ")
                || low.contains("hg clone")
                || low.contains("submodule")
                || low.contains("new-scheduledtaskaction")
                || low.contains("install-package")
                || low.contains("cpanm")
                || low.contains("luarocks"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_OSSUTIL_COSCMD,
        &*re_cache::NATIVE_MC_MINIO,
        &*re_cache::NATIVE_SVN_HG_URL,
        &*re_cache::NATIVE_GIT_SUBMODULE,
        &*re_cache::PS_NEW_SCHEDULED_TASK,
        &*re_cache::PS_INSTALL_PACKAGE_SRC,
        &*re_cache::NATIVE_CPANM_LUAROCKS,
        &*re_cache::NATIVE_OBSUTIL_BCECMD,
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

/// installutil/regasm/msbuild/SyncAppv + busybox wget + Install-Module + salt/kustomize/ansible-playbook + flyway - budgeted #187.
pub(in super::super::super) fn peel_php_java_js_depth_187_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("installutil")
                || low.contains("regasm")
                || low.contains("regsvcs")
                || low.contains("msbuild")
                || low.contains("syncappvpublishingserver")
                || low.contains("busybox")
                || low.contains("install-module")
                || low.contains("install-script")
                || low.contains("salt-call")
                || low.contains("salt ")
                || low.contains("kustomize")
                || low.contains("ansible-playbook")
                || low.contains("flyway")
                || low.contains("liquibase"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_INSTALLUTIL_REGASM,
        &*re_cache::NATIVE_MSBUILD_URL,
        &*re_cache::NATIVE_SYNCAPPV_URL,
        &*re_cache::NATIVE_BUSYBOX_WGET,
        &*re_cache::PS_INSTALL_MODULE_URL,
        &*re_cache::NATIVE_SALT_URL,
        &*re_cache::NATIVE_KUSTOMIZE_URL,
        &*re_cache::NATIVE_ANSIBLE_PLAYBOOK_URL,
        &*re_cache::NATIVE_FLYWAY_LIQUIBASE,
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

/// pcalua/msdt + bolt + chef/knife + poetry/uv + npx/bunx + scoop/choco source + conan/vcpkg + presentationhost/ieexec - budgeted #188.
pub(in super::super::super) fn peel_php_java_js_depth_188_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("pcalua")
                || low.contains("msdt")
                || low.contains("bolt ")
                || low.contains("bolt.exe")
                || low.contains("chef-client")
                || low.contains("knife ")
                || low.contains("poetry ")
                || low.contains("uv add")
                || low.contains("uv pip")
                || low.contains("uv tool")
                || low.contains("npx ")
                || low.contains("bunx ")
                || low.contains("pnpm dlx")
                || low.contains("yarn dlx")
                || low.contains("scoop bucket")
                || low.contains("choco source")
                || low.contains("conan ")
                || low.contains("vcpkg ")
                || low.contains("presentationhost")
                || low.contains("ieexec"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_PCALUA_MSDT,
        &*re_cache::NATIVE_BOLT_URL,
        &*re_cache::NATIVE_CHEF_KNIFE_URL,
        &*re_cache::NATIVE_POETRY_UV_URL,
        &*re_cache::NATIVE_NPX_BUNX_URL,
        &*re_cache::NATIVE_SCOOP_BUCKET_CHOCO_SRC,
        &*re_cache::NATIVE_CONAN_VCPKG,
        &*re_cache::NATIVE_PRESENTATIONHOST_IEEXEC,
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

/// mshta vbscript + wscript/cscript + ftp/tftp + certreq + extrac32/replace/print + crane/skopeo/oras + pulumi/serverless + helm pull - budgeted #189.
pub(in super::super::super) fn peel_php_java_js_depth_189_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("mshta")
                || low.contains("vbscript:")
                || low.contains("wscript")
                || low.contains("cscript")
                || low.contains("ftp.exe")
                || low.contains("tftp")
                || low.contains("ftp -")
                || low.contains("-s:http")
                || low.contains("certreq")
                || low.contains("extrac32")
                || low.contains("replace.exe")
                || low.contains("print.exe")
                || low.contains("crane ")
                || low.contains("skopeo")
                || low.contains("oras ")
                || low.contains("pulumi")
                || low.contains("serverless")
                || low.contains("helm pull"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_MSHTA_VBS_HTTP,
        &*re_cache::NATIVE_WSCRIPT_CSCRIPT_URL,
        &*re_cache::NATIVE_FTP_TFTP_URL,
        &*re_cache::NATIVE_CERTREQ_URL,
        &*re_cache::NATIVE_EXTRAC32_REPLACE_PRINT,
        &*re_cache::NATIVE_CRANE_SKOPEO_ORAS,
        &*re_cache::NATIVE_PULUMI_SERVERLESS,
        &*re_cache::NATIVE_HELM_PULL_URL,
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

/// mshta about + scriptrunner/AppVLP/mavinject + wsl/bash -c + esentutl/diskshadow + xwizard/OpenWith + bginfo/cdb - budgeted #190.
pub(in super::super::super) fn peel_php_java_js_depth_190_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("mshta")
                || low.contains("scriptrunner")
                || low.contains("appvlp")
                || low.contains("mavinject")
                || low.contains("wsl.exe")
                || low.contains("wsl ")
                || low.contains("bash.exe")
                || low.contains("bash -c")
                || low.contains("esentutl")
                || low.contains("diskshadow")
                || low.contains("xwizard")
                || low.contains("openwith")
                || low.contains("launchwinapp")
                || low.contains("bginfo")
                || low.contains("cdb.exe")
                || low.contains("windbg"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_MSHTA_ABOUT_HTTP,
        &*re_cache::NATIVE_SCRIPTRUNNER_URL,
        &*re_cache::NATIVE_APPVLP_URL,
        &*re_cache::NATIVE_MAVINJECT_URL,
        &*re_cache::NATIVE_WSL_BASH_URL,
        &*re_cache::NATIVE_ESENTUTL_DISKSHADOW,
        &*re_cache::NATIVE_XWIZARD_OPENWITH,
        &*re_cache::NATIVE_BGINFO_CDB_URL,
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

/// UAC LOLBAS + regedit + argocd/flux + nomad/consul/vault + istioctl/linkerd + helm upgrade + kubectl + pcwrun/msconfig - budgeted #191.
pub(in super::super::super) fn peel_php_java_js_depth_191_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("fodhelper")
                || low.contains("eventvwr")
                || low.contains("wsreset")
                || low.contains("sdclt")
                || low.contains("computerdefaults")
                || low.contains("slui.exe")
                || low.contains("regedit")
                || low.contains("reg import")
                || low.contains("reg add")
                || low.contains("argocd")
                || low.contains("flux ")
                || low.contains("flux.exe")
                || low.contains("nomad ")
                || low.contains("consul ")
                || low.contains("vault ")
                || low.contains("istioctl")
                || low.contains("linkerd")
                || low.contains("helm upgrade")
                || low.contains("kubectl run")
                || low.contains("kubectl create")
                || low.contains("kubectl apply")
                || low.contains("pcwrun")
                || low.contains("msconfig"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_UAC_LOLBAS_URL,
        &*re_cache::NATIVE_REGEDIT_URL,
        &*re_cache::NATIVE_ARGOCD_FLUX_URL,
        &*re_cache::NATIVE_NOMAD_CONSUL_VAULT,
        &*re_cache::NATIVE_ISTIOCTL_LINKERD,
        &*re_cache::NATIVE_HELM_UPGRADE_URL,
        &*re_cache::NATIVE_KUBECTL_RUN_URL,
        &*re_cache::NATIVE_PCWRUN_MSCONFIG,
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

/// psexec/paexec + ngrok/cloudflared + chisel/ligolo/frp + PHP include/eval-fget/proc_open + SimplePie + v2ray/xray/clash - budgeted #192.
pub(in super::super::super) fn peel_php_java_js_depth_192_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("psexec")
                || low.contains("paexec")
                || low.contains("ngrok")
                || low.contains("cloudflared")
                || low.contains("localtunnel")
                || low.contains("chisel")
                || low.contains("ligolo")
                || low.contains("frpc")
                || low.contains("frps")
                || low.contains("include(\"http")
                || low.contains("include('http")
                || low.contains("include_once(\"http")
                || low.contains("include_once('http")
                || low.contains("require(\"http")
                || low.contains("require('http")
                || low.contains("require_once(\"http")
                || low.contains("require_once('http")
                || low.contains("eval(file_get_contents")
                || low.contains("assert(file_get_contents")
                || low.contains("proc_open")
                || low.contains("popen(")
                || low.contains("pcntl_exec")
                || low.contains("simplepie")
                || low.contains("magpierss")
                || low.contains("fetch_rss")
                || low.contains("fetch_feed")
                || low.contains("v2ray")
                || low.contains("xray")
                || low.contains("clash")
                || low.contains("mihomo")
                || low.contains("sing-box"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::NATIVE_PSEXEC_PAEXEC,
        &*re_cache::NATIVE_TUNNEL_NGROK_CF,
        &*re_cache::NATIVE_CHISEL_LIGOLO_FRP,
        &*re_cache::PHP_INCLUDE_REMOTE_URL,
        &*re_cache::PHP_EVAL_FGET_URL,
        &*re_cache::PHP_PROC_OPEN_POPEN,
        &*re_cache::PHP_SIMPLEPIE_MAGPIE,
        &*re_cache::NATIVE_V2RAY_XRAY_CLASH,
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

/// Java Runtime/JDBC/Jar/JNDI + gradle/mvn + jbang/jshell + sbt/lein/coursier + groovy/kotlin -e - budgeted #193.
pub(in super::super::super) fn peel_php_java_js_depth_193_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://")
            || low.contains("https://")
            || low.contains("ldap://")
            || low.contains("rmi://")
            || low.contains("jdbc:");
        has_http
            && (low.contains("runtime.getruntime")
                || low.contains("drivermanager")
                || low.contains("urlclassloader")
                || low.contains("jarinputstream")
                || low.contains("new jarfile")
                || low.contains("mlet")
                || low.contains("ldap://")
                || low.contains("rmi://")
                || low.contains("jndi:")
                || low.contains("gradle ")
                || low.contains("gradlew")
                || low.contains("mvn ")
                || low.contains("mvnw")
                || low.contains("jbang")
                || low.contains("jshell")
                || low.contains("sbt ")
                || low.contains("lein ")
                || low.contains("coursier")
                || low.contains("groovy")
                || low.contains("kotlin -e")
                || low.contains("kotlin.exe"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_RUNTIME_EXEC_URL,
        &*re_cache::JAVA_JDBC_DRIVER_URL,
        &*re_cache::JAVA_JAR_MLET_URL,
        &*re_cache::JAVA_JNDI_LDAP_RMI,
        &*re_cache::NATIVE_GRADLE_MVN_URL,
        &*re_cache::NATIVE_JBANG_JSHELL,
        &*re_cache::NATIVE_SBT_LEIN_COURSIER,
        &*re_cache::NATIVE_GROOVY_KOTLIN_E,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let Some(raw) = caps.get(1) else { continue };
            let u = raw.as_str().trim();
            // accept http(s) and common Java naming URLs used in IR leftovers
            if u.starts_with("http://")
                || u.starts_with("https://")
                || u.starts_with("ldap://")
                || u.starts_with("rmi://")
                || u.starts_with("iiop://")
                || u.starts_with("jndi:")
                || u.starts_with("jdbc:")
            {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// PHP readgzfile/parse_ini/get_meta/hash_file + Java DocumentBuilder/SAX/GroovyShell/ScriptEngine + rsync/wget -r - budgeted #194.
pub(in super::super::super) fn peel_php_java_js_depth_194_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("readgzfile")
                || low.contains("parse_ini_file")
                || low.contains("get_meta_tags")
                || low.contains("md5_file")
                || low.contains("sha1_file")
                || low.contains("hash_file")
                || low.contains("documentbuilder")
                || low.contains("saxbuilder")
                || low.contains("saxparser")
                || low.contains("xmlreader")
                || low.contains("groovyshell")
                || low.contains("scriptengine")
                || low.contains("getenginebyname")
                || low.contains("rsync")
                || (low.contains("wget")
                    && (low.contains(" -r")
                        || low.contains("-r ")
                        || low.contains("-rk")
                        || low.contains(
                            "-r
",
                        )
                        || low.contains("--recursive")))
                || low.contains("curl --remote-name")
                || low.contains("curl -o ")
                || low.contains("curl.exe --remote-name")
                || low.contains("curl.exe -o "))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_READGZFILE_URL,
        &*re_cache::PHP_PARSE_INI_META_URL,
        &*re_cache::PHP_HASH_FILE_URL,
        &*re_cache::JAVA_DOCUMENTBUILDER_PARSE,
        &*re_cache::JAVA_SAX_BUILD_PARSE,
        &*re_cache::JAVA_GROOVYSHELL_EVAL,
        &*re_cache::JAVA_SCRIPTENGINE_EVAL,
        &*re_cache::NATIVE_RSYNC_WGET_RECURSIVE,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            // multi-group regex (rsync/wget/curl): take first non-empty capture group
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| !u.is_empty());
            let Some(u) = raw else { continue };
            if u.starts_with("http://") || u.starts_with("https://") {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// PHP XMLReader/gzopen + Java ObjectMapper/Yaml/XStream/JAXB/ObjectInputStream + lftp/ncftp - budgeted #195.
pub(in super::super::super) fn peel_php_java_js_depth_195_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_http = low.contains("http://") || low.contains("https://");
        has_http
            && (low.contains("xmlreader::open")
                || low.contains("xmlreader.open")
                || low.contains("gzopen")
                || low.contains("bzopen")
                || low.contains("gzfile")
                || low.contains("objectmapper")
                || low.contains("readvalue")
                || low.contains("readtree")
                || low.contains("snakeyaml")
                || low.contains("new yaml")
                || low.contains("xstream")
                || low.contains("fromxml")
                || low.contains("unmarshaller")
                || low.contains("jaxbcontext")
                || low.contains("objectinputstream")
                || low.contains("lftp")
                || low.contains("ncftp"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_XMLREADER_OPEN,
        &*re_cache::PHP_GZOPEN_BZOPEN,
        &*re_cache::JAVA_OBJECTMAPPER_URL,
        &*re_cache::JAVA_YAML_LOAD_URL,
        &*re_cache::JAVA_XSTREAM_FROMXML,
        &*re_cache::JAVA_JAXB_UNMARSHAL,
        &*re_cache::NATIVE_LFTP_NCFTP,
        &*re_cache::JAVA_OBJECTINPUT_URL,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| u.starts_with("http://") || u.starts_with("https://"));
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP ftp/ssh2/ldap/mysqli + Java DirContext/MongoClient + scp/pscp/socat/ncat - budgeted #196.
pub(in super::super::super) fn peel_php_java_js_depth_196_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("ftp://")
            || low.contains("ldap://")
            || low.contains("ldaps://")
            || low.contains("mongodb://")
            || low.contains("mongodb+srv://")
            || low.contains("mysql://")
            || low.contains("pgsql://");
        has_scheme
            && (low.contains("ftp_get")
                || low.contains("ftp_put")
                || low.contains("ftp_nb_")
                || low.contains("ftp_fget")
                || low.contains("ftp_fput")
                || low.contains("ftp_ssl_connect")
                || low.contains("ftp_connect")
                || low.contains("ssh2_connect")
                || low.contains("ssh2_scp_")
                || low.contains("ldap_connect")
                || low.contains("mysqli_connect")
                || low.contains("pg_connect")
                || low.contains("pg_pconnect")
                || low.contains("initialdircontext")
                || low.contains("initialldapcontext")
                || low.contains("dircontext")
                || low.contains("mongoclients")
                || low.contains("mongoclienturi")
                || low.contains("pscp")
                || low.contains("winscp")
                || low.contains(" scp")
                || low.contains("scp ")
                || low.contains("sftp")
                || low.contains("socat")
                || low.contains("ncat")
                || low.contains(" nc ")
                || low.contains("nc.exe"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_FTP_GET_PUT,
        &*re_cache::PHP_SSH2_CONNECT_SCP,
        &*re_cache::PHP_LDAP_CONNECT,
        &*re_cache::NATIVE_SCP_PSCP_WINSCP,
        &*re_cache::NATIVE_SOCAT_NCAT,
        &*re_cache::JAVA_JNDI_LDAP_CONNECT,
        &*re_cache::PHP_MYSQLI_CONNECT_HOST,
        &*re_cache::JAVA_MONGO_CLIENT_URI,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("ftp://")
                        || u.starts_with("ldap://")
                        || u.starts_with("ldaps://")
                        || u.starts_with("mongodb://")
                        || u.starts_with("mongodb+srv://")
                        || u.starts_with("mysql://")
                        || u.starts_with("pgsql://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}

/// PHP Predis/Redis/Solr/Memcached + Java Jedis/ES/Cassandra/Couchbase + redis-cli - budgeted #197.
pub(in super::super::super) fn peel_php_java_js_depth_197_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("redis://")
            || low.contains("rediss://")
            || low.contains("couchbase://")
            || low.contains("couchbases://")
            || low.contains("tcp://")
            || low.contains("udp://");
        has_scheme
            && (low.contains("predis")
                || low.contains("new redis")
                || low.contains("redis::connect")
                || low.contains("jedis")
                || low.contains("redisuri")
                || low.contains("lettuce")
                || low.contains("redisclient.create")
                || low.contains("resthighlevelclient")
                || low.contains("restclient.builder")
                || low.contains("elasticsearchclient")
                || low.contains("httphost")
                || low.contains("cqlsession")
                || low.contains("withcloudsecureconnectbundle")
                || low.contains("cluster.builder")
                || low.contains("solrclient")
                || low.contains("apache_solr")
                || low.contains("redis-cli")
                || low.contains("cluster.connect")
                || low.contains("memcached")
                || low.contains("memcache"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::PHP_PREDIS_REDIS,
        &*re_cache::JAVA_JEDIS_LETTUCE,
        &*re_cache::JAVA_ELASTICSEARCH_REST,
        &*re_cache::JAVA_CASSANDRA_CQL,
        &*re_cache::PHP_SOLR_CLIENT,
        &*re_cache::NATIVE_REDIS_CLI,
        &*re_cache::JAVA_COUCHBASE_CLUSTER,
        &*re_cache::PHP_MEMCACHED_SERVER,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| !u.is_empty());
            let Some(u) = raw else { continue };
            // Accept absolute URLs; promote bare host from Memcached only if it looks like FQDN with scheme
            if u.starts_with("http://")
                || u.starts_with("https://")
                || u.starts_with("redis://")
                || u.starts_with("rediss://")
                || u.starts_with("couchbase://")
                || u.starts_with("couchbases://")
                || u.starts_with("tcp://")
                || u.starts_with("udp://")
            {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Java S3/Minio/Neo4j/Influx/ClickHouse + PHP S3/OSS/COS + BlobService + aws s3 - budgeted #198.
pub(in super::super::super) fn peel_php_java_js_depth_198_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("bolt://")
            || low.contains("neo4j://")
            || low.contains("neo4j+s://")
            || low.contains("s3://")
            || low.contains("jdbc:clickhouse");
        has_scheme
            && (low.contains("amazons3")
                || low.contains("s3client")
                || low.contains("minioclient")
                || low.contains("s3presigner")
                || low.contains("s3client")
                || low.contains("aws\\s3")
                || low.contains("flysystem")
                || low.contains("graphdatabase.driver")
                || low.contains("sessionfactory.driver")
                || low.contains("influxdbclientfactory")
                || low.contains("influxdbfactory")
                || low.contains("ossclient")
                || low.contains("qcloud\\cos")
                || low.contains("qiniu\\storage")
                || low.contains("blobserviceclient")
                || low.contains("cloudblobclient")
                || low.contains("cloudstorageaccount")
                || low.contains("aws s3")
                || low.contains("clickhousedatasource")
                || low.contains("jdbc:clickhouse"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_S3_MINIO_CLIENT,
        &*re_cache::PHP_S3_AWS_CLIENT,
        &*re_cache::JAVA_NEO4J_BOLT,
        &*re_cache::JAVA_INFLUX_CLIENT,
        &*re_cache::PHP_OSS_COS_QINIU,
        &*re_cache::DOTNET_BLOB_SERVICE,
        &*re_cache::NATIVE_AWS_S3_CLI,
        &*re_cache::JAVA_CLICKHOUSE_JDBC,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| !u.is_empty());
            let Some(u) = raw else { continue };
            if u.starts_with("http://")
                || u.starts_with("https://")
                || u.starts_with("bolt://")
                || u.starts_with("neo4j://")
                || u.starts_with("neo4j+s://")
                || u.starts_with("neo4j+ssc://")
                || u.starts_with("s3://")
                || u.starts_with("jdbc:clickhouse://")
            {
                push_link(u, "server-injection", false, base, site_domain, links);
                n += 1;
            }
        }
    }
}

/// Java etcd/Nacos/Apollo/ZK/Spring Config/Consul + PHP Nacos + etcdctl + Worker templates - budgeted #199.
pub(in super::super::super) fn peel_php_java_js_depth_199_urls(
    html: &str,
    base: &Url,
    site_domain: &str,
    links: &mut Vec<ExtractedLink>,
) {
    let hit = crate::resource::with_ascii_lowercase(html, |low| {
        let has_scheme = low.contains("http://")
            || low.contains("https://")
            || low.contains("zk://")
            || low.contains("zookeeper://");
        has_scheme
            && (low.contains("jetcd")
                || (low.contains("client.builder") && low.contains("endpoints"))
                || low.contains("clientbuilder")
                || low.contains("nacosfactory")
                || low.contains("configservice")
                || low.contains("namingservice")
                || low.contains("nacosconfig")
                || low.contains("apollo.meta")
                || low.contains("setmetadomain")
                || low.contains("setmetaserverdomains")
                || low.contains("curatorframeworkfactory")
                || low.contains("new zookeeper")
                || low.contains("spring.cloud.config.uri")
                || low.contains("configclientproperties")
                || low.contains("etcdctl")
                || low.contains("nacosclient")
                || low.contains("alibaba\\nacos")
                || low.contains("consul.builder")
                || low.contains("consulclient")
                || low.contains("orbitz.consul"))
    });
    if !hit {
        return;
    }
    let mut n = 0usize;
    for re in [
        &*re_cache::JAVA_ETCD_CLIENT,
        &*re_cache::JAVA_NACOS_CONFIG,
        &*re_cache::JAVA_APOLLO_META,
        &*re_cache::JAVA_ZK_CURATOR,
        &*re_cache::JAVA_SPRING_CLOUD_CONFIG,
        &*re_cache::NATIVE_ETCDCTL,
        &*re_cache::PHP_NACOS_SDK,
        &*re_cache::JAVA_CONSUL_CLIENT,
    ] {
        for caps in re.captures_iter(html) {
            if n >= crate::resource::MAX_PEEL_MATCHES {
                return;
            }
            let raw = caps
                .iter()
                .skip(1)
                .flatten()
                .map(|m| m.as_str().trim())
                .find(|u| {
                    u.starts_with("http://")
                        || u.starts_with("https://")
                        || u.starts_with("zk://")
                        || u.starts_with("zookeeper://")
                });
            let Some(u) = raw else { continue };
            push_link(u, "server-injection", false, base, site_domain, links);
            n += 1;
        }
    }
}
