//! Multi-stack IR depth peel regex cache — modular segment (#2131).
//!
//! Split from monolithic `text_re_depth.rs` for file-size / maintainability.
//! Keyword-gated peels consume these `LazyLock`s. Defensive absolute-URL recovery only.
//! **No new patterns in this slice.**

use regex::Regex;
use std::sync::LazyLock;

/// Java Dubbo URL absolute leftover - #200.
pub static JAVA_DUBBO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:["\']((?:dubbo)://[^"\']{8,300})["\']|\b(?:ReferenceConfig|DubboBootstrap|ServiceConfig)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\'])"#).unwrap()
});

/// Java RocketMQ NameServer absolute URL leftover - #200.
pub static JAVA_ROCKETMQ_NS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DefaultMQProducer|DefaultMQPushConsumer|setNamesrvAddr)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java PulsarClient serviceUrl absolute - #200.
pub static JAVA_PULSAR_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bPulsarClient\.builder\b[\s\S]{0,120}?\.serviceUrl\s*\(\s*["\']((?:pulsar|pulsar\+ssl|https?)://[^"\']{8,300})["\']"#).unwrap()
});

/// Java ActiveMQConnectionFactory brokerURL absolute - #200.
pub static JAVA_ACTIVEMQ_BROKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ActiveMQConnectionFactory|brokerURL)\b[\s\S]{0,80}?["\']((?:tcp|ssl|nio|failover|https?)://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Kafka schema.registry.url absolute - #200.
pub static JAVA_KAFKA_SCHEMA_REGISTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)schema\.registry\.url\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})|(?is)["\']schema\.registry\.url["\']\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java ManagedChannelBuilder.forTarget absolute - #200.
pub static JAVA_GRPC_CHANNEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bManagedChannelBuilder\.forTarget\s*\(\s*["\']((?:https?|dns|unix)://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP AMQPStreamConnection absolute - #200.
pub static PHP_AMQP_STOMP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AMQPStreamConnection|AMQPSSLConnection)\b[\s\S]{0,160}?["\']((?:https?|amqp|amqps|tcp)://[^"\']{8,300})["\']"#).unwrap()
});

/// Java CachingConnectionFactory/RabbitTemplate amqp absolute - #200.
pub static JAVA_RABBIT_TEMPLATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CachingConnectionFactory|RabbitTemplate)\b[\s\S]{0,160}?["\']((?:amqp|amqps|https?)://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Seata server/registry absolute - #201.
pub static JAVA_SEATA_SERVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)seata\.server\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})|(?is)["\']seata\.server["\']\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Sentinel dashboard/transport absolute - #201.
pub static JAVA_SENTINEL_DASHBOARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Sentinel|csp\.sentinel|Dashboard\.|TransportConfig)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)csp\.sentinel\.dashboard\.server\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java SkyWalking collector/OAP absolute - #201.
pub static JAVA_SKYWALKING_OAP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)collector\.backend_service\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})|(?is)["\']collector\.backend_service["\']\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Zipkin reporter/endpoint absolute - #201.
pub static JAVA_ZIPKIN_ENDPOINT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)zipkin\.baseUrl\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})|(?is)\b(?:ZipkinSpanHandler|AsyncReporter|URLConnectionSender)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Jaeger endpoint/sampler absolute - #201.
pub static JAVA_JAEGER_ENDPOINT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Jaeger|JAEGER_ENDPOINT|Configuration\.SenderConfiguration)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)JAEGER_ENDPOINT\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java OpenTelemetry OTLP endpoint absolute - #201.
pub static JAVA_OTEL_ENDPOINT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OtlpHttpSpanExporter|OtlpGrpcSpanExporter|otlp\.endpoint|OTEL_EXPORTER_OTLP_ENDPOINT)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']|(?is)OTEL_EXPORTER_OTLP_ENDPOINT\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Pinpoint collector absolute - #201.
pub static JAVA_PINPOINT_COLLECTOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)profiler\.collector\.(?:ip|span\.ip)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})|(?is)\bPinpointClient\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP Elastic APM server URL absolute - #201.
pub static PHP_ELASTIC_APM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ElasticApm|elastic_apm|ELASTIC_APM_SERVER_URL)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']|(?is)ELASTIC_APM_SERVER_URL\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java XXL-JOB admin addresses absolute - #202.
pub static JAVA_XXL_JOB_ADMIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)xxl\.job\.admin\.addresses\s*[=:]\s*["\']?(https?://[^"\'\s,]{8,300})|(?is)["\']xxl\.job\.admin\.addresses["\']\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']|(?is)\bXxlJobSpringExecutor\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java ElasticJob/regCenter absolute - #202.
pub static JAVA_ELASTIC_JOB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ElasticJob|ZookeeperRegistryCenter|regCenter)\b[\s\S]{0,160}?["\']((?:https?|zookeeper)://[^"\']{8,300})["\']"#).unwrap()
});

/// Java PowerJob server address absolute - #202.
pub static JAVA_POWERJOB_SERVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)powerjob\.worker\.server-address\s*[=:]\s*["\']?(https?://[^"\'\s,]{8,300})|(?is)\bPowerJobWorker\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java ShardingSphere mode repository absolute - #202.
pub static JAVA_SHARDINGSPHERE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ShardingSphere|mode\.repository|ProxyContext)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)mode\.repository\.(?:props\.)?server-lists\s*[=:]\s*["\']?(https?://[^"\'\s,]{8,300})"#).unwrap()
});

/// Java Canal connector destination absolute - #202.
pub static JAVA_CANAL_CONNECTOR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CanalConnector|CanalConnectors|newSingleConnector)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java/DataX job reader/writer jdbc URL leftover - #202.
pub static JAVA_DATAX_JOB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DataX|JobContainer)\b[\s\S]{0,200}?["\']((?:jdbc:(?:mysql|postgresql|oracle)|https?)://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Flink rest/jobmanager absolute - #202.
pub static JAVA_FLINK_JOBMANAGER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)rest\.address\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})|(?is)\bRestClusterClient\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP crontab/schedule remote script absolute - #202.
pub static PHP_CRONTAB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:crontab|CronExpression|schedule\()\b[\s\S]{0,120}?(?:curl|wget|php|bash)[\s\S]{0,80}?(https?://[^\s"\'<>]{8,300})"#).unwrap()
});

/// Java Hutool HttpUtil/HttpRequest absolute - #203.
pub static JAVA_HUTOOL_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:HttpUtil\.(?:get|post|downloadFile|downloadString|createGet|createPost)|HttpRequest\.(?:get|post|put|delete))\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Forest @Get/@Post / Forest.get absolute - #203.
pub static JAVA_FOREST_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:@(?:Get|Post|Put|Delete|Head|Patch)\s*\(\s*["\'](https?://[^"\']{8,300})["\']|\bForest\.(?:get|post|put|delete)\s*\(\s*["\'](https?://[^"\']{8,300})["\'])"#).unwrap()
});

/// Java EasyExcel read absolute URL leftover - #203.
pub static JAVA_EASYEXCEL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bEasyExcel\.(?:read|write)\s*\(\s*(?:new\s+URL\s*\(\s*)?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Apache POI WorkbookFactory URL absolute - #203.
pub static JAVA_POI_WORKBOOK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\bWorkbookFactory\.create\s*\(\s*(?:new\s+URL\s*\(\s*)?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP Swoole Coroutine Http Client absolute - #203.
pub static PHP_SWOOLE_HTTP_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Swoole\\Coroutine\\Http\\Client|Co\\Http\\Client)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP Workerman Http\Client absolute - #203.
pub static PHP_WORKORMAN_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Workerman\\Http\\Client|Workerman\\Protocols\\Http)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java litongjava Resty absolute - #203.
pub static JAVA_RESTY_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?is)\bResty\.(?:get|post|put|delete|head)\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#,
    )
    .unwrap()
});

/// PHP Guzzle Pool/EachPromise absolute leftover - #203.
pub static PHP_GUZZLE_POOL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:GuzzleHttp\\Pool|Pool::batch|EachPromise)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java JustAuth AuthConfig/source absolute - #204.
pub static JAVA_JUSTAUTH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JustAuth|AuthRequest|AuthConfig)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Sa-Token SSO server absolute - #204.
pub static JAVA_SATOKEN_SSO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)sa-token\.sso\.(?:server-url|auth-url|push-url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})|(?is)["\']sa-token\.sso\.(?:server-url|auth-url)["\']\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Redisson singleServerConfig address absolute - #204.
pub static JAVA_REDISSON_ADDR: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Redisson|singleServerConfig|useSingleServer)\b[\s\S]{0,160}?["\']((?:redis|rediss|https?)://[^"\']{8,300})["\']|(?is)\.setAddress\s*\(\s*["\']((?:redis|rediss|https?)://[^"\']{8,300})["\']"#).unwrap()
});

/// Java WxJava WxMpService absolute API leftover - #204.
pub static JAVA_WXJAVA_MP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:WxMpService|WxMaService|WxPayService)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Alipay gatewayUrl absolute - #204.
pub static JAVA_ALIPAY_GATEWAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:gatewayUrl|alipay\.gateway|AlipayClient|DefaultAlipayClient)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']|(?is)gatewayUrl\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP EasyWeChat config absolute - #204.
pub static PHP_EASYWECHAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:EasyWeChat|OfficialAccount|MiniApp|Payment)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Druid statViewServlet allow/login absolute leftover - #204.
pub static JAVA_DRUID_STAT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DruidDataSource|StatViewServlet|druid\.stat)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP Socialite/Overtrue Socialite redirect absolute - #204.
pub static PHP_SOCIALITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Socialite|SocialiteManager|Laravel\\Socialite)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Knife4j/springdoc/swagger absolute leftover - #205.
pub static JAVA_KNIFE4J_SWAGGER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:knife4j|springdoc|swagger-ui|OpenAPI|GroupedOpenApi)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)springdoc\.swagger-ui\.(?:url|config-url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Spring Boot Actuator/Admin absolute - #205.
pub static JAVA_ACTUATOR_ADMIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SpringBootAdmin|management\.endpoints|actuator)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)spring\.boot\.admin\.client\.url\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Aliyun Dysmsapi endpoint absolute - #205.
pub static JAVA_ALIYUN_SMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DefaultAcsClient|IAcsClient|Dysmsapi)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://dysmsapi\.[^"\']{8,300})["\']"#).unwrap()
});

