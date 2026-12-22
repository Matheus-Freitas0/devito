//! WhatsApp Web e Instagram dentro da ilha. Cada um e uma pagina sem moldura, presa a janela da ilha e posta em cima
//! da area que a aba reserva. Essas paginas nao recebem acesso aos comandos do app.
use crate::janelas::{janela, memoria};
use std::{sync::{atomic::{AtomicU32, Ordering::Relaxed}, Mutex}, thread, time::Duration};
use tauri::{webview::NewWindowResponse, window::Color, AppHandle, Emitter, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use windows::Win32::{Foundation::HWND, Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND}, UI::WindowsAndMessaging::{GetAncestor, GetForegroundWindow, GA_ROOTOWNER}};

const PAGINAS: [(&str, &str); 2] = [("whatsapp", "https://web.whatsapp.com/"), ("instagram", "https://www.instagram.com/")];
/// Qual pagina a ilha quer ver agora. A primeira abertura demora, e a pessoa pode ter mudado de ideia.
static QUER: Mutex<Option<&'static str>> = Mutex::new(None);
static CRIANDO: Mutex<()> = Mutex::new(());
/// Muda a cada mostrar ou esconder, para o fechamento por tempo saber se ainda vale.
static VEZ: AtomicU32 = AtomicU32::new(0);
/// Depois desse tempo escondida, a pagina fecha e devolve a memoria. O login continua salvo.
const DESCANSO: Duration = Duration::from_secs(90);

/// A janela da frente e a ilha, uma dessas paginas ou algo aberto por elas (como escolher um arquivo)?
fn em_foco(app: &AppHandle) -> bool {
    let Some(p) = janela(app, "painel").and_then(|p| p.hwnd().ok()).map(|h| HWND(h.0)) else { return false };
    unsafe { let f = GetForegroundWindow(); !f.is_invalid() && (f == p || GetAncestor(f, GA_ROOTOWNER) == p) }
}
/// Esconder a janela que esta com o foco o entrega a um programa qualquer; antes disso, a ilha fica com ele.
fn segurar_foco(app: &AppHandle) { if em_foco(app) { if let Some(p) = janela(app, "painel") { let _ = p.set_focus(); } } }
#[tauri::command]
pub fn social_em_foco(app: AppHandle) -> bool { em_foco(&app) }

/// Links de fora abrem no navegador; a entrada com o Facebook precisa da janelinha dela.
fn fica_no_app(host: &str) -> bool { ["facebook.com", "instagram.com", "whatsapp.com"].iter().any(|d| host == *d || host.strip_suffix(d).is_some_and(|x| x.ends_with('.'))) }

fn criar(app: &AppHandle, id: &'static str, url: &str) -> Result<WebviewWindow, String> {
    let painel = janela(app, "painel").ok_or("a ilha não está aberta")?;
    let mut b = WebviewWindowBuilder::new(app, id, WebviewUrl::External(url.parse().unwrap()))
        .title("Devito").decorations(false).resizable(false).shadow(false).skip_taskbar(true).always_on_top(true).visible(false).focused(false)
        .background_color(Color(17, 18, 22, 255)).parent(&painel).map_err(|e| e.to_string())?
        .on_new_window(|url, _| {
            if url.host_str().is_some_and(fica_no_app) { return NewWindowResponse::Allow; }
            if url.scheme() == "https" { let _ = crate::info::link_abrir(url.into()); }
            NewWindowResponse::Deny
        });
    if id == "whatsapp" { b = b.initialization_script(include_str!("whatsapp.js")); }
    let j = b.build().map_err(|e| e.to_string())?;
    crate::janelas::sem_moldura(&j);
    if let Ok(h) = j.hwnd() {
        let r = DWMWCP_ROUND;
        unsafe { let _ = DwmSetWindowAttribute(HWND(h.0), DWMWA_WINDOW_CORNER_PREFERENCE, &r as *const _ as _, size_of_val(&r) as u32); }
    }
    let a = app.clone();
    j.on_window_event(move |e| if let WindowEvent::Focused(false) = e {
        // O foco leva um instante para chegar na proxima janela.
        let a = a.clone();
        thread::spawn(move || { thread::sleep(Duration::from_millis(150)); if QUER.lock().unwrap().is_some() && !em_foco(&a) { let _ = a.emit_to("painel", "social-fora", ()); } });
    });
    Ok(j)
}

