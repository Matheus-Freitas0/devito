//! Informacoes do PC, plano de energia, bloquear e desligar, e gravacao de tela.
use serde_json::{json, Value};
use std::{io::Write, os::windows::process::CommandExt, process::Command};
use tauri::{AppHandle, Manager};
use winreg::{enums::*, RegKey};

const SEM_JANELA: u32 = 0x0800_0000;

/// Nome do usuario, do PC, versao do Windows e placa de video. Le so o registro, nada sai do PC.
#[tauri::command]
pub fn sistema_info() -> Value {
    let lm = RegKey::predef(HKEY_LOCAL_MACHINE);
    let v = lm.open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion").ok();
    let le = |k: &str| v.as_ref().and_then(|v| v.get_value::<String, _>(k).ok()).unwrap_or_default();
    let build: u32 = le("CurrentBuild").parse().unwrap_or(0);
    // O registro ainda diz "Windows 10" no 11; o numero da versao e que separa.
    let nome = le("ProductName").replace("Windows 10", if build >= 22000 { "Windows 11" } else { "Windows 10" });
    let mut gpus = vec![];
    if let Ok(c) = lm.open_subkey(r"SYSTEM\CurrentControlSet\Control\Class\{4d36e968-e325-11ce-bfc1-08002be10318}") {
        for k in c.enum_keys().flatten().filter(|k| k.len() == 4) {
            if let Ok(d) = c.open_subkey(&k).and_then(|s| s.get_value::<String, _>("DriverDesc")) {
                if !d.contains("Basic") && !gpus.contains(&d) { gpus.push(d); }
            }
        }
    }
    json!({
        "usuario": std::env::var("USERNAME").unwrap_or_default(),
        "pc": std::env::var("COMPUTERNAME").unwrap_or_default(),
        "windows": format!("{} {}", nome, le("DisplayVersion")).trim().to_string(),
        "gpu": gpus.first().cloned().unwrap_or_default(),
    })
}

const PLANOS: [(&str, &str); 3] = [
    ("desempenho", "8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c"),
    ("equilibrado", "381b4222-f694-41f0-9685-ff5bb260df2e"),
    ("economia", "a1841308-3334-4863-ab9e-f6f5bc3b3e1e"),
];
fn powercfg(a: &[&str]) -> Result<String, String> {
    let o = Command::new("powercfg").args(a).creation_flags(SEM_JANELA).output().map_err(|e| e.to_string())?;
    if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).to_lowercase()) } else { Err("powercfg falhou".into()) }
}
#[tauri::command]
pub fn energia_plano() -> Result<String, String> {
    let t = powercfg(&["/getactivescheme"])?;
    Ok(PLANOS.iter().find(|p| t.contains(p.1)).map(|p| p.0).unwrap_or("outro").into())
}
#[tauri::command]
pub fn energia_definir(plano: String) -> Result<(), String> {
    let g = PLANOS.iter().find(|p| p.0 == plano).ok_or("plano desconhecido")?.1;
    powercfg(&["/setactive", g]).map(|_| ()).map_err(|_| "Este PC não tem esse plano de energia. Alguns notebooks só têm o Equilibrado.".into())
}

#[tauri::command]
pub fn pc_bloquear() -> Result<(), String> { unsafe { windows::Win32::System::Shutdown::LockWorkStation() }.map_err(|e| e.to_string()) }

#[tauri::command]
pub fn pc_desligar(acao: String) -> Result<(), String> {
    match acao.as_str() {
        "desligar" | "reiniciar" => {
            let f = if acao == "desligar" { "/s" } else { "/r" };
            Command::new("shutdown").args([f, "/t", "0"]).creation_flags(SEM_JANELA).spawn().map(|_| ()).map_err(|e| e.to_string())
        }
        "suspender" => {
            let ok = unsafe { windows::Win32::System::Power::SetSuspendState(false, false, false) };
            if ok { Ok(()) } else { Err("O Windows não deixou suspender agora.".into()) }
        }
        _ => Err("ação desconhecida".into()),
    }
}