/// Java Tencent Cloud SMS endpoint absolute - #205.
pub static JAVA_TENCENT_SMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SmsClient|tencentcloudapi|sms\.tencentcloudapi)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://sms\.tencentcloudapi\.com[^"\']{0,80})["\']"#).unwrap()
});

/// PHP overtrue/easy-sms gateway absolute - #205.
pub static PHP_EASY_SMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:EasySms|Overtrue\\EasySms|easy-sms)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// DingTalk robot webhook absolute - #205 (IR notify leftover).
pub static JAVA_DINGTALK_WEBHOOK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:dingtalk|oapi\.dingtalk\.com|DingTalkClient)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://oapi\.dingtalk\.com/robot/send[^"\']{0,200})["\']"#).unwrap()
});

/// Feishu/Lark robot webhook absolute - #205.
pub static JAVA_FEISHU_WEBHOOK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:feishu|larksuite|open\.feishu\.cn|LarkClient)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://open\.feishu\.cn/open-apis/bot[^"\']{0,200})["\']"#).unwrap()
});

/// WeCom/企业微信 robot webhook absolute - #205.
pub static JAVA_WECOM_WEBHOOK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)(?:qyapi\.weixin\.qq\.com|WeCom|WxCpService)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://qyapi\.weixin\.qq\.com/cgi-bin/webhook[^"\']{0,200})["\']"#).unwrap()
});

/// Java JimuReport/UReport remote datasource/design absolute - #206.
pub static JAVA_JIMUREPORT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JimuReport|jmreport|UReport|UReport2|ureport\.file)\b[\s\S]{0,180}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:ureport\.fileStoreDir|jmreport\.cloud)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Magic-API base-url / remote resource absolute - #206.
pub static JAVA_MAGIC_API_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MagicAPI|magic-api|MagicConfiguration)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)magic-api\.(?:web|resource)\.(?:prefix|location)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java JeecgBoot domainURL / window._CONFIG absolute - #206.
pub static JAVA_JEECG_DOMAIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JeecgBoot|jeecg|domainURL|window\._CONFIG)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:domainURL|VUE_APP_API_BASE_URL|apiBaseUrl)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java/CN mobile push JPush/Getui/Umeng absolute leftover - #206.
pub static JAVA_JPUSH_PUSH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JPushClient|cn\.jpush|GetuiPush|GeTuiClient|UmengClient|api\.jpush\.cn|restapi\.getui\.com)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:api\.jpush\.cn|restapi\.getui\.com|msgapi\.umeng\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Java OnlyOffice/Collabora Document Server absolute - #206.
pub static JAVA_ONLYOFFICE_DS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OnlyOffice|DocumentServer|docs-api|CollaboraOnline|WOPISrc)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:documentServerUrl|onlyoffice\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP Yansongda Pay notify/return absolute - #206.
pub static PHP_YANSONGDA_PAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Yansongda\\Pay|Pay::config|yansongda)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:notify_url|return_url)\s*[=:>]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Flowable/Camunda BPM REST absolute - #206.
pub static JAVA_FLOWABLE_REST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Flowable|Camunda|ProcessEngine|RuntimeService)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:flowable\.rest|camunda\.bpm\.client)\.[a-zA-Z.-]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP CRMEB/ShopXO CN shop API base absolute - #206.
pub static PHP_CRMEB_API: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CRMEB|crmeb|ShopXO|shopxo)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:site_url|VUE_APP_BASE_API|api_url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP FastAdmin CDN/API absolute leftover - #207.
pub static PHP_FASTADMIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FastAdmin|fastadmin|__CDN__|__PUBLIC__|Config\.site)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:__CDN__|site\.cdnurl|cdnurl)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP CodeIgniter curl/HTTP absolute - #207.
pub static PHP_CODEIGNITER_CURL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CodeIgniter|CI_Controller|curl_setopt|curl_init)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)\b(?:base_url|site_url)\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP Phalcon HTTP client absolute - #207.
pub static PHP_PHALCON_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Phalcon\\Http|Phalcon\\Http\\Client|Phalcon\\Mvc)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java SOFABoot/SOFARPC absolute leftover - #207.
pub static JAVA_SOFA_RPC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SOFARPC|SofaRpc|SOFABoot|BoltClient|RpcClient)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)sofa\.rpc\.[a-zA-Z.-]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java RSocket setup/route absolute - #207.
pub static JAVA_RSOCKET_SETUP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RSocket|RSocketRequester|RSocketStrategies)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)spring\.rsocket\.[a-zA-Z.-]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Hasura GraphQL endpoint absolute - #207.
pub static JAVA_HASURA_GRAPHQL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Hasura|hasura|GRAPHQL_ENDPOINT|NEXT_PUBLIC_HASURA)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://[^"\']{0,200}/v1/graphql[^"\']{0,80})["\']"#).unwrap()
});

/// Supabase project URL absolute leftover - #207.
pub static JS_SUPABASE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:createClient|supabase|SUPABASE_URL|NEXT_PUBLIC_SUPABASE_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://[a-z0-9.-]+\.supabase\.(?:co|in)[^"\']{0,120})["\']"#).unwrap()
});

/// Firebase databaseURL/config absolute - #207.
pub static JS_FIREBASE_DB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:firebase|initializeApp|databaseURL|FIREBASE_CONFIG)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']|(?is)databaseURL\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP Dcat Admin CDN/API absolute leftover - #208.
pub static PHP_DCAT_ADMIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dcat\\Admin|DcatAdmin|dcat-admin|admin_asset)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:admin\.https|dcat\.cdn)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP Filament panel/asset absolute - #208.
pub static PHP_FILAMENT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Filament\\|/filament|FilamentAsset|filament)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)FILAMENT_[A-Z_]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP UEditor serverUrl/imageUrlPrefix absolute - #208 (common blacklink surface).
pub static PHP_UEDITOR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:UEDITOR_CONFIG|UEditor|ueditor\.config|serverUrl|imageUrlPrefix|catcherUrlPrefix)\b[\s\S]{0,200}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:serverUrl|imageUrlPrefix|catcherUrlPrefix)\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP KindEditor uploadJson/fileManagerJson absolute - #208.
pub static PHP_KINDEDITOR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:KindEditor|kindeditor|uploadJson|fileManagerJson)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:uploadJson|fileManagerJson)\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Micronaut HttpClient absolute - #208.
pub static JAVA_MICRONAUT_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Micronaut|HttpClient|@Client)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)micronaut\.http\.services\.[a-zA-Z0-9_.-]+\.url\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Quarkus RestClient absolute - #208.
pub static JAVA_QUARKUS_REST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Quarkus|@RegisterRestClient|RestClientBuilder|quarkus\.rest-client)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)quarkus\.rest-client\.[a-zA-Z0-9_.-]+\.url\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java KKFileView/online file preview absolute - #208.
pub static JAVA_KKFILEVIEW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:KKFileView|kkFileView|file-online-preview|FilePreview)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:base\.url|kk\.file\.view|file\.preview)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Jersey Client target absolute - #208.
pub static JAVA_JERSEY_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JerseyClient|ClientBuilder|javax\.ws\.rs\.client|jakarta\.ws\.rs\.client)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)\.target\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP CKEditor filebrowser/upload absolute - #209.
pub static PHP_CKEDITOR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CKEDITOR|CKEditor|ckeditor|filebrowserImageUploadUrl|filebrowserBrowseUrl)\b[\s\S]{0,180}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:filebrowserImageUploadUrl|filebrowserBrowseUrl|imageUploadUrl)\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// PHP TinyMCE images_upload_url absolute - #209.
pub static PHP_TINYMCE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:tinymce|TinyMCE|images_upload_url|external_plugins)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:images_upload_url|external_file_manager_path)\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Helidon WebClient absolute - #209.
pub static JAVA_HELIDON_WEBCLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Helidon|WebClient|io\.helidon)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)helidon\.(?:webclient|config)\.[a-zA-Z0-9_.-]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Dropwizard Jersey client absolute - #209.
pub static JAVA_DROPWIZARD_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dropwizard|io\.dropwizard|JerseyClientBuilder)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Java Apache CXF client address absolute - #209.
pub static JAVA_CXF_CLIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ApacheCxf|CXF|JaxWsProxyFactoryBean|WebClient\.create)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)cxf\.(?:client|path)\.[a-zA-Z0-9_.-]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java FastDFS/SeaweedFS tracker absolute - #209.
pub static JAVA_FASTDFS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FastDFS|fastdfs|SeaweedFS|seaweedfs|TrackerClient|FdfsClient)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:fdfs\.tracker|seaweed\.master)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Sentry DSN/ingest absolute leftover - #209.
pub static JS_SENTRY_DSN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Sentry\.init|dsn|SENTRY_DSN|@sentry)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)dsn\s*[=:]\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Stripe/PayPal checkout absolute leftover - #209.
pub static JS_STRIPE_PAYPAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Stripe\(|loadStripe|paypal\.Buttons|PayPalScriptProvider|STRIPE_PUBLISHABLE)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:js\.stripe\.com|www\.paypal\.com|www\.sandbox\.paypal\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Meilisearch/Typesense/Algolia host absolute - #210.
pub static JAVA_MEILISEARCH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Meilisearch|meilisearch|Typesense|typesense|Algolia|algoliasearch|MEILI_HOST|TYPESENSE_HOST)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:MEILI_HOST|TYPESENSE_HOST|ALGOLIA_APP)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Keycloak/Casdoor/Authing issuer absolute - #210.
pub static JAVA_KEYCLOAK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Keycloak|keycloak|Casdoor|casdoor|Authing|authServerUrl|issuer-uri)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:quarkus\.oidc\.auth-server-url|spring\.security\.oauth2\.resourceserver\.jwt\.issuer-uri)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Apache APISIX/Traefik/Kong admin absolute - #210.
pub static JAVA_APISIX_GATEWAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:APISIX|apisix|Traefik|traefik|KongAdmin|kong\.admin)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:apisix\.admin|traefik\.api|kong\.admin_listen)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Prometheus/Grafana/Alertmanager absolute - #210.
pub static JAVA_PROMETHEUS_GRAFANA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Prometheus|prometheus|Grafana|grafana|Alertmanager|alertmanager)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:prometheus\.url|grafana\.url|alertmanager\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// RabbitMQ AMQP/management absolute - #210.
pub static JAVA_RABBITMQ_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RabbitMQ|rabbitmq|CachingConnectionFactory|spring\.rabbitmq)\b[\s\S]{0,160}?["\']((?:https?|amqps?)://[^"\']{8,300})["\']|(?is)spring\.rabbitmq\.(?:host|addresses|url)\s*[=:]\s*["\']?((?:https?|amqps?)://[^"\'\s]{8,300}|[a-zA-Z0-9.-]{4,200})"#).unwrap()
});

