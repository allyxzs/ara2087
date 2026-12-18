use ara2087::grafico::chart_svg;
use ara2087::json;
use ara2087::nucleo::{analyze, demo, from_json, readiness, to_json, verdict};
use ara2087::web::PAGE;

#[test]
fn demo_summary() {
    let s = analyze(&demo()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.ethics_flags, 1);
    assert_eq!(s.total_cost_musd, 1428.0);
    assert_eq!(s.best, "Heath hen revival");
}
#[test]
fn readiness_and_verdicts() {
    let d = demo();
    assert!((readiness(&d[5]) - 77.4).abs() < 0.11);
    assert_eq!(verdict(&d[4], readiness(&d[4])), "ethics review first");
    assert_eq!(verdict(&d[5], readiness(&d[5])), "contained trial candidate");
    assert_eq!(verdict(&d[0], readiness(&d[0])), "research and habitat first");
}
#[test]
fn json_roundtrip_and_errors() {
    let text = std::fs::read_to_string("exemplo/cenarios.json").unwrap();
    let parsed = json::parse(&text).unwrap();
    assert_eq!(from_json(&parsed).unwrap().len(), 6);
    assert!(json::parse("{bad").is_err());
    assert!(from_json(&json::parse("{\"scenarios\":[]}").unwrap()).is_err());
    let bad = "{\"scenarios\":[{\"name\":\"x\",\"genome\":101,\"habitat\":1,\"ecology\":1,\"surrogate\":1,\"ethics_risk\":1,\"cost_musd\":1,\"years\":1}]}";
    assert!(from_json(&json::parse(bad).unwrap()).is_err());
}
#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo()), chart_svg(&demo()));
    assert!(chart_svg(&demo()).contains("Heath hen revival"));
}
#[test]
fn trilingual_page() {
    for needle in ["\"en\":", "\"pt\":", "\"es\":", "localStorage", "ara2087-lang",
                   "data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\""] {
        assert!(PAGE.contains(needle), "{needle}");
    }
    for key in ["title", "subtitle", "hero", "indicators", "cards", "analyze", "limits"] {
        assert_eq!(PAGE.matches(&format!("\"{key}\":")).count(), 3, "{key}");
    }
}
#[test]
fn readmes_link_each_other() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif"] {
            assert!(txt.contains(link), "{f} {link}");
        }
    }
}
#[test]
fn api_json_shape() {
    let s = analyze(&demo()).unwrap();
    let j = to_json(&s);
    assert!(j.contains("\"count\":6"));
    assert!(j.contains("\"items\""));
    assert!(json::parse(&j).is_ok());
}
#[test]
fn sorted_by_readiness() {
    let s = analyze(&demo()).unwrap();
    for w in s.scored.windows(2) { assert!(w[0].readiness >= w[1].readiness); }
}
