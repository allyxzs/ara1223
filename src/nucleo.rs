//! Turns delivery statuses into a prioritized queue of drafted messages/tasks.
use crate::json::Value;
pub const DEMO_JSON: &str = "[{\"id\": \"D1\", \"customer\": \"Ana\", \"status\": \"out_for_delivery\", \"eta_min\": 9}, {\"id\": \"D2\", \"customer\": \"Bruno\", \"status\": \"failed\", \"eta_min\": 0}, {\"id\": \"D3\", \"customer\": \"Carla\", \"status\": \"delayed\", \"eta_min\": 55}, {\"id\": \"D4\", \"customer\": \"Diego\", \"status\": \"pending\", \"eta_min\": 180}, {\"id\": \"D5\", \"customer\": \"Elisa\", \"status\": \"delivered\", \"eta_min\": 0}, {\"id\": \"D6\", \"customer\": \"Fabio\", \"status\": \"out_for_delivery\", \"eta_min\": 42}, {\"id\": \"D7\", \"customer\": \"Gabi\", \"status\": \"pending\", \"eta_min\": 240}, {\"id\": \"D8\", \"customer\": \"Heitor\", \"status\": \"unknown\", \"eta_min\": 90}]";
#[derive(Debug, Clone)]
pub struct Action { pub id: String, pub customer: String, pub action: String,
    pub priority: u8, pub eta_min: f64, pub message: String }
fn template(action: &str, lang: &str, customer: &str, id: &str, eta: f64) -> String {
    let eta = eta.round() as i64;
    match (lang, action) {
        ("pt", "arriving_soon") => format!("Olá {customer}! Sua entrega {id} chega em cerca de {eta} min. Pode receber?"),
        ("pt", "on_the_way") => format!("Olá {customer}! Sua entrega {id} está a caminho (ETA ~{eta} min)."),
        ("pt", "reschedule") => format!("Olá {customer}, não conseguimos entregar {id}. Qual o melhor horário para reagendar?"),
        ("pt", "apologize_delay") => format!("Olá {customer}, desculpe o atraso da entrega {id}; nova previsão: ~{eta} min."),
        ("pt", "thank_you") => format!("Obrigado, {customer}! Entrega {id} concluída. Avalie quando puder."),
        ("pt", "prepare_label") => format!("Tarefa interna: preparar etiqueta e separar a entrega {id} de {customer}."),
        ("pt", _) => format!("Olá {customer}! Atualização da entrega {id}: em processamento."),
        ("es", "arriving_soon") => format!("¡Hola {customer}! Su entrega {id} llega en unos {eta} min. ¿Puede recibirla?"),
        ("es", "on_the_way") => format!("¡Hola {customer}! Su entrega {id} está en camino (ETA ~{eta} min)."),
        ("es", "reschedule") => format!("Hola {customer}, no pudimos entregar {id}. ¿Cuál es el mejor horario para reprogramar?"),
        ("es", "apologize_delay") => format!("Hola {customer}, disculpe el retraso de la entrega {id}; nueva previsión: ~{eta} min."),
        ("es", "thank_you") => format!("¡Gracias, {customer}! Entrega {id} completada. Califique cuando pueda."),
        ("es", "prepare_label") => format!("Tarea interna: preparar etiqueta y separar la entrega {id} de {customer}."),
        ("es", _) => format!("¡Hola {customer}! Actualización de la entrega {id}: en procesamiento."),
        (_, "arriving_soon") => format!("Hi {customer}! Your delivery {id} arrives in about {eta} min. Can you receive it?"),
        (_, "on_the_way") => format!("Hi {customer}! Your delivery {id} is on the way (ETA ~{eta} min)."),
        (_, "reschedule") => format!("Hi {customer}, we could not deliver {id}. What time works best to reschedule?"),
        (_, "apologize_delay") => format!("Hi {customer}, sorry for the delay on delivery {id}; new ETA ~{eta} min."),
        (_, "thank_you") => format!("Thank you, {customer}! Delivery {id} is complete. Please rate it when you can."),
        (_, "prepare_label") => format!("Internal task: print the label and pick delivery {id} for {customer}."),
        _ => format!("Hi {customer}! Update on delivery {id}: being processed."),
    }
}
pub fn assist(input: &Value, lang: &str) -> Result<(Vec<Action>, Vec<String>), String> {
    let list = input.as_arr().or_else(|| input.get("deliveries").and_then(|v| v.as_arr()))
        .ok_or("expected a non-empty array of deliveries")?;
    if list.is_empty() { return Err("expected a non-empty array of deliveries".into()); }
    let lang = if ["en", "pt", "es"].contains(&lang) { lang } else { "en" };
    let mut actions = Vec::new();
    for d in list {
        let id = d.get("id").and_then(|v| v.as_str()).unwrap_or("?").to_string();
        let customer = d.get("customer").and_then(|v| v.as_str()).unwrap_or("customer").to_string();
        let status = d.get("status").and_then(|v| v.as_str()).unwrap_or("");
        let eta = d.get("eta_min").and_then(|v| v.as_f64()).unwrap_or(0.0);
        if eta < 0.0 { return Err("invalid eta_min".into()); }
        let (action, priority) = match status {
            "delivered" => ("thank_you", 3),
            "failed" => ("reschedule", 1),
            "delayed" => ("apologize_delay", 1),
            "out_for_delivery" if eta <= 15.0 => ("arriving_soon", 1),
            "out_for_delivery" => ("on_the_way", 2),
            "pending" => ("prepare_label", 2),
            _ => ("status_update", 3),
        };
        actions.push(Action { message: template(action, lang, &customer, &id, eta),
            id, customer, action: action.into(), priority, eta_min: eta });
    }
    actions.sort_by(|x, y| x.priority.cmp(&y.priority)
        .then(x.eta_min.partial_cmp(&y.eta_min).unwrap()).then(x.id.cmp(&y.id)));
    let urgent = actions.iter().filter(|a| a.priority == 1).count();
    let mut notes = vec!["rec_review".to_string()];
    notes.insert(0, if urgent > 0 { "rec_urgent".into() } else { "rec_ok".into() });
    Ok((actions, notes))
}
pub fn result_json(input: &Value, lang: &str) -> Result<Value, String> {
    let (actions, notes) = assist(input, lang)?;
    let urgent = actions.iter().filter(|a| a.priority == 1).count();
    let messages = actions.iter().filter(|a| a.action != "prepare_label").count();
    let tasks = actions.len() - messages;
    let items = actions.iter().map(|a| Value::Obj(vec![
        ("id".into(), Value::Str(a.id.clone())), ("customer".into(), Value::Str(a.customer.clone())),
        ("action".into(), Value::Str(a.action.clone())), ("priority".into(), Value::Num(a.priority as f64)),
        ("eta_min".into(), Value::Num(a.eta_min)), ("message".into(), Value::Str(a.message.clone())),
    ])).collect();
    Ok(Value::Obj(vec![
        ("ok".into(), Value::Bool(true)),
        ("metrics".into(), Value::Obj(vec![
            ("total".into(), Value::Num(actions.len() as f64)),
            ("urgent".into(), Value::Num(urgent as f64)),
            ("messages".into(), Value::Num(messages as f64)),
            ("tasks".into(), Value::Num(tasks as f64)),
        ])),
        ("items".into(), Value::Arr(items)),
        ("notes".into(), Value::Arr(notes.into_iter().map(Value::Str).collect())),
    ]))
}