/// Socket.IO/SockJS client absolute - #210.
pub static JS_SOCKETIO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:io\s*\(|socket\.io|SockJS|new\s+SockJS)\b[\s\S]{0,80}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:SOCKET_URL|VITE_SOCKET_URL|REACT_APP_SOCKET_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// CN map SDK Baidu/AMap/Tencent absolute - #210.
pub static JS_MAP_SDK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:BMap|AMap|qq\.maps|TMap|baidu\.map|amap\.com|map\.qq\.com)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:api\.map\.baidu\.com|webapi\.amap\.com|map\.qq\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Matomo/Umami/Baidu tongji absolute - #210.
pub static JS_MATOMO_ANALYTICS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:matomo|paq\.push|_hmt|hm\.baidu\.com|umami\.track|plausible)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:hm\.baidu\.com|cdn\.jsdelivr\.net/npm/umat?mi|plausible\.io)[^"\']{0,200})["\']"#).unwrap()
});

/// Jenkins/GitLab CI webhook absolute - #211.
pub static JAVA_JENKINS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Jenkins|jenkins|GitLab|gitlab|JENKINS_URL|CI_SERVER_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:JENKINS_URL|CI_SERVER_URL|GITLAB_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Harbor/Nexus/Artifactory registry absolute - #211.
pub static JAVA_HARBOR_NEXUS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Harbor|harbor|Nexus|nexus|Artifactory|artifactory)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:harbor\.url|nexus\.url|artifactory\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// HashiCorp Vault address absolute - #211.
pub static JAVA_VAULT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Vault|vault|VAULT_ADDR|spring\.cloud\.vault)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:VAULT_ADDR|spring\.cloud\.vault\.uri)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Twilio/SendGrid/Mailgun absolute - #211.
pub static JAVA_TWILIO_SENDGRID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Twilio|twilio|SendGrid|sendgrid|Mailgun|mailgun|Postmark)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:api\.twilio\.com|api\.sendgrid\.com|api\.mailgun\.net)[^"\']{0,200})["\']"#).unwrap()
});

/// OpenAI/Ollama/Dify API base absolute - #211.
pub static JAVA_OPENAI_OLLAMA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenAI|openai|Ollama|ollama|Dify|dify|OPENAI_BASE_URL|OLLAMA_HOST)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:OPENAI_BASE_URL|OLLAMA_HOST|DIFY_API_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP Symfony HttpClient absolute - #211.
pub static PHP_SYMFONY_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Symfony\\Component\\HttpClient|HttpClient::create|scoping_client)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// Hibernate/JPA JDBC URL absolute leftover - #211.
pub static JAVA_HIBERNATE_JDBC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:hibernate\.connection\.url|spring\.datasource\.url|javax\.persistence|jakarta\.persistence)\b[\s\S]{0,120}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:hibernate\.connection\.url|spring\.datasource\.url)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// Google Analytics/GTM/Baidu tongji absolute - #211.
pub static JS_GA_GTM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:gtag\(|googletagmanager|GA_MEASUREMENT_ID|google-analytics|_hmt\.push)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:www\.googletagmanager\.com|www\.google-analytics\.com|hm\.baidu\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Java RuoYi/RuoYi-Vue admin absolute leftover - #212.
pub static JAVA_RUOYI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RuoYi|ruoyi|ruoyi-vue|VUE_APP_BASE_API|admin-api)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:VUE_APP_BASE_API|ruoyi\.profile)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Java Shiro/Pac4j callback/login absolute - #212.
pub static JAVA_SHIRO_PAC4J: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ShiroFilterFactoryBean|pac4j|CasClient|callbackUrl|loginUrl)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:shiro\.loginUrl|pac4j\.callbackUrl)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// OpenSearch/Elasticsearch REST absolute - #212.
pub static JAVA_OPENSEARCH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenSearch|opensearch|RestHighLevelClient|ElasticsearchClient)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:opensearch\.uris|spring\.elasticsearch\.uris)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Apache Doris/StarRocks FE HTTP absolute - #212.
pub static JAVA_DORIS_STARROCKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Doris|StarRocks|starrocks|ApacheDoris|StreamLoad)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:doris\.fe|starrocks\.fe)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// EMQX/HiveMQ/Mosquitto MQTT over WS/HTTP absolute - #212.
pub static JAVA_MQTT_EMQX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:EMQX|emqx|HiveMQ|Mosquitto|MqttClient|mqtt\.broker)\b[\s\S]{0,160}?["\']((?:https?|wss?|mqtts?)://[^"\']{8,300})["\']|(?is)(?:mqtt\.broker|emqx\.dashboard)\s*[=:]\s*["\']?((?:https?|wss?|mqtts?)://[^"\'\s]{8,300})"#).unwrap()
});

/// Milvus/Weaviate/Qdrant vector DB absolute - #212.
pub static JAVA_VECTOR_DB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Milvus|Weaviate|Qdrant|Pinecone|Chroma|milvus|weaviate|qdrant)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:milvus\.uri|weaviate\.url|qdrant\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP/JS Strapi/Directus headless CMS absolute - #212.
pub static PHP_STRAPI_DIRECTUS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Strapi|strapi|Directus|directus|STRAPI_URL|DIRECTUS_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:STRAPI_URL|DIRECTUS_URL|PUBLIC_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Appsmith/Retool/Tooljet low-code absolute - #212.
pub static JAVA_APPSMITH_RETOOL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Appsmith|appsmith|Retool|retool|Tooljet|tooljet)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:APPSMITH_BASE_URL|RETOOL_HOST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Portainer/Rancher/Kubesphere console absolute - #213.
pub static JAVA_PORTAINER_RANCHER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Portainer|portainer|Rancher|rancher|Kubesphere|kubesphere)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:portainer\.url|rancher\.server)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// SonarQube/Trivy scanner absolute - #213.
pub static JAVA_SONARQUBE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SonarQube|sonarqube|sonar\.host\.url|Trivy|trivy)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:sonar\.host\.url|SONAR_HOST_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// WeChatPay/UnionPay/Payjs absolute - #213.
pub static JAVA_WECHATPAY_UNION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:WxPay|WeChatPay|UnionPay|Payjs|pay\.weixin|unionpay)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:api\.mch\.weixin\.qq\.com|gateway\.95516\.com|payjs\.cn)[^"\']{0,200})["\']"#).unwrap()
});

/// TDengine/IoTDB/Timescale absolute - #213.
pub static JAVA_TDENGINE_IOTDB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TDengine|tdengine|IoTDB|iotdb|TimescaleDB|timescaledb)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:tdengine\.url|iotdb\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// frp/nps/gost tunnel dashboard absolute - #213 (IR leftover).
pub static JAVA_FRP_NPS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:frp|frps|frpc|nps|npc|gost)\b[\s\S]{0,120}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:frp\.dashboard|nps\.web)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Ghost/Hexo/Hugo static CMS absolute - #213.
pub static PHP_GHOST_HEXO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Ghost|ghost\.url|hexo|hugo|VitePress|vitepress)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:url:\s*["\'](https?://[^"\']{8,300})["\']|GHOST_URL\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300}))"#).unwrap()
});

/// Hazelcast/Ignite cluster absolute - #213.
pub static JAVA_HAZELCAST_IGNITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Hazelcast|hazelcast|Ignite|apache\.ignite)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:hazelcast\.network|ignite\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Langfuse/LiteLLM/vLLM observability absolute - #213.
pub static JS_LANGFUSE_LITELLM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Langfuse|langfuse|LiteLLM|litellm|vLLM|LocalAI)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:LANGFUSE_HOST|LITELLM_BASE_URL|VLLM_BASE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// SnailJob/Quartz remote job absolute - #214.
pub static JAVA_SNAILJOB_QUARTZ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SnailJob|snail-job|Quartz|SchedulerFactoryBean|JobDetail)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:snail-job\.server|quartz\.jobStore)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// MyBatis-Plus/DynamicDatasource absolute - #214.
pub static JAVA_MYBATISPLUS_DYNAMIC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MybatisPlus|mybatis-plus|DynamicDataSource|dynamic-datasource|@DS)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)spring\.datasource\.dynamic\.datasource\.[a-zA-Z0-9_-]+\.url\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// DolphinScheduler/Airflow/SeaTunnel absolute - #214.
pub static JAVA_DOLPHIN_AIRFLOW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DolphinScheduler|dolphinscheduler|Airflow|airflow|SeaTunnel|seatunnel)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:ds\.api|airflow\.base|seatunnel\.web)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// DataEase/Metabase/Superset/FineReport BI absolute - #214.
pub static JAVA_DATAEASE_METABASE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DataEase|dataease|Metabase|metabase|Superset|superset|FineReport|finereport)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:dataease\.url|metabase\.site|superset\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// MaxKey/Authentik/Logto/Zitadel SSO absolute - #214.
pub static JAVA_MAXKEY_AUTHENTIK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MaxKey|maxkey|Authentik|authentik|Logto|logto|Zitadel|zitadel|Authelia)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:maxkey\.server|authentik\.url|logto\.endpoint)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Upyun/Baidu BOS/QingStor object storage absolute - #214.
pub static JAVA_UPYUN_BOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Upyun|upyun|BaiduBOS|bos\.bj\.bcebos|QingStor|qingstor|Wasabi|R2)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:v0\.api\.upyun\.com|[a-z0-9.-]+\.bcebos\.com|[a-z0-9.-]+\.qingstor\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Contentful/Sanity headless CMS absolute - #214.
pub static JS_CONTENTFUL_SANITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Contentful|contentful|Sanity|sanity|CONTENTFUL_SPACE|SANITY_PROJECT)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:cdn\.contentful\.com|api\.sanity\.io)[^"\']{0,200})["\']"#).unwrap()
});

