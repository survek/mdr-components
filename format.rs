//! Helpers shared by the charts in this package. A file that exports no
//! component is fine: other files use it with `use super::format::…`.

/// `12.0` → `"12s"`, `12.34` → `"12.3s"`.
pub fn fmt_value(v: f64, unit: &str) -> String {
    if v.fract() == 0.0 { format!("{v:.0}{unit}") } else { format!("{v:.1}{unit}") }
}
