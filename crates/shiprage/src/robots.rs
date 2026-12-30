//! Minimal robots.txt reader: enough to answer "is this crawler allowed to fetch `/`?".
//!
//! Follows the grouping rules of RFC 9309: consecutive `User-agent` lines form one
//! group, and a crawler uses the most specific group that names it, falling back to `*`.
//! Path matching is limited to the site root, which is all the audit needs.

#[derive(Debug, Default)]
pub struct Group {
    pub agents: Vec<String>,
    pub rules: Vec<Rule>,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Rule {
    Allow(String),
    Disallow(String),
}

#[derive(Debug, Default)]
pub struct Robots {
    pub groups: Vec<Group>,
    pub sitemaps: Vec<String>,
}

impl Robots {
    pub fn parse(txt: &str) -> Self {
        let mut out = Robots::default();
        let mut last_was_agent = false;

        for raw in txt.lines() {
            let line = raw.split('#').next().unwrap_or("").trim();
            let Some((key, val)) = line.split_once(':') else {
                continue;
            };
            let key = key.trim().to_ascii_lowercase();
            let val = val.trim();

            match key.as_str() {
                "user-agent" => {
                    if !last_was_agent || out.groups.is_empty() {
                        out.groups.push(Group::default());
                    }
                    if let Some(g) = out.groups.last_mut() {
                        g.agents.push(val.to_ascii_lowercase());
                    }
                    last_was_agent = true;
                }
                "allow" | "disallow" => {
                    if let Some(g) = out.groups.last_mut() {
                        let path = val.to_string();
                        g.rules.push(if key == "allow" { Rule::Allow(path) } else { Rule::Disallow(path) });
                    }
                    last_was_agent = false;
                }
                "sitemap" => {
                    // Sitemap lines are global. `val` keeps "https://" because split_once stops at the first ':'.
                    out.sitemaps.push(val.to_string());
                    last_was_agent = false;
                }
                _ => last_was_agent = false,
            }
        }
        out
    }

    fn group_for(&self, agent: &str) -> Option<&Group> {
        let agent = agent.to_ascii_lowercase();
        self.groups
            .iter()
            .find(|g| g.agents.iter().any(|a| a == &agent))
            .or_else(|| self.groups.iter().find(|g| g.agents.iter().any(|a| a == "*")))
    }

    /// True when the group that applies to `agent` disallows the whole site.
    pub fn blocks_root(&self, agent: &str) -> bool {
        let Some(g) = self.group_for(agent) else {
            return false;
        };
        let disallow = g.rules.iter().any(|r| *r == Rule::Disallow("/".into()));
        let allow = g.rules.iter().any(|r| *r == Rule::Allow("/".into()));
        disallow && !allow
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn specific_group_wins_over_wildcard() {
        let r = Robots::parse("User-agent: *\nDisallow: /\n\nUser-agent: GPTBot\nAllow: /\n");
        assert!(!r.blocks_root("GPTBot"));
        assert!(r.blocks_root("ClaudeBot"));
    }

    #[test]
    fn consecutive_agents_share_a_group() {
        let r = Robots::parse("User-agent: GPTBot\nUser-agent: ClaudeBot\nDisallow: /\n");
        assert!(r.blocks_root("gptbot"));
        assert!(r.blocks_root("ClaudeBot"));
        assert!(!r.blocks_root("Googlebot"));
    }

    #[test]
    fn a_later_disallow_does_not_leak_into_other_groups() {
        // Regression: a regex-based check once matched "Disallow: /" from a later group.
        let r = Robots::parse("User-agent: GPTBot\nAllow: /\n\nUser-agent: BadBot\nDisallow: /\n");
        assert!(!r.blocks_root("GPTBot"));
        assert!(r.blocks_root("BadBot"));
    }

    #[test]
    fn partial_disallow_is_not_a_block() {
        let r = Robots::parse("User-agent: *\nDisallow: /api/\n");
        assert!(!r.blocks_root("PerplexityBot"));
    }

    #[test]
    fn reads_sitemaps_and_ignores_comments() {
        let r = Robots::parse("# hi\nSitemap: https://example.com/sitemap.xml # main\nUser-agent: *\nAllow: /\n");
        assert_eq!(r.sitemaps, vec!["https://example.com/sitemap.xml"]);
    }
}
