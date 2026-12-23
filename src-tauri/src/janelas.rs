//! O painel: uma pagina que so existe enquanto e usada. Fechado por um tempo, o navegador inteiro sai da memoria.
//! O que fica sempre na tela (capsula, cartao e roda) e desenhado em Rust: ilha.rs e roda.rs.
use crate::ilha::{pedir, Pedido};
use serde_json::Value;
use std::{sync::{atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering::Relaxed}, Mutex}, thread, time::Duration};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder, WindowEvent};
use windows::Win32::{Foundation::*, Graphics::{Dwm::{DwmSetWindowAttribute, DWMWA_TRANSITIONS_FORCEDISABLED}, Gdi::*}, UI::{Shell::{DefSubclassProc, SetWindowSubclass}, WindowsAndMessaging::*}};

/// A pessoa ocultou a ilha. Ela so volta quando a pessoa pedir.
pub static ESCONDIDA: AtomicBool = AtomicBool::new(false);
/// A aba que vai aparecer e a Visao geral: o esqueleto da ilha imita os blocos dela.
pub static NA_GERAL: AtomicBool = AtomicBool::new(true);
/// O que esta no disco, para a primeira abertura depois de ligar o PC. So grava quando muda.
static GERAL_NO_DISCO: AtomicBool = AtomicBool::new(true);
pub fn lembrar_aba(app: &AppHandle) {
    let g = crate::dados::dados_ler(app.clone(), "aba".into()).ok().and_then(|v| v["geral"].as_bool()).unwrap_or(true);
    NA_GERAL.store(g, Relaxed); GERAL_NO_DISCO.store(g, Relaxed);
}
/// O painel esta na frente da pessoa.
static ABERTO: AtomicBool = AtomicBool::new(false);
/// Alguem pediu o painel e ele ainda nao foi fechado, mesmo que a pagina ainda esteja nascendo.
static QUER: AtomicBool = AtomicBool::new(false);
static GRAVANDO: AtomicBool = AtomicBool::new(false);
/// Janela da pagina. A ilha a le daqui: perguntar ao navegador faria a animacao esperar por ele.
pub static PAINEL: AtomicIsize = AtomicIsize::new(0);
/// Muda a cada abertura: um fechamento atrasado nao some com o que acabou de abrir.
static VEZ: AtomicU32 = AtomicU32::new(0);

#[derive(PartialEq)]
enum Pagina { Nenhuma, Nascendo, Pronta, Saindo }
static PAGINA: Mutex<Pagina> = Mutex::new(Pagina::Nenhuma);
/// O que a pagina tem de fazer assim que estiver pronta.
static RECADOS: Mutex<Vec<(String, Value)>> = Mutex::new(vec![]);

const LARGURA: f64 = 1200.0;
const ALTURA: f64 = 780.0;

pub fn janela(app: &AppHandle, nome: &str) -> Option<WebviewWindow> { app.get_webview_window(nome) }

