//! Modo jogo, tradutor da selecao e inicio com o Windows.
use crate::{area, copias, dados, janelas, menu};
use serde_json::{json, Value};
use std::{os::windows::process::CommandExt, process::Command, thread, time::Duration};
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;
use windows::Win32::UI::Input::KeyboardAndMouse::*;

fn powercfg(a: &[&str]) -> Result<String, String> {
    let o = Command::new("powercfg").args(a).creation_flags(0x0800_0000).output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).into_owned()) } else { Err("O Windows não aceitou esse plano de energia.".into()) }
}
fn guid(t: &str) -> Option<&str> { t.split_whitespace().find(|p| p.len() == 36 && p.matches('-').count() == 4) }

#[tauri::command]
pub fn jogo_ligado(app: AppHandle) -> Result<bool, String> { Ok(dados::dados_ler(app, "jogo".into())?.is_string()) }

/// Guarda o plano de energia atual e volta exatamente para ele ao desligar.
#[tauri::command(async)]
pub fn jogo(app: AppHandle, ligar: bool) -> Result<(), String> {
    const ALTO: &str = "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c";
    let antes = dados::dados_ler(app.clone(), "jogo".into())?;
    if ligar && !antes.is_string() {
        let t = powercfg(&["/getactivescheme"])?;
        let g = guid(&t).ok_or("não consegui ler o plano de energia atual")?;
        powercfg(&["/setactive", ALTO]).map_err(|_| "Este PC não tem o plano Alto desempenho.")?;
        dados::dados_salvar(app.clone(), "jogo".into(), json!(g))?;
        janelas::mostrar_barra(&app, false);
    } else if !ligar {
        if let Some(g) = antes.as_str() { powercfg(&["/setactive", g])?; }
        dados::dados_salvar(app.clone(), "jogo".into(), Value::Null)?;
        janelas::mostrar_barra(&app, true);
    }
    Ok(())
}

#[tauri::command]
pub fn inicio_ligado(app: AppHandle) -> Result<bool, String> { app.autolaunch().is_enabled().map_err(|e| e.to_string()) }
#[tauri::command]
pub fn inicio(app: AppHandle, ligar: bool) -> Result<(), String> {
    let a = app.autolaunch();
    if ligar { a.enable() } else { a.disable() }.map_err(|e| e.to_string())
}

/// O app se chamava Topo. Quem tinha ligado a abertura com o Windows continua com ela, agora no exe novo.
pub fn migrar_inicio(app: &AppHandle) {
    let Ok(run) = winreg::RegKey::predef(winreg::enums::HKEY_CURRENT_USER).open_subkey_with_flags(r"Software\Microsoft\Windows\CurrentVersion\Run", winreg::enums::KEY_READ | winreg::enums::KEY_SET_VALUE) else { return };
    if run.get_value::<String, _>("Topo").is_ok() && run.delete_value("Topo").is_ok() { let _ = app.autolaunch().enable(); }
    // Instalado em outro lugar, ou aberto antes de uma copia de teste: o Windows deve abrir este programa, nao o antigo.
    if cfg!(debug_assertions) { return; }
    let (Ok(v), Ok(eu)) = (run.get_value::<String, _>("Devito"), std::env::current_exe()) else { return };
    if aponta_para_outro(&v, &eu.to_string_lossy()) { let _ = app.autolaunch().enable(); }
}
fn aponta_para_outro(valor: &str, eu: &str) -> bool { !valor.trim_start_matches('"').to_lowercase().starts_with(&eu.to_lowercase()) }
#[cfg(test)]
#[test]
fn inicio_aponta_para_este_programa() {
    let eu = r"C:\Users\ana\AppData\Local\Devito\devito.exe";
    assert!(!aponta_para_outro(&format!("\"{eu}\""), eu) && !aponta_para_outro(&format!("{} --x", eu.to_uppercase()), eu));
    assert!(aponta_para_outro(r#""C:\teste\devito.exe""#, eu));
}

/// Copia o texto selecionado, devolve a area de transferencia ao que era (texto, imagem ou arquivos) e mostra no tradutor.
pub fn traduzir_selecao(app: AppHandle) {
    thread::spawn(move || {
        menu::esperar_alt();
        let antes = match area::guardar() { Ok(a) => a, Err(e) => { let _ = janelas::notificar(app, "Tradutor".into(), e); return; } };
        copias::pausar(true);
        let mut c = arboard::Clipboard::new().ok();
        if let Some(c) = c.as_mut() { if !antes.is_empty() { let _ = c.clear(); } }
        menu::combinar(&[VK_CONTROL, VIRTUAL_KEY('C' as u16)]);
        thread::sleep(Duration::from_millis(220));
        let t = c.as_mut().and_then(|c| c.get_text().ok()).unwrap_or_default();
        if !antes.is_empty() { if let Err(e) = area::devolver(&antes) { eprintln!("área de transferência: {e}"); } }
        copias::pausar(false);
        janelas::abrir(&app, "traduzir", &t);
    });
}