/// `area` e o retangulo reservado na ilha: x, y, largura e altura em pixels logicos.
#[tauri::command(async)]
pub fn social_mostrar(app: AppHandle, qual: String, area: [f64; 4]) -> Result<(), String> {
    let &(id, url) = PAGINAS.iter().find(|p| p.0 == qual).ok_or("página desconhecida")?;
    if area[2] < 100.0 || area[3] < 100.0 { return Err("A ilha não tem espaço para a página.".into()); }
    *QUER.lock().unwrap() = Some(id);
    VEZ.fetch_add(1, Relaxed);
    segurar_foco(&app);
    for (outro, _) in PAGINAS.iter().filter(|p| p.0 != id) { if let Some(j) = janela(&app, outro) { let _ = j.hide(); memoria(&j, true); } }
    let j = { let _um = CRIANDO.lock().unwrap(); match janela(&app, id) { Some(j) => j, None => criar(&app, id, url)? } };
    if *QUER.lock().unwrap() != Some(id) { return Ok(()); }
    let p = janela(&app, "painel").ok_or("a ilha não está aberta")?;
    let (o, s) = (p.outer_position().map_err(|e| e.to_string())?, p.scale_factor().map_err(|e| e.to_string())?);
    let px = |v: f64| (v * s).round() as i32;
    j.set_size(PhysicalSize::new(px(area[2]) as u32, px(area[3]) as u32)).map_err(|e| e.to_string())?;
    j.set_position(PhysicalPosition::new(o.x + px(area[0]), o.y + px(area[1]))).map_err(|e| e.to_string())?;
    memoria(&j, false);
    j.show().map_err(|e| e.to_string())?;
    j.set_focus().map_err(|e| e.to_string())
}

#[tauri::command]
pub fn social_esconder(app: AppHandle) {
    *QUER.lock().unwrap() = None;
    let vez = VEZ.fetch_add(1, Relaxed) + 1;
    segurar_foco(&app);
    let mut havia = false;
    for (id, _) in PAGINAS { if let Some(j) = janela(&app, id) { havia = true; let _ = j.hide(); memoria(&j, true); } }
    if havia {
        thread::spawn(move || {
            thread::sleep(DESCANSO);
            if VEZ.load(Relaxed) == vez { for (id, _) in PAGINAS { if let Some(j) = janela(&app, id) { let _ = j.destroy(); } } }
        });
    }
}

/// Atalho do teclado: a ilha abre na conversa, ou recolhe se ela ja estiver aberta.
pub fn pedir(app: &AppHandle, qual: &str) { crate::janelas::abrir(app, "social", qual); }

/// Quantas mensagens estao marcadas no WhatsApp. Com `cor`, tambem abre ou fecha a lista. Da pagina so se aceita um numero.
#[tauri::command(async)]
pub fn social_marcadas(app: AppHandle, cor: Option<String>) -> Option<u32> {
    if cor.as_deref().is_some_and(|c| !cor_valida(c)) { return None; }
    let j = janela(&app, "whatsapp")?;
    let (tx, rx) = std::sync::mpsc::channel();
    let c = cor.map(|c| format!("\"{c}\"")).unwrap_or_default();
    j.eval_with_callback(format!("window.__devitoMarcas ? window.__devitoMarcas({c}) : null"), move |r| { let _ = tx.send(r); }).ok()?;
    rx.recv_timeout(Duration::from_secs(3)).ok()?.parse().ok()
}
fn cor_valida(c: &str) -> bool { c.len() == 7 && c.starts_with('#') && c[1..].bytes().all(|b| b.is_ascii_hexdigit()) }

#[cfg(test)]
mod testes {
    #[test]
    fn so_cor_entra_na_pagina() {
        assert!(super::cor_valida("#1d7fEc"));
        for c in ["", "red", "#1d7fe", "#1d7fec\"", "#\");x()"] { assert!(!super::cor_valida(c), "{c}"); }
    }
    #[test]
    fn so_as_paginas_delas_ficam_no_app() {
        for h in ["facebook.com", "www.facebook.com", "web.whatsapp.com"] { assert!(super::fica_no_app(h)); }
        for h in ["notfacebook.com", "facebook.com.golpe.net", "youtube.com"] { assert!(!super::fica_no_app(h)); }
    }
}
