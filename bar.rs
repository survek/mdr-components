//! `Bar`: a horizontal bar chart. Data comes from the `data` prop or from a
//! markdown table written between the tags.

use mdr_sdk::prelude::*;

use super::format::fmt_value;

#[derive(Deserialize, JsonSchema)]
pub struct Point {
    pub label: String,
    pub value: f64,
}

/// Props for `Bar`.
#[derive(Deserialize, JsonSchema)]
pub struct BarProps {
    /// Chart title.
    pub title: String,
    /// Unit appended to values, e.g. `s` or `%`.
    #[serde(default)]
    pub unit: String,
    /// The data. If omitted, the first markdown table in the children is used
    /// (first column = labels, second column = values).
    #[serde(default)]
    pub data: Option<Vec<Point>>,
}

impl BarProps {
    fn points(&self, children: &Children) -> Vec<(String, f64)> {
        if let Some(data) = &self.data {
            return data.iter().map(|p| (p.label.clone(), p.value)).collect();
        }
        match children.table() {
            Some(t) => t.column(0).into_iter().zip(t.numbers(1)).collect(),
            None => Vec::new(),
        }
    }
}

/// Horizontal bar chart. Data from the `data` prop or from a markdown table in the children.
pub struct Bar;

impl Component for Bar {
    type Props = BarProps;

    fn web(p: &BarProps, cx: &Cx) -> Node {
        let points = p.points(cx.children);
        let max = points.iter().map(|(_, v)| *v).fold(0.0_f64, f64::max).max(1e-9);
        let row_h = 28;
        let height = (points.len() as i32 * row_h).max(row_h);

        let bars: Vec<Node> = points
            .iter()
            .enumerate()
            .map(|(i, (label, v))| {
                let y = i as i32 * row_h;
                let w = (v / max * 300.0).max(1.0);
                view! {
                    <g>
                        <text x="0" y={y + 18} font-size="13" fill="currentColor">{label}</text>
                        <rect x="110" y={y + 5} width={format!("{w:.1}")} height="18" rx="3"
                              fill="#6366f1" />
                        <text x={format!("{:.1}", 116.0 + w)} y={y + 18} font-size="12"
                              fill="currentColor">{fmt_value(*v, &p.unit)}</text>
                    </g>
                }
            })
            .collect();

        view! {
            <figure class="my-4 rounded-lg border border-gray-200 p-4">
                <figcaption class="mb-2 text-sm font-semibold">{&p.title}</figcaption>
                <svg viewBox={format!("0 0 480 {height}")} width="100%" role="img"
                     aria-label={&p.title}>
                    {bars}
                </svg>
            </figure>
        }
    }

    fn tui(p: &BarProps, cx: &Cx) -> Option<Node> {
        let points = p.points(cx.children);
        let max = points.iter().map(|(_, v)| *v).fold(0.0_f64, f64::max).max(1e-9);
        let label_w = points.iter().map(|(l, _)| l.chars().count()).max().unwrap_or(0) as u32;

        let rows: Vec<Node> = points
            .iter()
            .map(|(label, v)| {
                view! {
                    <Row gap="1">
                        <Text width={label_w}>{label}</Text>
                        <Meter value={format!("{:.4}", v / max)} color="accent" />
                        <Text width="8" color="muted">{fmt_value(*v, &p.unit)}</Text>
                    </Row>
                }
            })
            .collect();

        Some(view! {
            <Box border="round" title={&p.title} padding="1">
                {rows}
            </Box>
        })
    }

    fn text(p: &BarProps, cx: &Cx) -> Option<String> {
        let points = p.points(cx.children);
        let items: Vec<String> =
            points.iter().map(|(l, v)| format!("{l} = {}", fmt_value(*v, &p.unit))).collect();
        Some(format!("[bar chart] {}: {}", p.title, items.join(", ")))
    }
}

mdr_sdk::component!(Bar);
