//! `Release`: a release summary card.
//!
//! The library's second package, imported as
//! `github.com/survek/mdr-components/release`. It shows the three things a
//! component can use besides plain Rust:
//!
//! - the approved crates, `time` (dates) and `semver` (versions);
//! - the SDK's `fmt` helpers (money in whole cents, percentages);
//! - another package's component, `<charts.Stat>`, brought in with `import!`.

use mdr_sdk::ext::{semver, time};
use mdr_sdk::fmt;
use mdr_sdk::prelude::*;

mdr_sdk::import! {
    charts "github.com/survek/mdr-components"
}

/// Props for `Release`.
#[derive(Deserialize, JsonSchema)]
pub struct ReleaseProps {
    /// The version, e.g. `1.4.2`.
    pub version: String,
    /// The release date, `YYYY-MM-DD`.
    pub date: String,
    /// Revenue since this release, in whole cents (so sums are exact).
    pub revenue_cents: i64,
    /// Revenue since the previous release, in whole cents, to show the change.
    #[serde(default)]
    pub previous_cents: Option<i64>,
}

impl ReleaseProps {
    /// `v1.4.2`, plus whether it's stable (1.0 or later, not a pre-release).
    fn version(&self) -> (String, bool) {
        match semver::Version::parse(self.version.trim_start_matches('v')) {
            Ok(v) => (format!("v{v}"), v.major >= 1 && v.pre.is_empty()),
            Err(_) => (format!("{} (not a version)", self.version), false),
        }
    }

    /// `2026-03-04` → `March 4, 2026`.
    fn date(&self) -> String {
        let input = time::format_description::parse_borrowed::<2>("[year]-[month]-[day]");
        let output = time::format_description::parse_borrowed::<2>(
            "[month repr:long] [day padding:none], [year]",
        );
        match (input, output) {
            (Ok(i), Ok(o)) => time::Date::parse(&self.date, &i)
                .ok()
                .and_then(|d| d.format(&o).ok())
                .unwrap_or_else(|| self.date.clone()),
            _ => self.date.clone(),
        }
    }

    fn revenue(&self) -> String {
        fmt::money(self.revenue_cents, "$")
    }

    /// `+12.5%` compared with the previous release.
    fn change(&self) -> Option<String> {
        let prev = self.previous_cents.filter(|p| *p != 0)?;
        let change = (self.revenue_cents - prev) as f64 / prev as f64;
        let sign = if change >= 0.0 { "+" } else { "" };
        Some(format!("{sign}{}", fmt::percent(change, 1)))
    }
}

/// A release summary: version, date and revenue, with the revenue shown as a `<charts.Stat>`.
pub struct Release;

impl Component for Release {
    type Props = ReleaseProps;

    fn web(p: &ReleaseProps, _cx: &Cx) -> Node {
        let (version, stable) = p.version();
        let badge = if stable { "stable" } else { "preview" };
        let badge_class = if stable {
            "rounded bg-green-100 px-2 text-xs text-green-800"
        } else {
            "rounded bg-amber-100 px-2 text-xs text-amber-800"
        };
        view! {
            <div class="my-2 rounded-lg border border-gray-200 p-4">
                <div class="flex items-center gap-2">
                    <span class="font-bold">{version}</span>
                    <span class={badge_class}>{badge}</span>
                    <span class="text-sm text-gray-500">"released " {p.date()}</span>
                </div>
                <charts.Stat label="Revenue" value={p.revenue()} delta={p.change()} />
            </div>
        }
    }

    fn tui(p: &ReleaseProps, _cx: &Cx) -> Option<Node> {
        let (version, stable) = p.version();
        let badge = if stable { "stable" } else { "preview" };
        Some(view! {
            <Box border="single" padding="1">
                <Text><Text bold>{version}</Text> " · " {badge} " · released " {p.date()}</Text>
                <charts.Stat label="Revenue" value={p.revenue()} delta={p.change()} />
            </Box>
        })
    }

    fn text(p: &ReleaseProps, _cx: &Cx) -> Option<String> {
        let (version, stable) = p.version();
        let change = p.change().map(|c| format!(" ({c})")).unwrap_or_default();
        let badge = if stable { "stable" } else { "preview" };
        Some(format!(
            "[release] {version} ({badge}), released {}: revenue {}{change}",
            p.date(),
            p.revenue()
        ))
    }
}

mdr_sdk::component!(Release);
