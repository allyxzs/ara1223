use ara1223::json;
use ara1223::nucleo::{assist, result_json, DEMO_JSON};
use ara1223::{grafico, web};
#[test]
fn demo_queue_priorities() {
    let demo = json::parse(DEMO_JSON).unwrap();
    let (actions, notes) = assist(&demo, "en").unwrap();
    assert_eq!(actions.len(), 8);
    assert_eq!(actions.iter().filter(|a| a.priority == 1).count(), 3);
    assert_eq!(actions[0].priority, 1);
    assert!(notes.contains(&"rec_urgent".to_string()));
}
#[test]
fn action_rules() {
    let demo = json::parse(DEMO_JSON).unwrap();
    let (actions, _) = assist(&demo, "en").unwrap();
    let by_id = |id: &str| actions.iter().find(|a| a.id == id).unwrap().action.as_str();
    assert_eq!(by_id("D1"), "arriving_soon"); assert_eq!(by_id("D2"), "reschedule");
    assert_eq!(by_id("D3"), "apologize_delay"); assert_eq!(by_id("D4"), "prepare_label");
    assert_eq!(by_id("D5"), "thank_you"); assert_eq!(by_id("D6"), "on_the_way");
    assert_eq!(by_id("D8"), "status_update");
}
#[test]
fn messages_in_three_languages() {
    let demo = json::parse(DEMO_JSON).unwrap();
    for (lang, needle) in [("en", "Hi Ana"), ("pt", "Olá Ana"), ("es", "Hola Ana")] {
        let (actions, _) = assist(&demo, lang).unwrap();
        assert!(actions.iter().any(|a| a.message.contains(needle)), "{}", lang);
    }
}
#[test]
fn result_json_metrics() {
    let demo = json::parse(DEMO_JSON).unwrap();
    let v = result_json(&demo, "pt").unwrap();
    let m = v.get("metrics").unwrap();
    assert_eq!(m.get("total").unwrap().as_f64(), Some(8.0));
    assert_eq!(m.get("urgent").unwrap().as_f64(), Some(3.0));
    assert_eq!(m.get("tasks").unwrap().as_f64(), Some(2.0));
}
#[test]
fn invalid_input_errors() {
    assert!(assist(&json::parse("[]").unwrap(), "en").is_err());
    assert!(json::parse("{bad").is_err());
}
#[test]
fn chart_deterministic() {
    assert_eq!(grafico::grafico(), grafico::grafico());
    assert!(grafico::grafico().contains("<svg"));
}
#[test]
fn page_trilingual_equivalent_keys() {
    for s in ["data-lang=\"en\"", "data-lang=\"pt\"", "data-lang=\"es\"", "localStorage", "||\"en\""] {
        assert!(web::PAGINA.contains(s), "{}", s);
    }
    for key in ["run", "demo", "results", "notes", "details", "input", "ready", "error", "local", "honest", "subtitle", "total", "urgent", "messages", "tasks", "arriving_soon", "reschedule", "apologize_delay", "prepare_label", "on_the_way", "thank_you", "status_update", "rec_urgent", "rec_review", "rec_ok", "limit", "title", "slogan", "hero"] {
        let needle = format!("\"{}\":", key);
        assert_eq!(web::PAGINA.matches(&needle).count(), 3, "key {}", key);
    }
}
#[test]
fn readmes_linked() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let t = std::fs::read_to_string(f).unwrap();
        for link in ["README.pt-BR.md", "README.es.md", "assets/demo.gif", "assets/print.png", "assets/grafico.svg"] {
            assert!(t.contains(link), "{} {}", f, link);
        }
    }
}
