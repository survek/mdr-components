//! `Stat`: a single metric with an optional change indicator.

use mdr_sdk::prelude::*;

/// Props for `Stat`.
#[derive(Deserialize, JsonSchema)]
pub struct StatProps {
    /// What is measured, e.g. "p95 latency".
    pub label: String,
    /// The value, as displayed.
    pub value: String,
    /// Optional change, e.g. "-12%". A leading `-` shows as down.
    #[serde(default)]
    pub delta: Option<String>,
    /// Whether going up is good (default true). Controls the delta's color.
    #[serde(default = "yes")]
    pub up_is_good: bool,
}

fn yes() -> bool {
    true
}

impl StatProps {
    /// (arrow, good?) for the delta.
    fn trend(&self) -> Option<(&'static str, bool, &str)> {
        let d = self.delta.as_deref()?;
        let down = d.trim_start().starts_with('-');
        let good = if down { !self.up_is_good } else { self.up_is_good };
        Some((if down { "▼" } else { "▲" }, good, d))
    }
}

/// A single metric with an optional change indicator.
pub struct Stat;

impl Component for Stat {
    type Props = StatProps;

    fn web(p: &StatProps, _cx: &Cx) -> Node {
        let delta = p.trend().map(|(arrow, good, d)| {
            let class = if good { "text-sm text-green-600" } else { "text-sm text-red-600" };
            view! { <span class={class}>{arrow} " " {d}</span> }
        });
        view! {
            <div class="my-2 inline-block rounded-lg border border-gray-200 px-4 py-3">
                <div class="text-xs uppercase tracking-wide text-gray-500">{&p.label}</div>
                <div class="text-2xl font-bold">{&p.value} " " {delta}</div>
            </div>
        }
    }

    fn tui(p: &StatProps, _cx: &Cx) -> Option<Node> {
        let delta = p.trend().map(|(arrow, good, d)| {
            let color = if good { "green" } else { "red" };
            view! { <Text color={color}>" " {arrow} " " {d}</Text> }
        });
        Some(view! {
            <Box border="single" padding="1">
                <Text color="muted">{&p.label}</Text>
                <Text><Text bold>{&p.value}</Text>{delta}</Text>
            </Box>
        })
    }

    fn text(p: &StatProps, _cx: &Cx) -> Option<String> {
        let delta = p.delta.as_deref().map(|d| format!(" ({d})")).unwrap_or_default();
        Some(format!("[stat] {}: {}{}", p.label, p.value, delta))
    }
}

mdr_sdk::component!(Stat);
