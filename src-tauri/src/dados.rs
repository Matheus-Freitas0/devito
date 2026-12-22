//! Guarda as informacoes do usuario em arquivos JSON na pasta do app, so neste PC.
use serde_json::Value;
use std::{fs, path::PathBuf};
use tauri::Manager;

/// Pasta do app. Numa versao de teste, DEVITO_PASTA aponta outra, para o teste nunca mexer no que e do usuario.
pub fn pasta(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    #[cfg(debug_assertions)]
    if let Some(p) = std::env::var_os("DEVITO_PASTA") { return Ok(p.into()); }
    app.path().app_data_dir().map_err(|e| e.to_string())
}

fn caminho(app: &tauri::AppHandle, nome: &str) -> Result<PathBuf, String> {
    if nome.is_empty() || !nome.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
        return Err("nome de dados inválido".into());
    }
    let d = pasta(app)?.join("dados");
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join(format!("{nome}.json")))
}

#[tauri::command]
pub fn dados_ler(app: tauri::AppHandle, nome: String) -> Result<Value, String> {
    match fs::read_to_string(caminho(&app, &nome)?) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| format!("{nome}: arquivo ilegível ({e})")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Value::Null),
        Err(e) => Err(e.to_string()),
    }
}

/// Escreve primeiro num arquivo temporario: uma queda de energia nao apaga o que ja existia.
#[tauri::command]
pub fn dados_salvar(app: tauri::AppHandle, nome: String, valor: Value) -> Result<(), String> {
    let p = caminho(&app, &nome)?;
    let t = p.with_extension("tmp");
    fs::write(&t, serde_json::to_vec_pretty(&valor).unwrap()).map_err(|e| e.to_string())?;
    fs::rename(&t, &p).map_err(|e| e.to_string())
}