/// Pasta Videos\Devito. O nome do arquivo vem da pagina, mas so letras, numeros, - e _ passam.
fn pasta_videos(app: &AppHandle) -> Result<std::path::PathBuf, String> {
    let d = app.path().video_dir().map_err(|e| e.to_string())?.join("Devito");
    std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d)
}
fn arquivo(app: &AppHandle, nome: &str) -> Result<std::path::PathBuf, String> {
    let limpo: String = nome.chars().filter(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_')).take(60).collect();
    if limpo.is_empty() { return Err("nome inválido".into()); }
    // O nome vem com a extensao: so .webm e .mp4 passam.
    let ext = if nome.ends_with(".mp4") { "mp4" } else { "webm" };
    let limpo = limpo.trim_end_matches("mp4").trim_end_matches("webm").to_string();
    Ok(pasta_videos(app)?.join(format!("{limpo}.{ext}")))
}
/// Recebe a gravacao aos pedacos, em bytes, para nao segurar o video inteiro na memoria.
#[tauri::command]
pub fn gravacao_parte(app: AppHandle, request: tauri::ipc::Request<'_>) -> Result<(), String> {
    let nome = request.headers().get("nome").and_then(|v| v.to_str().ok()).ok_or("falta o nome")?;
    let tauri::ipc::InvokeBody::Raw(b) = request.body() else { return Err("esperava bytes".into()) };
    let mut f = std::fs::OpenOptions::new().create(true).append(true).open(arquivo(&app, nome)?).map_err(|e| e.to_string())?;
    f.write_all(b).map_err(|e| e.to_string())
}
#[tauri::command]
pub fn gravacao_fim(app: AppHandle, nome: String, abrir: bool) -> Result<String, String> {
    let a = arquivo(&app, &nome)?;
    if abrir { let _ = Command::new("explorer").arg("/select,").arg(&a).spawn(); }
    crate::avisos::avisar(&app, crate::avisos::Aviso::gravacao(&a.file_name().unwrap_or_default().to_string_lossy()));
    Ok(a.display().to_string())
}

/// As ultimas gravacoes da pasta Videos\Devito, mais novas primeiro.
#[tauri::command]
pub fn gravacoes(app: AppHandle) -> Result<Value, String> {
    let mut l: Vec<_> = std::fs::read_dir(pasta_videos(&app)?).map_err(|e| e.to_string())?.flatten()
        .filter(|e| e.path().extension().is_some_and(|x| x == "webm" || x == "mp4"))
        .filter_map(|e| { let m = e.metadata().ok()?; let t = m.modified().ok()?.duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u64; Some((t, e.file_name().to_string_lossy().into_owned(), m.len())) })
        .collect();
    l.sort_by(|a, b| b.0.cmp(&a.0));
    Ok(json!(l.into_iter().take(12).map(|(t, n, b)| json!({ "nome": n, "quando": t, "bytes": b })).collect::<Vec<_>>()))
}
/// Abre uma gravacao (ou a pasta, sem nome) no programa padrao do Windows.
#[tauri::command]
pub fn gravacao_abrir(app: AppHandle, nome: Option<String>) -> Result<(), String> {
    let d = pasta_videos(&app)?;
    let alvo = match nome { Some(n) => { let a = arquivo(&app, &n)?; if !a.exists() { return Err("não achei o vídeo".into()); } a } None => d };
    Command::new("explorer").arg(&alvo).spawn().map(|_| ()).map_err(|e| e.to_string())
}

const PERS: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";
const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
fn dword(k: &str, v: &str) -> Option<u32> { RegKey::predef(HKEY_CURRENT_USER).open_subkey(k).ok()?.get_value(v).ok() }
/// Visual do Windows: modo escuro, transparencia, cor na barra e icones no centro. So le o registro do usuario.
#[tauri::command]
pub fn windows_visual() -> Value {
    json!({
        "escuro": dword(PERS, "AppsUseLightTheme") == Some(0),
        "transparencia": dword(PERS, "EnableTransparency") != Some(0),
        "cor_barra": dword(PERS, "ColorPrevalence") == Some(1),
        "centro": dword(ADV, "TaskbarAl") != Some(0),
    })
}
/// Muda uma opcao de visual do Windows (so do usuario atual, sem pedir permissao) e avisa os programas.
#[tauri::command]
pub fn windows_visual_definir(opcao: String, ligado: bool) -> Result<(), String> {
    let hk = RegKey::predef(HKEY_CURRENT_USER);
    let pos = |k: &str| hk.create_subkey(k).map(|(k, _)| k).map_err(|e| e.to_string());
    let v = ligado as u32;
    match opcao.as_str() {
        "escuro" => { let k = pos(PERS)?; k.set_value("AppsUseLightTheme", &(1 - v)).map_err(|e| e.to_string())?; k.set_value("SystemUsesLightTheme", &(1 - v)).map_err(|e| e.to_string())?; }
        "transparencia" => pos(PERS)?.set_value("EnableTransparency", &v).map_err(|e| e.to_string())?,
        "cor_barra" => pos(PERS)?.set_value("ColorPrevalence", &v).map_err(|e| e.to_string())?,
        "centro" => pos(ADV)?.set_value("TaskbarAl", &v).map_err(|e| e.to_string())?,
        _ => return Err("opção desconhecida".into()),
    }
    use windows::Win32::{Foundation::*, UI::WindowsAndMessaging::*};
    for aviso in ["ImmersiveColorSet", "TraySettings"] {
        let w: Vec<u16> = aviso.encode_utf16().chain([0]).collect();
        unsafe { let _ = SendMessageTimeoutW(HWND_BROADCAST, WM_SETTINGCHANGE, WPARAM(0), LPARAM(w.as_ptr() as isize), SMTO_ABORTIFHUNG, 200, None); }
    }
    Ok(())
}
