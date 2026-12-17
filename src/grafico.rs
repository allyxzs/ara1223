use crate::json;
use crate::nucleo::{assist, DEMO_JSON};
use std::collections::BTreeMap;
pub fn grafico() -> String {
    let demo = json::parse(DEMO_JSON).unwrap();
    let (actions, _) = assist(&demo, "en").unwrap();
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for a in &actions { *counts.entry(a.action.clone()).or_default() += 1; }
    let max = *counts.values().max().unwrap_or(&1) as f64;
    let mut bars = String::new();
    for (i, (k, v)) in counts.iter().enumerate() {
        let w = (430.0 * *v as f64 / max).round() as i64;
        let y = 70 + i * 40;
        bars.push_str(&format!(
            "<text x=\"30\" y=\"{}\" fill=\"#e2e8f0\" font-family=\"sans-serif\" font-size=\"15\">{}</text><rect x=\"210\" y=\"{}\" width=\"{}\" height=\"26\" rx=\"8\" fill=\"#e879f9\"/><text x=\"{}\" y=\"{}\" fill=\"#f4f6fb\" font-family=\"sans-serif\" font-size=\"15\">{}</text>",
            y + 19, k, y, w, 222 + w, y + 19, v));
    }
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 820 {}\">\n<rect width=\"820\" height=\"{}\" rx=\"24\" fill=\"#0b0f17\"/><text x=\"30\" y=\"42\" fill=\"#f0abfc\" font-family=\"sans-serif\" font-size=\"22\" font-weight=\"700\">ARA 1223 · automated actions by type (demo)</text>{}</svg>\n",
        90 + counts.len() * 40, 90 + counts.len() * 40, bars)
}
