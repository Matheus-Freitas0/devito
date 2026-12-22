//! Avisos dos lembretes e desligamento programado.
use crate::dados;
use serde_json::{json, Value};
use std::{os::windows::process::CommandExt, process::Command, thread, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::AppHandle;
use tauri_plugin_notification::NotificationExt;

pub fn vigiar(app: AppHandle) {
    thread::spawn(move || loop {
        if let Err(e) = avisar(&app) { eprintln!("lembretes: {e}"); }
        thread::sleep(Duration::from_secs(20));
    });
}

fn avisar(app: &AppHandle) -> Result<(), String> {
    let l = dados::dados_ler(app.clone(), "rotina".into())?;
    let Some(l) = l.as_array() else { return Ok(()) };
    let agora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_millis() as i64;
    let antes = dados::dados_ler(app.clone(), "avisados".into())?;
    let antes = antes.as_array().cloned().unwrap_or_default();
    // A chave junta id e horario: mudar o horario faz avisar de novo.
    let chave = |i: &Value| json!(format!("{}@{}", i["id"], i["quando"]));
    let mut novos: Vec<Value> = antes.iter().filter(|c| l.iter().any(|i| chave(i) == **c)).cloned().collect();
    for i in l {
        let vencido = i["quando"].as_i64().is_some_and(|q| q <= agora);
        if vencido && i["feito"] != json!(true) && !novos.contains(&chave(i)) {
            app.notification().builder().title("Lembrete").body(i["texto"].as_str().unwrap_or("")).show().map_err(|e| e.to_string())?;
            novos.push(chave(i));
        }
    }
    if novos != antes { dados::dados_salvar(app.clone(), "avisados".into(), Value::Array(novos))?; }
    Ok(())
}

#[tauri::command]
pub fn desligar(minutos: Option<u32>) -> Result<(), String> {
    let mut c = Command::new("shutdown");
    match minutos {
        Some(m) if (1..=1440).contains(&m) => c.args(["/s", "/t", &(m * 60).to_string(), "/c", "O Devito vai desligar o PC no horário que você programou."]),
        Some(_) => return Err("Escolha entre 1 minuto e 24 horas.".into()),
        None => c.arg("/a"),
    };
    match c.creation_flags(0x0800_0000).status() {
        Ok(s) if s.success() => Ok(()),
        Ok(_) if minutos.is_none() => Err("Não havia desligamento programado.".into()),
        _ => Err("O Windows não aceitou. Talvez já exista um desligamento programado.".into()),
    }
}