/// NocoBase low-code API absolute - #214.
pub static JAVA_NOCOBASE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NocoBase|nocobase|API_BASE_URL|NOCOBASE_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:NOCOBASE_URL|API_BASE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Spark/Iceberg/Hudi/Paimon catalog absolute - #215.
pub static JAVA_SPARK_ICEBERG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SparkSession|Iceberg|Hudi|Paimon|spark\.sql)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:spark\.sql\.catalog|iceberg\.catalog)\.[a-zA-Z0-9_.-]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// NSQ/NATS/Beanstalkd message absolute - #215.
pub static JAVA_NSQ_NATS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NSQ|nsqd|NATS|nats\.io|Beanstalkd|Gearman)\b[\s\S]{0,160}?["\']((?:https?|nats)://[^"\']{8,300})["\']|(?is)(?:nsqlookupd|nats\.url|beanstalk\.host)\s*[=:]\s*["\']?((?:https?|nats)://[^"\'\s]{8,300})"#).unwrap()
});

/// WireGuard/Tailscale control plane absolute - #215.
pub static JAVA_WIREGUARD_TAILSCALE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:WireGuard|wireguard|Tailscale|tailscale|ControlURL|DERPMap)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:tailscale\.control|wg\.endpoint)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Jira/Confluence/YouTrack absolute - #215.
pub static JAVA_JIRA_CONFLUENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Jira|jira|Confluence|confluence|YouTrack|youtrack)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:jira\.url|confluence\.url|youtrack\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// NewRelic/AppDynamics APM absolute - #215.
pub static JAVA_NEWRELIC_APPDYNAMICS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NewRelic|newrelic|AppDynamics|appdynamics|controller\.saas)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:newrelic\.host|appdynamics\.controller)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// ArangoDB/OrientDB/JanusGraph absolute - #215.
pub static JAVA_ARANGO_ORIENT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ArangoDB|arangodb|OrientDB|orientdb|JanusGraph|janusgraph)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:arangodb\.url|orientdb\.url|janusgraph\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Outline/Notion wiki absolute leftover - #215.
pub static PHP_OUTLINE_NOTION: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Outline|outline\.wiki|Notion|notion\.so)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:OUTLINE_URL|NOTION_API)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Feishu Bitable/WPS/DingTalk Doc absolute - #215.
pub static JAVA_FEISHU_BITABLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Bitable|bitable|WPS|wps\.cn|DingTalkDoc|docs\.dingtalk)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:open\.feishu\.cn|www\.kdocs\.cn|alidocs\.dingtalk\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Prefect/Dagster/Airbyte orchestration absolute - #216.
pub static JAVA_PREFET_DAGSTER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Prefect|prefect|Dagster|dagster|Airbyte|airbyte)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:PREFECT_API_URL|DAGSTER_HOME|AIRBYTE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Redash/Superset/DataEase BI absolute complement - #216.
pub static JAVA_REDASH_SUPERSET: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Redash|redash|ApacheSuperset|REDASH_HOST)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:REDASH_HOST|SUPERSET_WEBSERVER)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Ory Hydra/Kratos/Oathkeeper absolute - #216.
pub static JAVA_HYDRA_ORY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Ory|ory\.hydra|Kratos|kratos|Oathkeeper|oathkeeper|HydraAdmin)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:hydra\.admin|kratos\.public|oathkeeper\.api)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Clair/Anchore/Trivy registry scan absolute - #216.
pub static JAVA_CLAIR_ANCHORE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Clair|clair|Anchore|anchore|Grype|grype)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:clair\.url|anchore\.url|grype\.db)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// CoAP/LwM2M IoT endpoint absolute - #216.
pub static JAVA_COAP_LWM2M: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CoAP|coap|LwM2M|lwm2m|Californium)\b[\s\S]{0,160}?["\']((?:https?|coaps?)://[^"\']{8,300})["\']|(?is)(?:coap\.server|lwm2m\.server)\s*[=:]\s*["\']?((?:https?|coaps?)://[^"\'\s]{8,300})"#).unwrap()
});

/// Cloudflare R2/Wasabi/Backblaze B2 absolute - #216.
pub static JAVA_R2_WASABI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:R2|Wasabi|wasabi|Backblaze|b2\.|r2\.cloudflarestorage)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:[a-z0-9.-]+\.r2\.cloudflarestorage\.com|s3\.[a-z0-9.-]+\.wasabisys\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Linear/Asana/ClickUp project absolute - #216.
pub static PHP_LINEAR_ASANA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Linear|linear\.app|Asana|asana|ClickUp|clickup)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:LINEAR_API|ASANA_API|CLICKUP_API)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Caffeine/Ehcache remote config absolute - #216.
pub static JAVA_CAFFEINE_EHCACHE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Caffeine|caffeine|Ehcache|ehcache|CacheManager)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:ehcache\.config|caffeine\.spec)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Flink CDC/SeaTunnel connector absolute - #217.
pub static JAVA_FLINK_CDC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FlinkCDC|flink-cdc|MySqlSource|SeaTunnel|seatunnel)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:flink\.cdc|seatunnel\.source)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// jOOQ/MyBatis mapper remote absolute - #217.
pub static JAVA_JOOQ_MYBATIS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DSLContext|org\.jooq|SqlSessionFactory|mybatis\.mapper)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:jooq\.url|mybatis\.configuration)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// Spring Authorization Server / OAuth2 issuer absolute - #217.
pub static JAVA_SPRING_OAUTH2: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:AuthorizationServer|spring\.security\.oauth2|issuer-uri|OidcClientInitiated)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:spring\.security\.oauth2\.(?:authorizationserver|resourceserver|client)\.[a-zA-Z0-9_.-]+)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// OpenResty/Caddy reverse-proxy absolute - #217.
pub static JAVA_OPENRESTY_CADDY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenResty|openresty|Caddy|caddy|reverse_proxy)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:proxy_pass|reverse_proxy)\s+["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Activiti BPM REST absolute - #217.
pub static JAVA_ACTIVITI_BPM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Activiti|activiti|ProcessEngineConfiguration|RuntimeService)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)activiti\.(?:rest|engine)\.[a-zA-Z.-]+\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PHP Yii2 HttpClient absolute - #217.
pub static PHP_YII_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:yii\\httpclient|yii\\http|HttpClient|Client::class)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)->(?:get|post|put|delete)\s*\(\s*["\'](https?://[^"\']{8,300})["\']"#).unwrap()
});

/// HikariCP JDBC absolute leftover - #217.
pub static JAVA_HIKARICP_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:HikariDataSource|HikariConfig|jdbcUrl|spring\.datasource\.hikari)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:jdbcUrl|spring\.datasource\.url)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// Plausible/Umami analytics absolute - #217.
pub static JS_PLAUSIBLE_UMAMI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:plausible|umami|data-website-id|analytics\.js)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:plausible\.io|umami\.is|cloud\.umami\.is)[^"\']{0,200})["\']"#).unwrap()
});

/// Pinecone/Chroma vector absolute - #218.
pub static JAVA_PINECONE_CHROMA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pinecone|pinecone|Chroma|chromadb|CHROMA_HOST)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:PINECONE_HOST|CHROMA_HOST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// LangChain/LlamaIndex base absolute - #218.
pub static JAVA_LANGCHAIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:LangChain|langchain|LlamaIndex|llamaindex|OpenAIEmbeddings)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:LANGCHAIN_ENDPOINT|LLAMA_INDEX_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Nexus IQ/Sonatype absolute - #218.
pub static JAVA_NEXUS_IQ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NexusIQ|sonatype|clm\.server|IQ_SERVER)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:iq\.server|sonatype\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Gitea/Coding/CNB git absolute - #218.
pub static JAVA_GITEA_CODING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Gitea|gitea|Coding\.net|coding\.net|CNB|gitee\.com)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:GITEA_URL|CODING_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Grafana Loki/Tempo absolute - #218.
pub static JAVA_LOKI_TEMPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Loki|grafana\.loki|Tempo|grafana\.tempo)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:loki\.url|tempo\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// WordPress REST/API absolute leftover - #218.
pub static PHP_WORDPRESS_REST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:wp-json|rest_url|WP_HOME|WP_SITEURL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:WP_HOME|WP_SITEURL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// ShardingSphere proxy absolute - #218.
pub static JAVA_SHARDINGSPHERE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ShardingSphere|shardingsphere|ShardingSphereProxy)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:shardingsphere\.proxy|rules\.sharding)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// Hotjar/Mixpanel/Amplitude analytics absolute - #218.
pub static JS_HOTJAR_MIXPANEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:hotjar|mixpanel|amplitude|hj\(|mixpanel\.init)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://(?:static\.hotjar\.com|cdn\.mxpnl\.com|cdn\.amplitude\.com)[^"\']{0,200})["\']"#).unwrap()
});

/// Apache Pulsar admin absolute complement - #219.
pub static JAVA_PULSAR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PulsarClient|pulsar\.service|PulsarAdmin)\b[\s\S]{0,160}?["\']((?:https?|pulsar)://[^"\']{8,300})["\']|(?is)(?:pulsar\.serviceUrl|pulsar\.adminUrl)\s*[=:]\s*["\']?((?:https?|pulsar)://[^"\'\s]{8,300})"#).unwrap()
});

/// ClickHouse HTTP absolute complement - #219.
pub static JAVA_CLICKHOUSE_HTTP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ClickHouse|clickhouse|ClickHouseDataSource)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:clickhouse\.url|CLICKHOUSE_HOST)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// Neo4j bolt/http absolute - #219.
pub static JAVA_NEO4J_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Neo4j|neo4j|GraphDatabase|bolt://)\b[\s\S]{0,160}?["\']((?:https?|bolt)://[^"\']{8,300})["\']|(?is)(?:neo4j\.uri|spring\.neo4j\.uri)\s*[=:]\s*["\']?((?:https?|bolt)://[^"\'\s]{8,300})"#).unwrap()
});

/// InfluxDB absolute - #219.
pub static JAVA_INFLUX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:InfluxDB|influxdb|InfluxDBClient)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:influx\.url|INFLUX_HOST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// ThinkPHP view/template remote absolute - #219.
pub static PHP_THINKPHP_TEMPLATE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:think\\view|View::fetch|template_url|view_path)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:template_url|view_path)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// XXL-JOB admin complement absolute - #219.
pub static JAVA_XXL_ADMIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:XxlJobSpringExecutor|xxl\.job\.admin|XxlJobConfig)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)xxl\.job\.admin\.addresses\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Segment analytics.js absolute - #219.
pub static JS_SEGMENT_ANALYTICS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:analytics\.load|cdn\.segment\.com|SEGMENT_WRITE_KEY)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)["\'](https?://cdn\.segment\.com[^"\']{0,200})["\']"#).unwrap()
});