/// Cria a pagina se ela nao existir. Ela nasce escondida.
pub fn aquecer(app: &AppHandle) {
    let mut p = PAGINA.lock().unwrap();
    match *p {
        Pagina::Pronta => {
            drop(p);
            if RECADOS.lock().unwrap().is_empty() { return; }
            // Numa thread: quem chama pode ser a ilha, no meio de uma animacao. E a pagina espera a caixa crescer
            // quase toda: montar a aba ao mesmo tempo fazia a animacao perder quadros.
            let (a, abrindo) = (app.clone(), QUER.load(Relaxed) && !ABERTO.load(Relaxed));
            thread::spawn(move || { if abrindo { thread::sleep(Duration::from_millis(160)); } entregar(&a) });
        }
        Pagina::Nascendo | Pagina::Saindo => {}
        Pagina::Nenhuma => {
            *p = Pagina::Nascendo;
            let app = app.clone();
            thread::spawn(move || if let Err(e) = criar_pagina(&app) { eprintln!("painel: {e}"); falhou(&app); });
        }
    }
}
fn criar_pagina(app: &AppHandle) -> tauri::Result<()> {
    let j = WebviewWindowBuilder::new(app, "painel", WebviewUrl::App("painel.html".into()))
        .title("Devito").inner_size(LARGURA, ALTURA).decorations(false).transparent(true).shadow(false)
        .always_on_top(true).skip_taskbar(true).resizable(false).focused(false).visible(false).build()?;
    PAINEL.store(j.hwnd().map_or(0, |h| h.0 as isize), Relaxed);
    j.on_window_event(|e| if let WindowEvent::Destroyed = e { PAINEL.store(0, Relaxed); let mut p = PAGINA.lock().unwrap(); if *p == Pagina::Pronta { *p = Pagina::Nenhuma; ABERTO.store(false, Relaxed); } });
    sem_moldura(&j);
    centralizar(&j);
    Ok(())
}
/// A biblioteca de janelas guarda o estilo "com barra de titulo" e so a esconde. Ao mostrar a pagina, o Windows chegava a
/// desenhar a moldura antiga, com os botoes, e a animar a janela por cima da ilha. Sem o estilo, nao ha o que desenhar.
pub fn sem_moldura(j: &WebviewWindow) {
    let Ok(h) = j.hwnd().map(|h| h.0 as isize) else { return };
    let _ = j.run_on_main_thread(move || unsafe {
        let h = HWND(h as *mut _);
        let sim = windows::core::BOOL(1);
        let _ = DwmSetWindowAttribute(h, DWMWA_TRANSITIONS_FORCEDISABLED, &sim as *const _ as _, 4);
        let _ = SetWindowSubclass(h, Some(estilo), 1, 0);
        SetWindowLongW(h, GWL_STYLE, GetWindowLongW(h, GWL_STYLE));
        let _ = SetWindowPos(h, None, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
    });
}
unsafe extern "system" fn estilo(h: HWND, m: u32, wp: WPARAM, l: LPARAM, _: usize, _: usize) -> LRESULT {
    if m == WM_STYLECHANGING && wp.0 as i32 == GWL_STYLE.0 {
        let e = &mut *(l.0 as *mut STYLESTRUCT);
        e.styleNew = e.styleNew & !(WS_CAPTION | WS_THICKFRAME | WS_SYSMENU | WS_MINIMIZEBOX | WS_MAXIMIZEBOX).0 | WS_POPUP.0;
        return LRESULT(0);
    }
    match m {
        // Nada fora da pagina para pintar. O -1 pede ao Windows para nao desenhar a barra de titulo ao ganhar e perder o foco.
        WM_NCPAINT => LRESULT(0),
        WM_NCACTIVATE => DefSubclassProc(h, m, wp, LPARAM(-1)),
        _ => DefSubclassProc(h, m, wp, l),
    }
}
fn centralizar(j: &WebviewWindow) {
    if let (Ok(Some(m)), Ok(t)) = (j.primary_monitor(), j.outer_size()) {
        let _ = j.set_position(PhysicalPosition::new(m.position().x + (m.size().width as i32 - t.width as i32) / 2, m.position().y));
    }
}
/// Passa os recados para a pagina pronta. Ela aparece transparente e pinta por cima da caixa da ilha.
fn entregar(app: &AppHandle) {
    static UM: Mutex<()> = Mutex::new(());
    let _um = UM.lock().unwrap();
    let v: Vec<_> = std::mem::take(&mut *RECADOS.lock().unwrap());
    if v.is_empty() { return; }
    let Some(j) = janela(app, "painel") else { return };
    if QUER.load(Relaxed) && !ABERTO.load(Relaxed) { centralizar(&j); let _ = j.set_ignore_cursor_events(true); let _ = j.show(); }
    for (e, x) in v { let _ = app.emit_to("painel", &e, x); }
}
/// A pagina terminou de carregar e ja escuta os recados.
#[tauri::command(async)]
pub fn painel_pronto(app: AppHandle) { *PAGINA.lock().unwrap() = Pagina::Pronta; entregar(&app); }

/// Manda um recado para a pagina sem abrir o painel.
pub fn mandar(app: &AppHandle, evento: &str, valor: &str) { RECADOS.lock().unwrap().push((evento.into(), valor.into())); aquecer(app); }
/// Abre o painel e diz o que mostrar nele. A caixa cresce na hora; a pagina chega em seguida.
pub fn abrir(app: &AppHandle, evento: &str, valor: &str) {
    if evento == "aba" { NA_GERAL.store(valor == "geral", Relaxed); } else if matches!(evento, "social" | "traduzir") { NA_GERAL.store(false, Relaxed); }
    VEZ.fetch_add(1, Relaxed);
    if !ABERTO.load(Relaxed) { QUER.store(true, Relaxed); pedir(Pedido::Abrir); }
    mandar(app, evento, valor);
}
pub fn alternar_painel(app: &AppHandle) { if ABERTO.load(Relaxed) { mandar(app, "ilha", "capsula") } else { abrir(app, "ilha", "painel") } }
pub fn gravar(app: &AppHandle) { if GRAVANDO.load(Relaxed) { mandar(app, "gravar", "") } else { abrir(app, "gravar", "") } }

/// A pagina avisa que abriu ("painel") ou que esta sumindo ("capsula"), e em que aba esta.
#[tauri::command(async)]
pub fn ilha_modo(app: AppHandle, modo: String, aba: String) {
    let g = aba == "geral";
    NA_GERAL.store(g, Relaxed);
    if modo != "painel" && GERAL_NO_DISCO.swap(g, Relaxed) != g { if let Err(e) = crate::dados::dados_salvar(app.clone(), "aba".into(), serde_json::json!({ "geral": g })) { eprintln!("aba: {e}"); } }
    let Some(j) = janela(&app, "painel") else { return };
    if modo == "painel" {
        VEZ.fetch_add(1, Relaxed);
        // A pagina pode se abrir sozinha, como para escolher o que gravar.
        if !QUER.swap(true, Relaxed) { pedir(Pedido::Abrir); }
        ABERTO.store(true, Relaxed);
        if !j.is_visible().unwrap_or(false) { centralizar(&j); let _ = j.show(); }
        let _ = j.set_ignore_cursor_events(false);
        let _ = j.set_focus();
        return;
    }
    ABERTO.store(false, Relaxed); QUER.store(false, Relaxed);
    let vez = VEZ.fetch_add(1, Relaxed) + 1;
    let _ = j.set_ignore_cursor_events(true);
    pedir(Pedido::Fechar);
    thread::sleep(Duration::from_millis(170));
    // Gravando, a janela continua "na tela", transparente: escondida, o navegador poderia frear a gravacao.
    if VEZ.load(Relaxed) == vez && !GRAVANDO.load(Relaxed) { let _ = j.hide(); }
}
/// A pagina ja cobre a caixa da ilha, que pode sair de baixo.
#[tauri::command]
pub fn painel_cobriu() { if ABERTO.load(Relaxed) { pedir(Pedido::Coberta); } }
pub fn gravando_agora() -> bool { GRAVANDO.load(Relaxed) }
#[tauri::command]
pub fn gravando(app: AppHandle, sim: bool) {
    GRAVANDO.store(sim, Relaxed);
    pedir(Pedido::Grava(sim));
    if !sim && !QUER.load(Relaxed) { if let Some(j) = janela(&app, "painel") { let _ = j.hide(); } }
}
/// Fechada ha um tempo e sem nada pendente: a pagina e o navegador saem da memoria.
#[tauri::command(async)]
pub fn painel_soltar(app: AppHandle) {
    let mut p = PAGINA.lock().unwrap();
    if QUER.load(Relaxed) || GRAVANDO.load(Relaxed) || !RECADOS.lock().unwrap().is_empty() || *p != Pagina::Pronta { return; }
    *p = Pagina::Saindo;
    drop(p);
    destruir(&app);
}
/// Fecha as paginas e espera elas sairem mesmo. Quem pediu o painel nesse meio tempo e atendido em seguida.
fn destruir(app: &AppHandle) {
    for n in ["whatsapp", "instagram", "painel"] { if let Some(j) = janela(app, n) { let _ = j.destroy(); } }
    for _ in 0..100 { if janela(app, "painel").is_none() { break; } thread::sleep(Duration::from_millis(20)); }
    *PAGINA.lock().unwrap() = Pagina::Nenhuma;
    if !RECADOS.lock().unwrap().is_empty() { aquecer(app); }
}
/// A pagina nao veio, ou parou de responder. Da proxima vez, comeca do zero.
pub fn falhou(app: &AppHandle) {
    ABERTO.store(false, Relaxed); QUER.store(false, Relaxed);
    RECADOS.lock().unwrap().clear();
    pedir(Pedido::Fechar);
    *PAGINA.lock().unwrap() = Pagina::Saindo;
    let app = app.clone();
    thread::spawn(move || { destruir(&app); let _ = notificar(app, "Devito".into(), "O painel não abriu. Tente de novo.".into()); });
}

pub fn mostrar_barra(app: &AppHandle, sim: bool) {
    ESCONDIDA.store(!sim, Relaxed);
    if !sim && ABERTO.load(Relaxed) { mandar(app, "ilha", "capsula"); }
    pedir(Pedido::Visivel);
}
pub fn alternar_barra(app: &AppHandle) { mostrar_barra(app, ESCONDIDA.load(Relaxed)) }
/// Oculta pela mao da pessoa: na primeira vez, um aviso conta como trazer de volta.
pub fn esconder(app: &AppHandle) {
    static AVISOU: AtomicBool = AtomicBool::new(false);
    mostrar_barra(app, false);
    if !AVISOU.swap(true, Relaxed) { let a = app.clone(); thread::spawn(move || notificar(a, "Ilha oculta".into(), "Aperte Alt+Shift+H para ela voltar.".into())); }
}
#[tauri::command]
pub fn barra_mostrar(app: AppHandle, sim: bool) { if sim { mostrar_barra(&app, true) } else { esconder(&app) } }
#[tauri::command]
pub fn notificar(app: AppHandle, titulo: String, texto: String) -> Result<(), String> {
    use tauri_plugin_notification::NotificationExt;
    app.notification().builder().title(titulo).body(texto).show().map_err(|e| e.to_string())
}

/// Escondida, a pagina pode devolver memoria ao Windows; na tela, volta ao normal.
pub fn memoria(j: &WebviewWindow, pouca: bool) {
    let _ = j.with_webview(move |w| unsafe {
        use webview2_com::Microsoft::Web::WebView2::Win32::*;
        use windows_core_webview::Interface;
        let Ok(c) = w.controller().CoreWebView2() else { return };
        if let Ok(c) = c.cast::<ICoreWebView2_19>() {
            let _ = c.SetMemoryUsageTargetLevel(if pouca { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL });
        }
    });
}

pub fn cursor() -> POINT {
    let mut p = POINT::default();
    unsafe { let _ = GetCursorPos(&mut p); }
    p
}
pub fn classe(h: HWND) -> String {
    let mut b = [0u16; 128];
    let n = unsafe { GetClassNameW(h, &mut b) } as usize;
    String::from_utf16_lossy(&b[..n])
}

/// Outro programa ocupa o monitor principal inteiro (jogo, video)?
pub fn tela_cheia() -> bool {
    unsafe {
        let h = GetForegroundWindow();
        if h.is_invalid() || matches!(classe(h).as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "XamlExplorerHostIslandWindow") { return false; }
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if pid == std::process::id() { return false; }
        let mon = MonitorFromWindow(h, MONITOR_DEFAULTTONEAREST);
        let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        let mut r = RECT::default();
        GetMonitorInfoW(mon, &mut i).as_bool() && GetWindowRect(h, &mut r).is_ok()
            && i.dwFlags & MONITORINFOF_PRIMARY != 0 && r == i.rcMonitor
    }
}
