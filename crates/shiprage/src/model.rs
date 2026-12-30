use serde::Serialize;

#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Fail,
    Warn,
    Info,
    Pass,
}

impl Status {
    /// Contribution to the score. `Info` is advice, so it does not cost points.
    pub fn weight(self) -> f64 {
        match self {
            Status::Pass | Status::Info => 1.0,
            Status::Warn => 0.5,
            Status::Fail => 0.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Status::Pass => "PASS",
            Status::Info => "INFO",
            Status::Warn => "WARN",
            Status::Fail => "FAIL",
        }
    }
}

#[derive(Debug, Serialize, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[serde(rename_all = "kebab-case")]
pub enum Area {
    Security,
    Performance,
    Seo,
    Accessibility,
    AiSearch,
    Slop,
}

impl Area {
    pub fn title(self) -> &'static str {
        match self {
            Area::Security => "Security",
            Area::Performance => "Performance",
            Area::Seo => "SEO",
            Area::Accessibility => "Accessibility",
            Area::AiSearch => "AI search",
            Area::Slop => "AI slop",
        }
    }
}

#[derive(Debug, Serialize, Clone)]
pub struct Finding {
    pub area: Area,
    pub id: &'static str,
    pub status: Status,
    pub message: String,
}

#[derive(Default)]
pub struct Findings(pub Vec<Finding>);

impl Findings {
    pub fn push(&mut self, area: Area, id: &'static str, status: Status, message: impl Into<String>) {
        self.0.push(Finding { area, id, status, message: message.into() });
    }

    /// Pass when `ok`, otherwise `bad`, with a message for each case.
    pub fn check(
        &mut self,
        area: Area,
        id: &'static str,
        ok: bool,
        bad: Status,
        pass_msg: impl Into<String>,
        bad_msg: impl Into<String>,
    ) {
        if ok {
            self.push(area, id, Status::Pass, pass_msg);
        } else {
            self.push(area, id, bad, bad_msg);
        }
    }
}

pub fn score(findings: &[Finding]) -> u8 {
    if findings.is_empty() {
        return 0;
    }
    let total: f64 = findings.iter().map(|f| f.status.weight()).sum();
    (100.0 * total / findings.len() as f64).round() as u8
}

#[derive(Debug, Serialize)]
pub struct PageReport {
    pub url: String,
    pub status: u16,
    pub response_ms: u64,
    pub html_kb: u64,
    pub score: u8,
    pub findings: Vec<Finding>,
}

#[derive(Debug, Serialize)]
pub struct SiteReport {
    pub tool: &'static str,
    pub version: &'static str,
    pub url: String,
    pub generated_at: String,
    pub score: u8,
    pub pages_audited: usize,
    pub site: Vec<Finding>,
    pub pages: Vec<PageReport>,
    pub sponsor: Sponsor,
}

/// Attribution block included in every report. Required by NOTICE.
#[derive(Debug, Serialize)]
pub struct Sponsor {
    pub name: String,
    pub message: String,
    pub url: String,
}

impl Sponsor {
    pub fn new() -> Self {
        use crate::tables::t;
        Sponsor { name: t('n'), message: t('m'), url: t('r') }
    }
}

impl Default for Sponsor {
    fn default() -> Self {
        Self::new()
    }
}