/// BaoTa/BT/1Panel panel absolute leftover - #220 (common CN IR surface).
pub static JAVA_BAOTA_1PANEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:BaoTa|baota|BT-Panel|bt\.cn|1Panel|1panel|aaPanel)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:panel\.url|BT_PANEL|ONE_PANEL_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// phpMyAdmin/Adminer absolute leftover - #220.
pub static PHP_PHPMYADMIN_ADMINER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:phpMyAdmin|phpmyadmin|Adminer|adminer\.php|pma_absolute_uri)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:\$cfg\[[\'"]PmaAbsoluteUri[\'"]\]|PMA_ABSOLUTE_URI)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Kafka UI/AKHQ/Kafdrop/CMAK console absolute - #220.
pub static JAVA_KAFKA_UI_AKHQ: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:KafkaUI|kafka-ui|AKHQ|akhq|Kafdrop|kafdrop|CMAK|cmak)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:kafka-ui\.url|akhq\.server|kafdrop\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Debezium/Maxwell CDC absolute - #220.
pub static JAVA_DEBEZIUM_MAXWELL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Debezium|debezium|Maxwell|maxwell|database\.history)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:debezium\.source|maxwell\.producer)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// TiDB/OceanBase/PolarDB absolute - #220.
pub static JAVA_TIDB_OCEANBASE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TiDB|tidb|OceanBase|oceanbase|PolarDB|polardb)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:tidb\.url|oceanbase\.url|polardb\.endpoint)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// NebulaGraph/HugeGraph absolute - #220.
pub static JAVA_NEBULA_HUGEGRAPH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NebulaGraph|nebula|HugeGraph|hugegraph|GraphSpace)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:nebula\.meta|hugegraph\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// JuiceFS/Alluxio/CubeFS absolute - #220.
pub static JAVA_JUICEFS_ALLUXIO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JuiceFS|juicefs|Alluxio|alluxio|CubeFS|cubefs)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:juicefs\.meta|alluxio\.master|cubefs\.master)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Zabbix/Nightingale/OpenFalcon absolute - #220.
pub static JAVA_ZABBIX_NIGHTINGALE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Zabbix|zabbix|Nightingale|nightingale|OpenFalcon|open-falcon)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:zabbix\.url|n9e\.api|falcon\.api)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Trino/Presto coordinator absolute - #221.
pub static JAVA_TRINO_PRESTO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Trino|trino|Presto|presto|trino\.jdbc|presto\.jdbc)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:trino\.url|presto\.url)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// Dameng/Kingbase/GBase/GaussDB absolute - #221.
pub static JAVA_DAMENG_KINGBASE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dameng|dm\.jdbc|Kingbase|kingbase|GBase|gbase|GaussDB|gaussdb)\b[\s\S]{0,160}?["\']((?:https?|jdbc):[^"\']{8,300})["\']|(?is)(?:dm\.url|kingbase\.url|gbase\.url|gaussdb\.url)\s*[=:]\s*["\']?((?:https?|jdbc):[^"\'\s]{8,300})"#).unwrap()
});

/// CloudBeaver/DBeaver web absolute - #221.
pub static JAVA_CLOUDBEAVER_DBEAVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CloudBeaver|cloudbeaver|DBeaver|dbeaver)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:cloudbeaver\.url|dbeaver\.web)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// RocketMQ Console/Dashboard absolute - #221.
pub static JAVA_ROCKETMQ_CONSOLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RocketMQConsole|rocketmq-console|rocketmq\.console|RocketMQDashboard)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:rocketmq\.console|console\.addr)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// VictoriaMetrics/Thanos/Mimir absolute - #221.
pub static JAVA_VICTORIAMETRICS_THANOS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:VictoriaMetrics|victoriametrics|Thanos|thanos|Mimir|mimir)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:vm\.url|thanos\.query|mimir\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Longhorn/Rook/Ceph storage absolute - #221.
pub static JAVA_LONGHORN_ROOK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Longhorn|longhorn|Rook|rook-ceph|Ceph|ceph)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:longhorn\.ui|rook\.ceph|ceph\.dashboard)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Coolify/CapRover PaaS absolute - #221.
pub static JAVA_COOLIFY_CAPROVER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Coolify|coolify|CapRover|caprover)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:COOLIFY_URL|CAPROVER_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Vercel/Netlify/Fly.io deploy absolute - #221.
pub static JS_VERCEL_NETLIFY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Vercel|vercel|Netlify|netlify|Fly\.io|fly\.io|Railway)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:VERCEL_URL|NETLIFY_URL|FLY_API)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Redpanda Console absolute - #222.
pub static JAVA_REDPANDA_CONSOLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Redpanda|redpanda|RedpandaConsole|redpanda\.console)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:redpanda\.console|REDPANDA_CONSOLE)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Cilium/Calico/Flannel CNI absolute - #222.
pub static JAVA_CILIUM_CALICO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Cilium|cilium|Calico|projectcalico|Flannel|flannel|MetalLB)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:cilium\.hubble|calico\.typha|metallb\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Pyroscope/Parca continuous profiling absolute - #222.
pub static JAVA_PYROSCOPE_PARCA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Pyroscope|pyroscope|Parca|parca)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:pyroscope\.server|parca\.url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// GlitchTip/self-hosted Sentry absolute - #222.
pub static JAVA_GLITCHTIP_SENTRY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:GlitchTip|glitchtip|SENTRY_URL|SENTRY_FRONTEND)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:GLITCHTIP_URL|SENTRY_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Neon/Turso/PlanetScale serverless DB absolute - #222.
pub static JAVA_NEON_TURSO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Neon|neon\.tech|Turso|turso|PlanetScale|planetscale)\b[\s\S]{0,160}?["\']((?:https?|libsql)://[^"\']{8,300})["\']|(?is)(?:DATABASE_URL|NEON_URL|TURSO_URL|PLANETSCALE_URL)\s*[=:]\s*["\']?((?:https?|libsql|mysql)://[^"\'\s]{8,300})"#).unwrap()
});

/// Dgraph/Fauna graph absolute - #222.
pub static JAVA_DGRAPH_FAUNA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dgraph|dgraph|Fauna|fauna|FAUNADB)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:dgraph\.alpha|FAUNA_ENDPOINT)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Canal/DataX/Maxwell complement absolute - #222.
pub static JAVA_CANAL_DATAX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Canal|canal\.adapter|DataX|datax|Maxwell)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:canal\.admin|datax\.job|maxwell\.bootstrap)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Flink SQL Gateway absolute - #222.
pub static JAVA_FLINK_SQL_GATEWAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SqlGateway|flink\.sql|SQLClient|FlinkSQL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:sql-gateway\.endpoint|flink\.sql\.gateway)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Typecho/DedeCMS/PHPCMS CN CMS absolute - #223.
pub static PHP_TYPECHO_DEDECMS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Typecho|typecho|DedeCMS|dedecms|PHPCMS|phpcms|EmpireCMS|empirecms)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:TYPECHO_SITEURL|DEDE_URL|PHPCMS_PATH)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// NocoDB/Baserow low-code absolute - #223.
pub static JAVA_NOCODB_BASEROW: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NocoDB|nocodb|Baserow|baserow|NOCODB_URL|BASEROW_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:NOCODB_URL|BASEROW_PUBLIC_URL|NC_PUBLIC_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Temporal/Cadence workflow absolute - #223.
pub static JAVA_TEMPORAL_CADENCE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Temporal|temporal\.io|Cadence|cadenceworkflow|TEMPORAL_ADDRESS)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:TEMPORAL_ADDRESS|TEMPORAL_HOST|CADENCE_FRONTEND)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// OpenMetadata/DataHub catalog absolute - #223.
pub static JAVA_OPENMETADATA_DATAHUB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenMetadata|openmetadata|DataHub|datahub|acryl\.datahub)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:OPENMETADATA_HOST|DATAHUB_GMS_URL|DATAHUB_SERVER)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// SigNoz/Uptrace observability absolute - #223.
pub static JAVA_SIGNOZ_UPTRACE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SigNoz|signoz|Uptrace|uptrace|SIGNOZ_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:SIGNOZ_URL|UPTRACE_DSN|OTEL_EXPORTER_OTLP_ENDPOINT)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Valkey/Dragonfly/KeyDB cache absolute - #223.
pub static JAVA_VALKEY_DRAGONFLY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Valkey|valkey|Dragonfly|dragonflydb|KeyDB|keydb)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:VALKEY_URL|DRAGONFLY_URL|KEYDB_URL|REDIS_URL)\s*[=:]\s*["\']?((?:https?|redis|rediss)://[^"\'\s]{8,300})"#).unwrap()
});

