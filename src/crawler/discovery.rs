//! Robots.txt + sitemap discovery helpers.
//! Split from spider.rs for maintainability / file-size policy (#96).

use regex::Regex;
use url::Url;

pub(super) fn extract_sitemap_urls(text: &str) -> Vec<String> {
    let loc_re = Regex::new(r"(?is)<loc>\s*(?:<!\[CDATA\[(.*?)\]\]>|([^<]+))\s*</loc>").unwrap();
    let mut urls = loc_re
        .captures_iter(text)
        .filter_map(|cap| cap.get(1).or_else(|| cap.get(2)))
        .map(|m| decode_basic_xml_entities(m.as_str().trim()))
        .filter(|url| url.starts_with("http://") || url.starts_with("https://"))
        .collect::<Vec<_>>();

    if urls.is_empty() {
        urls = text
            .lines()
            .map(str::trim)
            .filter(|line| line.starts_with("http://") || line.starts_with("https://"))
            .map(ToString::to_string)
            .collect();
    }

    urls.sort();
    urls.dedup();
    urls
}

pub(super) fn decode_basic_xml_entities(value: &str) -> String {
    value
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum SeedClassify {
    Enqueueable,
    BlockedRobots,
    Offsite,
    Skipped,
}

#[derive(Debug, Clone, Default)]
pub(super) struct RobotsRules {
    pub(super) allow: Vec<String>,
    pub(super) disallow: Vec<String>,
}

impl RobotsRules {
    pub(super) fn parse(text: &str, user_agent: &str) -> Self {
        let scanner_agent = user_agent
            .split(['/', ' ', ';', '('])
            .next()
            .unwrap_or("blacklink-scanner")
            .to_ascii_lowercase();
        let mut wildcard_rules = Self::default();
        let mut specific_rules = Self::default();
        let mut group_agents = Vec::new();
        let mut group_rules = Vec::new();

        for raw_line in text.lines().chain(std::iter::once("")) {
            let line = raw_line.split('#').next().unwrap_or_default().trim();
            if line.is_empty() {
                apply_robots_group(
                    &mut wildcard_rules,
                    &mut specific_rules,
                    &scanner_agent,
                    &group_agents,
                    &group_rules,
                );
                group_agents.clear();
                group_rules.clear();
                continue;
            }

            let Some((key, value)) = line.split_once(':') else {
                continue;
            };
            let key = key.trim().to_ascii_lowercase();
            let value = value.trim();
            match key.as_str() {
                "user-agent" => {
                    if !group_rules.is_empty() {
                        apply_robots_group(
                            &mut wildcard_rules,
                            &mut specific_rules,
                            &scanner_agent,
                            &group_agents,
                            &group_rules,
                        );
                        group_agents.clear();
                        group_rules.clear();
                    }
                    group_agents.push(value.to_ascii_lowercase());
                }
                "allow" | "disallow" => {
                    group_rules.push((key, value.to_string()));
                }
                _ => {}
            }
        }

        let mut rules = if specific_rules.allow.is_empty() && specific_rules.disallow.is_empty() {
            wildcard_rules
        } else {
            specific_rules
        };
        rules
            .allow
            .sort_by_key(|rule| std::cmp::Reverse(rule.len()));
        rules
            .disallow
            .sort_by_key(|rule| std::cmp::Reverse(rule.len()));
        rules
    }

    pub(super) fn is_allowed(&self, url: &Url) -> bool {
        let mut path = url.path().to_string();
        if let Some(query) = url.query() {
            path.push('?');
            path.push_str(query);
        }

        let allow_len = self
            .allow
            .iter()
            .find(|rule| robots_path_matches(rule, &path))
            .map(|rule| rule.len())
            .unwrap_or(0);
        let disallow_len = self
            .disallow
            .iter()
            .find(|rule| robots_path_matches(rule, &path))
            .map(|rule| rule.len())
            .unwrap_or(0);

        allow_len >= disallow_len
    }
}

pub(super) fn apply_robots_group(
    wildcard: &mut RobotsRules,
    specific: &mut RobotsRules,
    scanner_agent: &str,
    group_agents: &[String],
    group_rules: &[(String, String)],
) {
    if group_agents.is_empty() || group_rules.is_empty() {
        return;
    }
    let specific_match = group_agents.iter().any(|agent| {
        agent != "*" && (scanner_agent.contains(agent) || agent.contains(scanner_agent))
    });
    let wildcard_match = !specific_match && group_agents.iter().any(|agent| agent == "*");
    let target = if specific_match {
        specific
    } else if wildcard_match {
        wildcard
    } else {
        return;
    };

    for (kind, value) in group_rules {
        if kind == "allow" {
            if !value.is_empty() {
                target.allow.push(value.clone());
            }
        } else if kind == "disallow" && !value.is_empty() {
            target.disallow.push(value.clone());
        }
    }
}

pub(super) fn robots_path_matches(rule: &str, path: &str) -> bool {
    if rule == "/" {
        return true;
    }
    if rule.ends_with('$') {
        return path == rule.trim_end_matches('$');
    }
    if let Some((prefix, suffix)) = rule.split_once('*') {
        return path.starts_with(prefix) && path.contains(suffix.trim_end_matches('$'));
    }
    path.starts_with(rule)
}

#[cfg(test)]
mod tests {
    use super::*;
    use url::Url;

    #[test]
    fn robots_rules_allow_longer_specific_path() {
        let robots = r#"
User-agent: *
Disallow: /private/
Allow: /private/public/
"#;
        let rules = RobotsRules::parse(robots, "BlackLink-Scanner/1.0");

        assert!(!rules.is_allowed(&Url::parse("https://example.com/private/a").unwrap()));
        assert!(rules.is_allowed(&Url::parse("https://example.com/private/public/a").unwrap()));
    }

    #[test]
    fn robots_rules_match_scanner_user_agent_group() {
        let robots = r#"
User-agent: other
Disallow: /

User-agent: BlackLink-Scanner
Disallow: /blocked
"#;
        let rules = RobotsRules::parse(robots, "BlackLink-Scanner/1.0");

        assert!(!rules.is_allowed(&Url::parse("https://example.com/blocked").unwrap()));
        assert!(rules.is_allowed(&Url::parse("https://example.com/open").unwrap()));
    }

    #[test]
    fn robots_specific_agent_overrides_wildcard_group() {
        let robots = r#"
User-agent: *
Disallow: /

User-agent: BlackLink-Scanner
Allow: /
"#;
        let rules = RobotsRules::parse(robots, "BlackLink-Scanner/1.0");

        assert!(rules.is_allowed(&Url::parse("https://example.com/open").unwrap()));
    }

    #[test]
    fn extract_sitemap_urls_reads_loc_and_plain_lines() {
        let xml = r#"<?xml version="1.0"?>
        <urlset>
          <url><loc>https://example.com/a</loc></url>
          <url><loc><![CDATA[https://example.com/b]]></loc></url>
        </urlset>"#;
        let urls = extract_sitemap_urls(xml);
        assert!(urls.iter().any(|u| u.ends_with("/a")));
        assert!(urls.iter().any(|u| u.ends_with("/b")));

        let plain = "https://example.com/c\nhttps://example.com/d\n";
        let urls2 = extract_sitemap_urls(plain);
        assert_eq!(urls2.len(), 2);
    }

    #[test]
    fn extracts_sitemap_urls_from_xml_cdata_and_entities() {
        let sitemap = r#"
        <urlset>
          <url><loc><![CDATA[https://example.com/a?x=1&y=2]]></loc></url>
          <url><loc>https://example.com/b?x=1&amp;y=2</loc></url>
          <url><loc>ftp://example.com/not-http</loc></url>
        </urlset>
        "#;

        let urls = extract_sitemap_urls(sitemap);

        assert_eq!(
            urls,
            vec![
                "https://example.com/a?x=1&y=2".to_string(),
                "https://example.com/b?x=1&y=2".to_string()
            ]
        );
    }

    #[test]
    fn extracts_sitemap_urls_from_plain_text_fallback() {
        let sitemap = r#"
https://example.com/a
not-a-url
https://example.com/b
        "#;

        let urls = extract_sitemap_urls(sitemap);

        assert_eq!(
            urls,
            vec![
                "https://example.com/a".to_string(),
                "https://example.com/b".to_string()
            ]
        );
    }
}
