//! Core of ARA 2087: de-extinction scenario scoring (std only).
use crate::json::{escape, Json};

#[derive(Debug, Clone)]
pub struct Scenario {
    pub name: String, pub genome: f64, pub habitat: f64, pub ecology: f64,
    pub surrogate: f64, pub ethics_risk: f64, pub cost_musd: f64, pub years: f64,
}
#[derive(Debug, Clone)]
pub struct Scored { pub scenario: Scenario, pub readiness: f64, pub verdict: &'static str }
#[derive(Debug, Clone)]
pub struct Summary {
    pub count: usize, pub avg_readiness: f64, pub avg_ethics: f64, pub ethics_flags: usize,
    pub total_cost_musd: f64, pub best: String, pub scored: Vec<Scored>,
}
pub fn demo() -> Vec<Scenario> {
    vec![
        Scenario { name: "Woolly mammoth proxy".into(), genome: 82.0, habitat: 55.0, ecology: 78.0, surrogate: 64.0, ethics_risk: 68.0, cost_musd: 420.0, years: 18.0 },
        Scenario { name: "Passenger pigeon flock".into(), genome: 74.0, habitat: 62.0, ecology: 70.0, surrogate: 71.0, ethics_risk: 52.0, cost_musd: 95.0, years: 11.0 },
        Scenario { name: "Thylacine return".into(), genome: 88.0, habitat: 71.0, ecology: 84.0, surrogate: 58.0, ethics_risk: 61.0, cost_musd: 180.0, years: 13.0 },
        Scenario { name: "Quagga-like zebra".into(), genome: 66.0, habitat: 80.0, ecology: 63.0, surrogate: 90.0, ethics_risk: 38.0, cost_musd: 45.0, years: 7.0 },
        Scenario { name: "Steller sea cow".into(), genome: 41.0, habitat: 35.0, ecology: 76.0, surrogate: 22.0, ethics_risk: 79.0, cost_musd: 650.0, years: 30.0 },
        Scenario { name: "Heath hen revival".into(), genome: 79.0, habitat: 84.0, ecology: 68.0, surrogate: 83.0, ethics_risk: 34.0, cost_musd: 38.0, years: 6.0 }
    ]
}
fn num(obj: &Json, key: &str, lo: f64, hi: f64) -> Result<f64, String> {
    match obj.get(key).and_then(|v| v.as_num()) {
        Some(v) if (lo..=hi).contains(&v) => Ok(v),
        _ => Err(format!("{key} must be a number in [{lo}, {hi}]")),
    }
}
pub fn from_json(root: &Json) -> Result<Vec<Scenario>, String> {
    let arr = root.get("scenarios").and_then(|v| v.as_arr()).ok_or("scenarios must be a list")?;
    if arr.is_empty() { return Err("scenarios must be non-empty".into()); }
    let mut out = Vec::new();
    for item in arr {
        let name = item.get("name").and_then(|v| v.as_str()).filter(|s| !s.trim().is_empty())
            .ok_or("name must be a non-empty string")?.trim().to_string();
        out.push(Scenario { name, genome: num(item, "genome", 0.0, 100.0)?,
            habitat: num(item, "habitat", 0.0, 100.0)?, ecology: num(item, "ecology", 0.0, 100.0)?,
            surrogate: num(item, "surrogate", 0.0, 100.0)?, ethics_risk: num(item, "ethics_risk", 0.0, 100.0)?,
            cost_musd: num(item, "cost_musd", 0.0, 100000.0)?, years: num(item, "years", 0.0, 200.0)? });
    }
    Ok(out)
}
pub fn readiness(s: &Scenario) -> f64 {
    let raw = 0.30 * s.genome + 0.25 * s.habitat + 0.20 * s.ecology
        + 0.15 * s.surrogate + 0.10 * (100.0 - s.ethics_risk);
    (raw * 10.0).round() / 10.0
}
pub fn verdict(s: &Scenario, ready: f64) -> &'static str {
    if s.ethics_risk >= 75.0 { "ethics review first" }
    else if ready >= 70.0 { "contained trial candidate" }
    else if ready >= 50.0 { "research and habitat first" }
    else { "archive and learn" }
}
pub fn analyze(scenarios: &[Scenario]) -> Result<Summary, String> {
    if scenarios.is_empty() { return Err("scenarios must be non-empty".into()); }
    let mut scored: Vec<Scored> = scenarios.iter().map(|s| {
        let r = readiness(s); Scored { scenario: s.clone(), readiness: r, verdict: verdict(s, r) }
    }).collect();
    scored.sort_by(|x, y| y.readiness.partial_cmp(&x.readiness).unwrap()
        .then(x.scenario.name.cmp(&y.scenario.name)));
    let n = scenarios.len() as f64;
    Ok(Summary { count: scenarios.len(),
        avg_readiness: (scored.iter().map(|s| s.readiness).sum::<f64>() / n * 10.0).round() / 10.0,
        avg_ethics: (scenarios.iter().map(|s| s.ethics_risk).sum::<f64>() / n * 10.0).round() / 10.0,
        ethics_flags: scenarios.iter().filter(|s| s.ethics_risk >= 75.0).count(),
        total_cost_musd: scenarios.iter().map(|s| s.cost_musd).sum(),
        best: scored[0].scenario.name.clone(), scored })
}
pub fn to_json(sum: &Summary) -> String {
    let items: Vec<String> = sum.scored.iter().map(|s| format!(
        "{{\"name\":\"{}\",\"meta\":\"{}\",\"detail\":\"{:.0} · {}\",\"score\":{:.1}}}",
        escape(&s.scenario.name), escape(s.verdict), s.scenario.ethics_risk, s.verdict, s.readiness)).collect();
    let rows: Vec<String> = sum.scored.iter().map(|s| format!(
        "{{\"name\":\"{}\",\"readiness\":{:.1},\"ethics_risk\":{:.0},\"cost_musd\":{:.0},\"years\":{:.0},\"verdict\":\"{}\"}}",
        escape(&s.scenario.name), s.readiness, s.scenario.ethics_risk,
        s.scenario.cost_musd, s.scenario.years, s.verdict)).collect();
    format!("{{\"count\":{},\"avg_readiness\":{:.1},\"avg_ethics\":{:.1},\"ethics_flags\":{},\"total_cost_musd\":{:.0},\"best\":\"{}\",\"k1\":\"{}\",\"k2\":\"{:.1}\",\"k3\":\"{:.1}\",\"k4\":\"{}\",\"items\":[{}],\"scenarios\":[{}]}}",
        sum.count, sum.avg_readiness, sum.avg_ethics, sum.ethics_flags, sum.total_cost_musd,
        escape(&sum.best), sum.count, sum.avg_readiness, sum.avg_ethics, sum.ethics_flags,
        items.join(","), rows.join(","))
}
pub fn report(sum: &Summary, lang: &str, demo: bool) -> String {
    let head = match lang { "pt" => "ARA 2087 — Laboratório de Cenários de Desextinção",
        "es" => "ARA 2087 — Laboratorio de Escenarios de Desextinción",
        _ => "ARA 2087 — De-extinction Scenarios Lab" };
    let mut lines = vec![format!("{head}{}", if demo { " (demo, 2026-12-18)" } else { "" })];
    for s in &sum.scored {
        lines.push(format!("- {:<24} readiness {:>5.1}  ethics {:>3.0}  ${:.0}M  {:.0}y  {}",
            s.scenario.name, s.readiness, s.scenario.ethics_risk,
            s.scenario.cost_musd, s.scenario.years, s.verdict));
    }
    lines.push(format!("{} scenarios · avg readiness {:.1} · avg ethics {:.1} · flags {} · total ${:.0}M",
        sum.count, sum.avg_readiness, sum.avg_ethics, sum.ethics_flags, sum.total_cost_musd));
    lines.join("\n")
}