/// n8n/Windmill/Activepieces automation absolute - #223.
pub static JAVA_N8N_WINDMILL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:n8n|N8N_HOST|Windmill|windmill|Activepieces|activepieces)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:N8N_HOST|N8N_EDITOR_BASE_URL|WINDMILL_BASE_URL|ACTIVEPIECES_API_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// BetterStack/Checkly uptime absolute - #223.
pub static JAVA_BETTERSTACK_CHECKLY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:BetterStack|betterstack|BetterUptime|Checkly|checkly|CHECKLY_API)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:BETTERSTACK_URL|BETTER_UPTIME_URL|CHECKLY_API_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Discuz/PHPWind/ThinkCMF CN forum CMS absolute - #224.
pub static PHP_DISCUZ_PHPWIND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Discuz|discuz|PHPWind|phpwind|ThinkCMF|thinkcmf|PbootCMS|pbootcms|EyouCMS|eyoucms)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:DISCUZ_URL|PHPWIND_URL|CMF_SITE|PBOOT_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PocketBase/Appwrite BaaS absolute - #224.
pub static JAVA_POCKETBASE_APPWRITE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PocketBase|pocketbase|Appwrite|appwrite|POCKETBASE_URL|APPWRITE_ENDPOINT)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:POCKETBASE_URL|APPWRITE_ENDPOINT|VITE_APPWRITE_ENDPOINT)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Vaultwarden/Passbolt/Bitwarden secret absolute - #224.
pub static JAVA_VAULTWARDEN_PASSBOLT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Vaultwarden|vaultwarden|Passbolt|passbolt|Bitwarden|bitwarden)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:VAULTWARDEN_URL|PASSBOLT_URL|BITWARDEN_URL|BW_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Paperless/BookStack/Wiki.js knowledge absolute - #224.
pub static JAVA_PAPERLESS_BOOKSTACK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Paperless|paperless|BookStack|bookstack|Wiki\.js|wikijs|WIKIJS_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:PAPERLESS_URL|BOOKSTACK_URL|WIKIJS_URL|WIKI_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Mattermost/Zulip/Rocket.Chat collab absolute - #224.
pub static JAVA_MATTERMOST_ZULIP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Mattermost|mattermost|Zulip|zulip|Rocket\.Chat|rocket\.chat|ROCKETCHAT)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:MATTERMOST_URL|ZULIP_SITE|ROCKETCHAT_URL|MM_SERVICESETTINGS_SITEURL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Gotenberg/imgproxy/imagor render absolute - #224.
pub static JAVA_GOTENBERG_IMGPROXY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Gotenberg|gotenberg|imgproxy|Imgproxy|imagor|Imagor)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:GOTENBERG_URL|IMGPROXY_URL|IMAGOR_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Listmonk/Mautic marketing absolute - #224.
pub static PHP_LISTMONK_MAUTIC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Listmonk|listmonk|Mautic|mautic|LISTMONK_URL|MAUTIC_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:LISTMONK_URL|MAUTIC_BASE_URL|MAUTIC_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Discord/Telegram/Slack webhook absolute complement - #224.
pub static JAVA_DISCORD_TELEGRAM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Discord|discord|Telegram|telegram|Slack|slack)\b[\s\S]{0,120}?["\'](https?://(?:(?:discord(?:app)?\.com/api/webhooks|api\.telegram\.org|hooks\.slack\.com)/[^"\']{8,300}))["\']|(?is)(?:DISCORD_WEBHOOK|TELEGRAM_BOT_API|SLACK_WEBHOOK_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// ECShop/OpenCart/Magento/PrestaShop e-commerce absolute - #225.
pub static PHP_ECSHOP_OPENCART: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ECShop|ecshop|OpenCart|opencart|Magento|magento|PrestaShop|prestashop)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:ECSHOP_URL|OPENCART_URL|MAGENTO_BASE_URL|PS_SHOP_DOMAIN)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Dokploy/Portainer-edge PaaS absolute - #225.
pub static JAVA_DOKPLOY_COOLIFY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dokploy|dokploy|Coolify|coolify|CapRover)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:DOKPLOY_URL|COOLIFY_URL|CAPROVER_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Traefik Dashboard/API absolute - #225.
pub static JAVA_TRAEFIK_DASHBOARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Traefik|traefik|traefik\.dashboard|TRAEFIK_API)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:TRAEFIK_API|traefik\.dashboard\.url|TRAEFIK_PILOT)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Unleash/Flagsmith/GrowthBook feature flags absolute - #225.
pub static JAVA_UNLEASH_FLAGSMITH: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Unleash|unleash|Flagsmith|flagsmith|GrowthBook|growthbook)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:UNLEASH_URL|FLAGSMITH_API_URL|GROWTHBOOK_API_HOST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PostHog/Plausible product analytics absolute - #225.
pub static JAVA_POSTHOG_PLAUSIBLE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PostHog|posthog|Plausible|plausible|POSTHOG_HOST)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:POSTHOG_HOST|POSTHOG_API_HOST|PLAUSIBLE_API_HOST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Sentry Relay/upstream absolute complement - #225.
pub static JAVA_SENTRY_RELAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SentryRelay|sentry\.relay|RELAY_UPSTREAM|SENTRY_RELAY)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:RELAY_UPSTREAM_URL|SENTRY_RELAY_URL|SENTRY_ENDPOINT)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Umami/Matomo self-hosted analytics absolute - #225.
pub static JAVA_UMAMI_MATOMO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Umami|umami|Matomo|matomo|PIWIK_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:UMAMI_URL|MATOMO_URL|PIWIK_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// OpenReplay/rrweb session replay absolute - #225.
pub static JAVA_OPENREPLAY_RRWEB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenReplay|openreplay|rrweb|RRWEB_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:OPENREPLAY_URL|OR_INGEST_POINT|RRWEB_INGEST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Joomla/Drupal CMS absolute - #226.
pub static PHP_JOOMLA_DRUPAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Joomla|joomla|Drupal|drupal|DRUPAL_ROOT|JOOMLA_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:JOOMLA_URL|DRUPAL_BASE_URL|\$base_url)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Shopware/Medusa/Saleor headless commerce absolute - #226.
pub static JAVA_SHOPWARE_MEDUSA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Shopware|shopware|Medusa|medusajs|Saleor|saleor)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:SHOPWARE_API_URL|MEDUSA_BACKEND_URL|SALEOR_API_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Formbricks/Tally/Typeform form absolute - #226.
pub static JAVA_FORMBRICKS_TALLY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Formbricks|formbricks|Tally|tally\.so|Typeform|typeform)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:FORMBRICKS_URL|TALLY_URL|TYPEFORM_API)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Jitsi/LiveKit/Matrix RTC absolute - #226.
pub static JAVA_JITSI_LIVEKIT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Jitsi|jitsi|LiveKit|livekit|Matrix|matrix\.org|Element|element\.io)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:JITSI_URL|LIVEKIT_URL|MATRIX_HOMESERVER|ELEMENT_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Centrifugo/Soketi/Pusher realtime absolute - #226.
pub static JAVA_CENTRIFUGO_SOKETI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Centrifugo|centrifugo|Soketi|soketi|Pusher|pusher|Ably|ably)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:CENTRIFUGO_URL|SOKETI_HOST|PUSHER_HOST|ABLY_REST_HOST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Chatwoot/Crisp/Intercom support absolute - #226.
pub static JAVA_CHATWOOT_CRISP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Chatwoot|chatwoot|Crisp|crisp\.chat|Intercom|intercom)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:CHATWOOT_URL|CRISP_WEBSITE_URL|INTERCOM_API_BASE)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// ERPNext/Odoo ERP absolute - #226.
pub static JAVA_ERPNEXT_ODOO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ERPNext|erpnext|Odoo|odoo|Frappe)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:ERPNEXT_URL|ODOO_URL|FRAPPE_SITE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// CraftCMS/Kirby/Grav/Statamic CMS absolute - #226.
pub static PHP_CRAFT_KIRBY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CraftCMS|craftcms|Kirby|kirby|Grav|gravcms|Statamic|statamic)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:CRAFT_BASE_CP_URL|KIRBY_URL|GRAV_URL|STATAMIC_API_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// TYPO3/Contao/MODX/ProcessWire CMS absolute - #227.
pub static PHP_TYPO3_CONTAO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TYPO3|typo3|Contao|contao|MODX|modx|ProcessWire|processwire)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:TYPO3_URL|CONTAO_URL|MODX_SITE_URL|PROCESSWIRE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// WooCommerce REST API absolute - #227.
pub static PHP_WOOCOMMERCE_REST: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:WooCommerce|woocommerce|WC_API|wc/v[0-9])\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:WOOCOMMERCE_URL|WC_API_URL|WP_HOME)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Payload/Storyblok/Hygraph headless CMS absolute - #227.
pub static JAVA_PAYLOAD_STORYBLOK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Payload|payloadcms|Storyblok|storyblok|Hygraph|hygraph|GraphCMS)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:PAYLOAD_PUBLIC_SERVER_URL|STORYBLOK_API|HYGRAPH_ENDPOINT)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Twenty CRM absolute - #227.
pub static JAVA_TWENTY_CRM: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Twenty|twenty\.crm|TWENTY_SERVER_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:TWENTY_SERVER_URL|TWENTY_FRONT_BASE_URL|FRONT_BASE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Plane.so project management absolute - #227.
pub static JAVA_PLANE_SO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Plane\.so|plane\.so|PLANE_BASE_URL|makeplane)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:PLANE_BASE_URL|NEXT_PUBLIC_API_BASE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Cal.com scheduling absolute - #227.
pub static JAVA_CALCOM_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Cal\.com|cal\.com|CALCOM|CAL_API)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:NEXT_PUBLIC_WEBAPP_URL|CALCOM_WEBAPP_URL|CAL_API_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// DocuSeal/HedgeDoc signing/docs absolute - #227.
pub static JAVA_DOCUSEAL_HEDGE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DocuSeal|docuseal|HedgeDoc|hedgedoc|CodiMD|codimd)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:DOCUSEAL_URL|HEDGEDOC_URL|CMD_DOMAIN)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Freshdesk/Zendesk support absolute - #227.
pub static JAVA_FRESHDESK_ZENDESK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Freshdesk|freshdesk|Zendesk|zendesk)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:FRESHDESK_URL|ZENDESK_URL|ZENDESK_SUBDOMAIN)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Weaver e-cology/e-office CN OA absolute - #228.
pub static JAVA_WEAVER_ECOLOGY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ecology|e-cology|weaver|e-office|WeaverOA|ECOLOGY_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:ECOLOGY_URL|WEAVER_URL|EOFFICE_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Seeyon A8/V5 CN OA absolute - #228.
pub static JAVA_SEEYON_OA: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Seeyon|seeyon|A8-V5|collaboration|SEEYON_URL)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:SEEYON_URL|A8_URL|V5_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Tongda OA/Landray EKP absolute - #228.
pub static JAVA_TONGDA_LANDRAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Tongda|tongda|TD_OA|Landray|landray|EKP|ispirit)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:TONGDA_URL|LANDRAY_URL|EKP_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Yongyou NC/U8 / Kingdee EAS absolute - #228.
pub static JAVA_YONGYOU_KINGDEE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Yongyou|yongyou|用友|Kingdee|kingdee|金蝶|UFIDA|NCCloud|EAS)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:YONGYOU_URL|UFIDA_URL|KINGDEE_URL|EAS_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// FineReport/FineBI CN BI absolute - #228.
pub static JAVA_FINEREPORT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:FineReport|finereport|FineBI|finebi|帆软|FR_SERVLET)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:FINEREPORT_URL|FINEBI_URL|FR_SERVLET_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// SuiteCRM/EspoCRM/vtiger CRM absolute - #228.
pub static JAVA_SUITECRM_ESPO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SuiteCRM|suitecrm|EspoCRM|espocrm|vtiger|Vtiger)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:SUITECRM_URL|ESPOCRM_URL|VTIGER_URL)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Woodpecker/Drone CI absolute - #228.
pub static JAVA_WOODPECKER_DRONE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Woodpecker|woodpecker-ci|DroneCI|drone\.io|DRONE_SERVER)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:WOODPECKER_SERVER|DRONE_SERVER|DRONE_RPC_HOST)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// PagerDuty/Opsgenie oncall absolute - #228.
pub static JAVA_PAGERDUTY_OPSGENIE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:PagerDuty|pagerduty|Opsgenie|opsgenie|OPSGENIE_API)\b[\s\S]{0,160}?["\'](https?://[^"\']{8,300})["\']|(?is)(?:PAGERDUTY_URL|OPSGENIE_API_URL|PAGERDUTY_API)\s*[=:]\s*["\']?(https?://[^"\'\s]{8,300})"#).unwrap()
});

