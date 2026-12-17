//! Deterministic chart SVG from the demo assessment.
use crate::nucleo::{assess, demo_records};
pub fn svg() -> String {
    let items = assess(&demo_records()).unwrap();
    let h = 70 + 44 * items.len();
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"880\" height=\"{h}\" viewBox=\"0 0 880 {h}\">\n<rect width=\"880\" height=\"{h}\" fill=\"#07130c\"/>\n<text x=\"36\" y=\"42\" font-family=\"sans-serif\" font-size=\"24\" font-weight=\"bold\" fill=\"#eafff2\">ARA 1387 — Historic Cities Archive</text>\n");
    for (i, a) in items.iter().enumerate() {
        let y = 66 + i * 44;
        let w = a.risk.clamp(4.0, 100.0) * 4.4;
        s += &format!("<text x=\"36\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#a9cbb4\">{}</text>\n", y + 18, a.record.name);
        s += &format!("<rect x=\"330\" y=\"{y}\" width=\"440\" height=\"20\" rx=\"10\" fill=\"#ffffff22\"/>\n");
        s += &format!("<rect x=\"330\" y=\"{y}\" width=\"{w:.1}\" height=\"20\" rx=\"10\" fill=\"#2fbf71\"/>\n");
        s += &format!("<text x=\"782\" y=\"{}\" font-family=\"sans-serif\" font-size=\"15\" fill=\"#eafff2\">{:.1}</text>\n", y + 17, a.risk);
    }
    s + "</svg>\n"
}
