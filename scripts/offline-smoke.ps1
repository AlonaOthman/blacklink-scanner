#Requires -Version 7
# Resources & latency (GUI F1 / src/resource.rs): ~4FPS · ~500ms · ~3s · log 120/400 · mid-scan ~16 · progress ~8 · free evidence — platform quality default, not peel treadmill.
param(
  [string]$TargetDir = "target"
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not (Test-Path (Join-Path $root "Cargo.toml"))) { $root = (Get-Location).Path }
Set-Location $root

$env:CARGO_TARGET_DIR = Join-Path $root $TargetDir
$env:CARGO_BUILD_JOBS = "1"

$filters = @(
  "static_ir_composite_multi_carrier_depth",
  "aspnet_ir_composite_multi_carrier_depth",
  "jsp_ir_java_composite_multi_carrier_depth",
  "php_ir_composite_multi_carrier_depth",
  "multi_stack_depth_100_php_dot_java_url_js_timeout",
  "multi_stack_depth_101_node_go_dotnet_js_function",
  "multi_stack_depth_102_php_heredoc_dotnet_httpclient",
  "multi_stack_depth_103_php_java_js_url_carriers",
  "multi_stack_depth_104_php_guzzle_java_httpclient_js_wasm",
  "multi_stack_depth_105_php_httpful_java_webclient_js_ensure",
  "multi_stack_depth_106_php_symfony_unirest_java_retrofit_js_hints",
  "multi_stack_depth_107_php_buzz_java_openstream_js_activex",
  "multi_stack_depth_108_php_psr7_java_send_js_axios_gm",
  "multi_stack_depth_109_php_wphttp_java_huc_js_got_cache",
  "multi_stack_depth_110_php_httpreq2_java_restclient_js_location_react",
  "multi_stack_depth_111_php_dom_java_webtarget_js_location_hist",
  "multi_stack_depth_112_php_amp_java_uri_dotnet_meta_ext",
  "multi_stack_depth_113_php_file_java_fluent_dotnet_sw_msg",
  "multi_stack_depth_114_php_laravel_java_webclient_js_dom",
  "multi_stack_depth_115_php_laravel_java_httpclients_dotnet_tpl",
  "multi_stack_depth_116_php_wp_java_uri_dotnet_esm",
  "multi_stack_depth_118_php_wpsafe_java_exchange_dotnet_msg_runtime",
  "multi_stack_depth_119_php_curlmulti_java_reqentity_dotnet_factory_js",
  "multi_stack_depth_120_php_headers_java_mutate_dotnet_uri_js_loc",
  "multi_stack_depth_121_php_attach_java_newcall_dotnet_content_js",
  "multi_stack_depth_122_php_token_java_retrofit_dotnet_send_js",
  "multi_stack_depth_123_php_retry_java_restassured_dotnet_json_js",
  "multi_stack_depth_124_php_ua_java_baseuri_dotnet_json_js",
  "multi_stack_depth_125_php_before_java_restclient_dotnet_requri_js",
  "multi_stack_depth_126_php_when_java_uricomp_dotnet_uribuilder_js",
  "multi_stack_depth_127_php_header_java_webtest_dotnet_urikind_js",
  "multi_stack_depth_128_php_redir_java_rooturi_dotnet_trycreate_js",
  "multi_stack_depth_129_php_noverify_java_baseuri_dotnet_proxy_js",
  "multi_stack_depth_130_php_noredirect_java_classic_dotnet_upload_js",
  "multi_stack_depth_131_php_reshandler_java_uritemplate_dotnet_uploadfile_js",
  "multi_stack_depth_132_php_globalopts_java_httpurl_dotnet_openread_js",
  "multi_stack_depth_133_php_replaceopts_java_jsoup_dotnet_restexec_js",
  "multi_stack_depth_134_php_stuburl_java_unirest_dotnet_getjson_js",
  "multi_stack_depth_135_php_assert_java_unirestcfg_dotnet_patchjson_js",
  "multi_stack_depth_136_php_proxy_java_spawn_dotnet_flurl_js",
  "multi_stack_depth_137_php_dd_java_primary_dotnet_delete_js",
  "multi_stack_depth_138_php_opts_java_request_dotnet_flurl_js",
  "multi_stack_depth_139_php_sink_java_wccreate_dotnet_taskio_js",
  "multi_stack_depth_140_php_accept_java_client_dotnet_uploadvals_js",
  "multi_stack_depth_141_php_throw_java_newbuilder_dotnet_createhttp_js",
  "multi_stack_depth_142_php_pending_java_head_dotnet_uploadfile_js",
  "multi_stack_depth_143_php_fakeseq_java_patch_dotnet_withclient_js",
  "multi_stack_depth_144_php_defheaders_java_resteasy_dotnet_deletejson_js",
  "multi_stack_depth_145_php_send_java_uri_dotnet_uploadstring_js",
  "multi_stack_depth_146_php_acceptjson_java_newurl_dotnet_postasxml_js",
  "multi_stack_depth_147_php_asmultipart_java_basichttp_dotnet_putasxml_js",
  "multi_stack_depth_148_php_requestasync_java_feign_dotnet_formas_js",
  "multi_stack_depth_149_php_download_java_vertx_dotnet_refit_js",
  "multi_stack_depth_150_php_copy_wphttp_java_uri_dotnet_get_js_request",
  "multi_stack_depth_151_php_wpremote_java_referer_dotnet_headers_js_nav",
  "multi_stack_depth_152_php_curlref_java_header_dotnet_tryadd_js_setreq",
  "multi_stack_depth_153_php_httpheader_java_setadd_dotnet_default_js_append",
  "multi_stack_depth_154_php_img_java_imageio_dotnet_uri_js_imgsrc",
  "multi_stack_depth_155_php_imagick_java_commons_dotnet_magick_js_open",
  "multi_stack_depth_156_php_strhtml_java_createimg_dotnet_proc_js_worker",
  "multi_stack_depth_157_php_wpfopen_java_jsoup_dotnet_launch_js_loctpl",
  "multi_stack_depth_158_php_winhttp_java_fuel_native_urlmon_js_hist",
  "multi_stack_depth_159_php_msxml_java_desktop_native_cache_js_beacon",
  "multi_stack_depth_160_asp_createobj_java_intent_native_inet_js_cache",
  "multi_stack_depth_161_asp_ie_java_tabs_native_urlopen_js_ws",
  "multi_stack_depth_162_asp_wscript_java_urltext_native_shell_js_modal",
  "multi_stack_depth_163_py_web_req_java_engine_ps_start_js_rph",
  "multi_stack_depth_164_lolbas_webview_ps_invoke_js_share",
  "multi_stack_depth_165_curl_swift_tabs",
  "multi_stack_depth_166_rundll_swift_ktor_axios_tpl",
  "multi_stack_depth_167_msiexec_asweb_nsws_getasync_android_js_tpl",
  "multi_stack_depth_168_cmstp_navstr_cef_coil_king_proc",
  "multi_stack_depth_171_wmic_wb_ps_perl_ruby_go_ky",
  "multi_stack_depth_172_reqwest_java_shell_bits_nsurl_downloads",
  "multi_stack_depth_173_isahc_ion_ftp_iex_nsurl_cfhttp",
  "multi_stack_depth_174_minreq_desktop_xdg_psi_volley",
  "evidence_density_counts_tags_and_pages",
  "evidence_timeline_orders",
  "golden_extract_matrix_per_stack",
  "resource::"
)

$failed = 0
foreach ($f in $filters) {
  Write-Host "=== RUN $f ==="
  cargo test --lib --offline -j 1 $f -- --test-threads=1 --nocapture
  $code = $LASTEXITCODE
  # Windows process kill / cargo lock flake often surfaces as -1; retry up to twice.
  for ($attempt = 1; $attempt -le 2 -and $code -eq -1; $attempt++) {
    Write-Host "RETRY $f after abnormal exit -1 (attempt $attempt)"
    Start-Sleep -Seconds (2 * $attempt)
    cargo test --lib --offline -j 1 $f -- --test-threads=1 --nocapture
    $code = $LASTEXITCODE
  }
  if ($code -ne 0) {
    $failed++
    Write-Host "FAIL $f code=$code"
  } else {
    Write-Host "OK $f"
  }
}
Write-Host "=== SMOKE DONE failed=$failed ==="
exit $failed