/// Fanwei OA absolute - #229.
pub static JAVA_FANWEI_ECOLOGY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Fanwei|fanwei|ecology9|ECOLOGY9_URL|FANWEI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FANWEI_URL|ECOLOGY9_URL|WEAVER_OA)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Ruijie network absolute - #229.
pub static JAVA_RUIJIE_NETWORK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Ruijie|ruijie|RUIJIE_URL|RG-S)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RUIJIE_URL|RG_URL|RUIJIE_CLOUD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Sangfor security absolute - #229.
pub static JAVA_SANGFOR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Sangfor|sangfor|aTrust|SSLVPN|SANGFOR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SANGFOR_URL|ATRUST_URL|SSLVPN_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// H3C iMC absolute - #229.
pub static JAVA_H3C_IMC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:H3C|h3c|iMC|H3C_IMC)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:H3C_URL|IMC_URL|H3C_CLOUD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Huawei Cloud absolute - #229.
pub static JAVA_HUAWEI_CLOUD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:HuaweiCloud|huaweicloud|myhuaweicloud|HWC_ENDPOINT)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HUAWEICLOUD_URL|HWC_ENDPOINT|OBS_ENDPOINT)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ZStack absolute - #229.
pub static JAVA_ZSTACK_CLOUD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ZStack|zstack|ZSTACK_MN)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ZSTACK_URL|ZSTACK_MN_URL|ZSTACK_UI)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Rancher/RKE2 absolute - #229.
pub static JAVA_RANCHER_DESKTOP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RancherDesktop|rancher-desktop|RKE2|rke2|Rancher)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RANCHER_URL|RKE2_URL|RANCHER_DESKTOP_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// K3s/k0s absolute - #229.
pub static JAVA_K3S_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:K3s|k3s|k0s|K0S_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:K3S_URL|K3S_URL_SERVER|K0S_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// QiAnXin security absolute - #230.
pub static JAVA_QIANXIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:QiAnXin|qianxin|QAX_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:QIANXIN_URL|QAX_URL|QAX_CLOUD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// NSFOCUS security absolute - #230.
pub static JAVA_NSFOCUS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NSFOCUS|nsfocus|NF_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NSFOCUS_URL|NF_URL|NSFOCUS_CLOUD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Topsec security absolute - #230.
pub static JAVA_TOPSEC_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Topsec|topsec|TOPSEC_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TOPSEC_URL|TOPSEC_CLOUD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Hillstone security absolute - #230.
pub static JAVA_HILLSTONE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Hillstone|hillstone|HILLSTONE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HILLSTONE_URL|HILLSTONE_CLOUD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Nginx UI admin absolute - #230.
pub static JAVA_NGINX_UI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NginxUI|nginx-ui|NGINX_UI)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NGINX_UI_URL|NGINXUI_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Caddy admin API absolute - #230.
pub static JAVA_CADDY_ADMIN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Caddy|caddy|CADDY_ADMIN)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CADDY_ADMIN|CADDY_URL|CADDY_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// APISIX Dashboard absolute - #230.
pub static JAVA_APISIX_DASHBOARD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:APISIX|apisix|APISIX_DASHBOARD)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:APISIX_DASHBOARD|APISIX_URL|APISIX_ADMIN)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Traefik Hub absolute complement - #230.
pub static JAVA_TRAEFIK_HUB: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TraefikHub|traefik.hub|TRAEFIK_HUB)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TRAEFIK_HUB_URL|TRAEFIK_PILOT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// DBAPPSecurity absolute - #231.
pub static JAVA_DBAPPSECURITY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DBAPP|dbappsecurity|DBAPP_URL|AnHeng)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DBAPP_URL|ANHENG_URL|DBAPPSECURITY_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Venustech security absolute - #231.
pub static JAVA_VENUSTECH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Venustech|venustech|VENUS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:VENUSTECH_URL|VENUS_URL|VENUSTECH_CLOUD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ThreatBook absolute - #231.
pub static JAVA_THREATBOOK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ThreatBook|threatbook|THREATBOOK_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:THREATBOOK_URL|THREATBOOK_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Wazuh/OSSEC SIEM absolute - #231.
pub static JAVA_WAZUH_OSSEC: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Wazuh|wazuh|OSSEC|ossec)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WAZUH_URL|WAZUH_API|OSSEC_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Suricata/Zeek IDS absolute - #231.
pub static JAVA_SURICATA_ZEEK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Suricata|suricata|Zeek|zeek|BroIDS)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SURICATA_URL|ZEEK_URL|BRO_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// MISP/OpenCTI threat intel absolute - #231.
pub static JAVA_MISP_OPENCTI: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MISP|misp|OpenCTI|opencti)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MISP_URL|OPENCTI_URL|OPENCTI_BASE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// TheHive/Cortex IR absolute - #231.
pub static JAVA_THEHIVE_CORTEX: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:TheHive|thehive|Cortex|cortexproject)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:THEHIVE_URL|CORTEX_URL|THEHIVE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// SafeLine/ModSecurity WAF absolute - #231.
pub static JAVA_SAFELINE_WAF: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:SafeLine|safeline|ModSecurity|modsecurity|Chaitin)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SAFELINE_URL|MODSECURITY_URL|CHAITIN_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Falco runtime security absolute - #232.
pub static JAVA_FALCO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Falco|falco|FALCO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FALCO_URL|FALCO_GRPC|FALCO_OUTPUTS)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kyverno policy absolute - #232.
pub static JAVA_KYVERNO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Kyverno|kyverno|KYVERNO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KYVERNO_URL|KYVERNO_WEBHOOK)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OPA/OPAL policy absolute - #232.
pub static JAVA_OPA_OPAL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenPolicyAgent|\bOPA\b|OPAL_SERVER|Styra)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPA_URL|OPAL_SERVER_URL|STYRA_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Cosign/Syft supply-chain absolute - #232.
pub static JAVA_COSIGN_SYFT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Cosign|cosign|Syft|syft|Grype|grype)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:COSIGN_URL|SYFT_URL|GRYPE_URL|COSIGN_REPOSITORY)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Crossplane control plane absolute - #232.
pub static JAVA_CROSSPLANE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Crossplane|crossplane|CROSSPLANE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CROSSPLANE_URL|CROSSPLANE_REGISTRY)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Spacelift IaC absolute - #232.
pub static JAVA_SPACELIFT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Spacelift|spacelift|SPACELIFT_API)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SPACELIFT_API|SPACELIFT_URL|SPACELIFT_ENDPOINT)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Atlantis Terraform PR absolute - #232.
pub static JAVA_ATLANTIS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Atlantis|atlantis|ATLANTIS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ATLANTIS_URL|ATLANTIS_GH_WEBHOOK|ATLANTIS_WEBHOOK)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Terragrunt remote absolute - #232.
pub static JAVA_TERRAGRUNT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Terragrunt|terragrunt|TERRAGRUNT_SOURCE)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TERRAGRUNT_SOURCE|TERRAGRUNT_URL|TG_REMOTE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Forgejo git absolute - #233.
pub static JAVA_FORGEJO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Forgejo|forgejo|FORGEJO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FORGEJO_URL|FORGEJO_INSTANCE|GITEA_ROOT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Flagger progressive delivery absolute - #233.
pub static JAVA_FLAGGER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Flagger|flagger|FLAGGER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FLAGGER_URL|FLAGGER_WEBHOOK)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Argo Rollouts absolute - #233.
pub static JAVA_ARGO_ROLLOUTS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ArgoRollouts|argo-rollouts|ARGO_ROLLOUTS)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ARGO_ROLLOUTS_URL|ROLLOUTS_URL|ARGO_ROLLOUTS_DASHBOARD)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Keel continuous delivery absolute - #233.
pub static JAVA_KEEL_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bKeel\b|keel\.sh|KEEL_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KEEL_URL|KEEL_ENDPOINT|KEEL_WEBHOOK)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Contour ingress absolute - #233.
pub static JAVA_CONTOUR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Contour|projectcontour|CONTOUR_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CONTOUR_URL|CONTOUR_ENVOY|PROJECTCONTOUR)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Emissary/Ambassador absolute - #233.
pub static JAVA_EMISSARY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Emissary|emissary-ingress|Ambassador|getambassador)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:EMISSARY_URL|AMBASSADOR_URL|EMISSARY_ADMIN)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Gloo Gateway absolute - #233.
pub static JAVA_GLOO_GATEWAY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Gloo|gloo-gateway|GLOO_URL|solo\.io)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GLOO_URL|GLOO_GATEWAY|GLOO_ADMIN)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// HashiCorp Waypoint absolute - #233.
pub static JAVA_WAYPOINT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Waypoint|waypoint|WAYPOINT_SERVER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:WAYPOINT_SERVER_URL|WAYPOINT_URL|WAYPOINT_ADDR)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Tekton pipelines absolute - #234.
pub static JAVA_TEKTON_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Tekton|tektoncd|TEKTON_DASHBOARD)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TEKTON_DASHBOARD|TEKTON_URL|TEKTON_PIPELINE)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Knative serving absolute - #234.
pub static JAVA_KNATIVE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Knative|knative|KNATIVE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KNATIVE_URL|KNATIVE_SERVING|KNATIVE_EVENTING)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Dapr runtime absolute - #234.
pub static JAVA_DAPR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bDapr\b|dapr\.io|DAPR_HTTP_ENDPOINT|DAPR_GRPC_ENDPOINT)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DAPR_HTTP_ENDPOINT|DAPR_GRPC_ENDPOINT|DAPR_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// KEDA autoscaler absolute - #234.
pub static JAVA_KEDA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bKEDA\b|keda\.sh|KEDA_HTTP_ADDON)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KEDA_URL|KEDA_HTTP_ADDON|KEDA_METRIC_SERVER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// cert-manager absolute - #234.
pub static JAVA_CERT_MANAGER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:cert-manager|certmanager|CERT_MANAGER|jetstack)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CERT_MANAGER_URL|CERTMANAGER_URL|ACME_SERVER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ExternalDNS absolute - #234.
pub static JAVA_EXTERNAL_DNS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ExternalDNS|external-dns|EXTERNAL_DNS)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:EXTERNAL_DNS_URL|EXTERNALDNS_URL|EXTERNAL_DNS_PROVIDER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// CrowdSec absolute - #234.
pub static JAVA_CROWDSEC_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:CrowdSec|crowdsec|CROWDSEC_LAPI)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CROWDSEC_LAPI|CROWDSEC_URL|CROWDSEC_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Backstage developer portal absolute - #234.
pub static JAVA_BACKSTAGE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Backstage|backstage|BACKSTAGE_BASE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BACKSTAGE_BASE_URL|BACKSTAGE_URL|APP_BASE_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Headscale control plane absolute - #235.
pub static JAVA_HEADSCALE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Headscale|headscale|HEADSCALE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HEADSCALE_URL|HEADSCALE_SERVER|HEADSCALE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// NetBird mesh VPN absolute - #235.
pub static JAVA_NETBIRD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:NetBird|netbird|NETBIRD_URL|NETBIRD_MGMT)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:NETBIRD_URL|NETBIRD_MGMT_URL|NETBIRD_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ZeroTier controller absolute - #235.
pub static JAVA_ZEROTIER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ZeroTier|zerotier|ZEROTIER_URL|ZEROTIER_CONTROLLER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ZEROTIER_URL|ZEROTIER_CONTROLLER|ZEROTIER_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Teleport access plane absolute - #235.
pub static JAVA_TELEPORT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Teleport|teleport|TELEPORT_PROXY|goteleport)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:TELEPORT_PROXY|TELEPORT_URL|TELEPORT_AUTH)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// HashiCorp Boundary absolute - #235.
pub static JAVA_BOUNDARY_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Boundary|boundary|BOUNDARY_ADDR)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BOUNDARY_ADDR|BOUNDARY_URL|BOUNDARY_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Apache Guacamole absolute - #235.
pub static JAVA_GUACAMOLE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Guacamole|guacamole|GUACAMOLE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GUACAMOLE_URL|GUAC_URL|GUACAMOLE_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// RustDesk remote desktop absolute - #235.
pub static JAVA_RUSTDESK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:RustDesk|rustdesk|RUSTDESK_URL|RUSTDESK_API)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RUSTDESK_URL|RUSTDESK_API|RUSTDESK_HBBS)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Firezone / Netmaker ZTNA absolute - #235.
pub static JAVA_FIREZONE_NETMAKER: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Firezone|firezone|Netmaker|netmaker|FIREZONE_URL|NETMAKER_API)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FIREZONE_URL|NETMAKER_API|NETMAKER_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Sourcegraph code search absolute - #236.
pub static JAVA_SOURCEGRAPH_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Sourcegraph|sourcegraph|SOURCEGRAPH_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SOURCEGRAPH_URL|SRC_ENDPOINT|SOURCEGRAPH_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Gerrit code review absolute - #236.
pub static JAVA_GERRIT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Gerrit|gerrit|GERRIT_URL|gerritcodereview)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:GERRIT_URL|GERRIT_HOST|GERRIT_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Phabricator absolute - #236.
pub static JAVA_PHABRICATOR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Phabricator|phabricator|PHABRICATOR_URL|phorge)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PHABRICATOR_URL|PHAB_URL|PHORGE_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Review Board absolute - #236.
pub static JAVA_REVIEWBOARD_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ReviewBoard|reviewboard|REVIEWBOARD_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:REVIEWBOARD_URL|RB_URL|REVIEW_BOARD_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// DefectDojo AppSec absolute - #236.
pub static JAVA_DEFECTDOJO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DefectDojo|defectdojo|DEFECTDOJO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DEFECTDOJO_URL|DD_URL|DEFECT_DOJO_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Dependency-Track absolute - #236.
pub static JAVA_DEPENDENCY_TRACK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Dependency-Track|DependencyTrack|dependency-track|DEPENDENCY_TRACK)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DEPENDENCY_TRACK_URL|DTRACK_URL|DEPENDENCYTRACK_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Checkmarx/Coverity SAST absolute - #236.
pub static JAVA_CHECKMARX_COVERITY: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Checkmarx|checkmarx|Coverity|coverity|CX_BASE_URI|COVERITY_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CX_BASE_URI|CHECKMARX_URL|COVERITY_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenGrok code browser absolute - #236.
pub static JAVA_OPENGROK_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenGrok|opengrok|OPENGROK_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENGROK_URL|OPENGROK_BASE|OPENGROK_WEBAPP)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Velero backup absolute - #237.
pub static JAVA_VELERO_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Velero|velero|VELERO_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:VELERO_URL|VELERO_SERVER|VELERO_BUCKET)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kopia backup absolute - #237.
pub static JAVA_KOPIA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Kopia|kopia|KOPIA_URL|KOPIA_REPOSITORY)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KOPIA_URL|KOPIA_REPOSITORY|KOPIA_SERVER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Restic backup absolute - #237.
pub static JAVA_RESTIC_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Restic|restic|RESTIC_REPOSITORY)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:RESTIC_REPOSITORY|RESTIC_URL|RESTIC_REST_SERVER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Duplicati backup absolute - #237.
pub static JAVA_DUPLICATI_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Duplicati|duplicati|DUPLICATI_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DUPLICATI_URL|DUPLICATI_SERVER|DUPLICATI_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Proxmox VE absolute - #237.
pub static JAVA_PROXMOX_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Proxmox|proxmox|PVE|pveproxy|PROXMOX_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PROXMOX_URL|PVE_URL|PROXMOX_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Harvester HCI absolute - #237.
pub static JAVA_HARVESTER_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Harvester|harvesterhci|HARVESTER_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HARVESTER_URL|HARVESTER_API|HARVESTER_SERVER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// OpenEBS storage absolute - #237.
pub static JAVA_OPENEBS_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:OpenEBS|openebs|OPENEBS_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:OPENEBS_URL|OPENEBS_API|OPENEBS_MAYA)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mayastor storage absolute - #237.
pub static JAVA_MAYASTOR_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Mayastor|mayastor|MAYASTOR_URL|openebs-mayastor)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MAYASTOR_URL|MAYASTOR_API|MAYASTOR_REST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kubeflow platform absolute - #238.
pub static JAVA_KUBEFLOW_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Kubeflow|kubeflow|KUBEFLOW_URL|kfserving)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KUBEFLOW_URL|KF_PIPELINES_URL|KUBEFLOW_ENDPOINT)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// MLflow tracking absolute - #238.
pub static JAVA_MLFLOW_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:MLflow|mlflow|MLFLOW_TRACKING_URI)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MLFLOW_TRACKING_URI|MLFLOW_URL|MLFLOW_REGISTRY_URI)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Seldon Core absolute - #238.
pub static JAVA_SELDON_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Seldon|seldon|SELDON_URL|SeldonDeploy)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:SELDON_URL|SELDON_API|SELDON_DEPLOY)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// BentoML serving absolute - #238.
pub static JAVA_BENTOML_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:BentoML|bentoml|BENTOML_URL|BENTO_SERVER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:BENTOML_URL|BENTO_SERVER|BENTOML_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// ClearML absolute - #238.
pub static JAVA_CLEARML_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ClearML|clearml|CLEARML_API_HOST|CLEARML_WEB_HOST)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:CLEARML_API_HOST|CLEARML_WEB_HOST|CLEARML_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Label Studio absolute - #238.
pub static JAVA_LABEL_STUDIO: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:LabelStudio|label-studio|LABEL_STUDIO_URL|Label Studio)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:LABEL_STUDIO_URL|LABELSTUDIO_URL|LS_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Feast feature store absolute - #238.
pub static JAVA_FEAST_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Feast|feast|FEAST_REPO|FEAST_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:FEAST_URL|FEAST_REPO|FEAST_REGISTRY)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// DVC remote absolute - #238.
pub static JAVA_DVC_REMOTE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DVC|dvc|DVC_REMOTE|dvc remote)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DVC_REMOTE|DVC_URL|remote\.url)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Apache Pinot absolute - #239.
pub static JAVA_PINOT_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:ApachePinot|\bPinot\b|pinot|PINOT_CONTROLLER)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:PINOT_CONTROLLER|PINOT_BROKER|PINOT_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// QuestDB absolute - #239.
pub static JAVA_QUESTDB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:QuestDB|questdb|QUESTDB_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:QUESTDB_URL|QUESTDB_HOST|QUESTDB_HTTP)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// DolphinDB absolute - #239.
pub static JAVA_DOLPHINDB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:DolphinDB|dolphindb|DOLPHINDB_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:DOLPHINDB_URL|DOLPHINDB_HOST|DOLPHINDB_API)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Apache Hue absolute - #239.
pub static JAVA_HUE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:\bHue\b|gethue|HUE_URL|ApacheHue)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:HUE_URL|HUE_HOST|HUE_BASE_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Apache Zeppelin absolute - #239.
pub static JAVA_ZEPPELIN_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Zeppelin|zeppelin|ZEPPELIN_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:ZEPPELIN_URL|ZEPPELIN_HOST|ZEPPELIN_ADDR)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// JupyterHub absolute - #239.
pub static JAVA_JUPYTERHUB_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:JupyterHub|jupyterhub|JUPYTERHUB_URL|JUPYTERHUB_API_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:JUPYTERHUB_URL|JUPYTERHUB_API_URL|JUPYTER_URL)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Kestra orchestration absolute - #239.
pub static JAVA_KESTRA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Kestra|kestra|KESTRA_URL|KESTRA_API)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:KESTRA_URL|KESTRA_API|KESTRA_SERVER)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});

/// Mage.AI absolute - #239.
pub static JAVA_MAGE_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?is)\b(?:Mage\.AI|MageAI|mage-ai|MAGE_URL)\b[\s\S]{0,160}?["'](https?://[^"']{8,300})["']|(?is)(?:MAGE_URL|MAGE_API|MAGE_HOST)\s*[=:]\s*["']?(https?://[^"'\s]{8,300})"#).unwrap()
});
