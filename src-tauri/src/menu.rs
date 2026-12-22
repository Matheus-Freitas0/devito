//! Menu do mouse. Segure Alt+Q, aponte e solte; ou toque Alt+Q, e a roda fica aberta para clicar.
use crate::{ilha::{pedir, Pedido}, janelas::{self, classe, cursor, janela, notificar}, roda};
use serde::Serialize;
use std::{collections::HashMap, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command, sync::{atomic::{AtomicBool, AtomicIsize, Ordering::Relaxed}, Mutex}, thread, time::{Duration, Instant}};
use tauri::AppHandle;
use tauri_plugin_global_shortcut::ShortcutState;
use windows::Win32::{Foundation::{HWND, POINT, RECT}, Graphics::Gdi::*, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

/// A janela que estava na frente quando o menu abriu: e nela que os atalhos agem.
static ANTES: AtomicIsize = AtomicIsize::new(0);
static ABRIU: Mutex<Option<Instant>> = Mutex::new(None);
/// O Alt+Q ainda esta apertado desde a ultima vez. O Windows repete a tecla presa, e quem clicava numa opcao antes de soltar
/// via a roda abrir de novo. Agora, so um aperto novo abre.
static PRESO: AtomicBool = AtomicBool::new(false);
fn antes() -> HWND { HWND(ANTES.load(Relaxed) as *mut _) }

/// Teclas para a janela de antes, teclas que valem no Windows todo, algo para abrir, ou um caso proprio.
enum Faz { Janela(&'static [VIRTUAL_KEY]), Windows(&'static [VIRTUAL_KEY]), Abre(&'static str), Outro }
use Faz::*;
const ACOES: &[(&str, &str, Faz)] = &[
    ("copiar", "Copiar", Janela(&[VK_CONTROL, VK_C])), ("colar", "Colar", Janela(&[VK_CONTROL, VK_V])), ("recortar", "Recortar", Janela(&[VK_CONTROL, VK_X])),
    ("desfazer", "Desfazer", Janela(&[VK_CONTROL, VK_Z])), ("refazer", "Refazer", Janela(&[VK_CONTROL, VK_Y])), ("tudo", "Selecionar tudo", Janela(&[VK_CONTROL, VK_A])),
    ("salvar", "Salvar", Janela(&[VK_CONTROL, VK_S])), ("localizar", "Localizar", Janela(&[VK_CONTROL, VK_F])),
    ("colados", "Itens copiados", Windows(&[VK_LWIN, VK_V])), ("emoji", "Emojis", Windows(&[VK_LWIN, VK_OEM_PERIOD])), ("traduzir", "Traduzir seleção", Outro),
    ("nova-pasta", "Nova pasta", Janela(&[VK_CONTROL, VK_SHIFT, VK_N])), ("copiar-caminho", "Copiar caminho", Janela(&[VK_CONTROL, VK_SHIFT, VK_C])), ("terminal", "Terminal aqui", Outro),
    ("acima", "Pasta acima", Janela(&[VK_MENU, VK_UP])), ("renomear", "Renomear", Janela(&[VK_F2])),
    ("aba", "Nova aba", Janela(&[VK_CONTROL, VK_T])), ("reabrir", "Reabrir aba", Janela(&[VK_CONTROL, VK_SHIFT, VK_T])), ("fechar-aba", "Fechar aba", Janela(&[VK_CONTROL, VK_W])),
    ("atualizar", "Atualizar", Janela(&[VK_F5])), ("voltar", "Voltar", Janela(&[VK_MENU, VK_LEFT])), ("avancar", "Avançar", Janela(&[VK_MENU, VK_RIGHT])),
    ("anonima", "Anônima", Outro), ("favoritar", "Favoritar", Janela(&[VK_CONTROL, VK_D])), ("historico", "Histórico", Janela(&[VK_CONTROL, VK_H])),
    ("minimizar", "Minimizar", Outro), ("maximizar", "Maximizar", Outro), ("mesa", "Área de trabalho", Windows(&[VK_LWIN, VK_D])), ("captura", "Captura", Windows(&[VK_LWIN, VK_SHIFT, VK_S])),
    ("tocar", "Tocar ou pausar", Windows(&[VK_MEDIA_PLAY_PAUSE])), ("proxima", "Próxima música", Windows(&[VK_MEDIA_NEXT_TRACK])), ("mudo", "Mudo", Windows(&[VK_VOLUME_MUTE])),
    ("explorador", "Explorador", Abre("shell:MyComputerFolder")), ("downloads", "Downloads", Abre("shell:Downloads")), ("lixeira", "Lixeira", Abre("shell:RecycleBinFolder")),
    ("papel", "Papel de parede", Abre("ms-settings:personalization-background")), ("tela", "Tela", Abre("ms-settings:display")), ("config", "Configurações", Abre("ms-settings:")),
    ("tarefas", "Gerenciador de tarefas", Abre("taskmgr.exe")), ("bloquear", "Bloquear o PC", Outro),
    ("painel", "Devito", Outro), ("ilha", "Ocultar a ilha", Outro), ("gravar", "Gravar a tela", Outro), ("correio", "E-mail", Outro), ("whatsapp", "WhatsApp", Outro), ("instagram", "Instagram", Outro),
];
/// Em sentido horario, a partir de cima. Opostos ficam em lados opostos: voltar a esquerda, avancar a direita.
/// Depois vem o verso: o que se usa menos, a um giro da rodinha do mouse.
const PADRAO: &[(&str, [&str; 8], [&str; 8])] = &[
    ("pasta", ["acima", "nova-pasta", "aba", "terminal", "lixeira", "downloads", "copiar-caminho", "renomear"],
        ["desfazer", "copiar", "colar", "explorador", "tudo", "recortar", "localizar", "atualizar"]),
    ("navegador", ["aba", "reabrir", "avancar", "favoritar", "fechar-aba", "anonima", "voltar", "atualizar"],
        ["historico", "localizar", "copiar", "traduzir", "downloads", "captura", "minimizar", "ilha"]),
    ("mesa", ["explorador", "downloads", "captura", "tela", "lixeira", "papel", "tarefas", "painel"],
        ["config", "gravar", "tocar", "bloquear", "correio", "whatsapp", "proxima", "ilha"]),
    ("outro", ["captura", "copiar", "colar", "traduzir", "mesa", "explorador", "desfazer", "painel"],
        ["tudo", "recortar", "refazer", "localizar", "ilha", "colados", "emoji", "minimizar"]),
];

#[derive(Serialize, Clone)]
pub struct Item { pub id: String, pub nome: String }

/// O programa dono da janela.
pub fn exe_de(h: HWND) -> Option<PathBuf> {
    use windows::{core::PWSTR, Win32::{Foundation::CloseHandle, System::Threading::*}};
    unsafe {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        let p = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let (mut b, mut n) = ([0u16; 1024], 1024u32);
        let r = QueryFullProcessImageNameW(p, PROCESS_NAME_WIN32, PWSTR(b.as_mut_ptr()), &mut n);
        let _ = CloseHandle(p);
        r.ok()?;
        Some(String::from_utf16_lossy(&b[..n as usize]).into())
    }
}
fn nome_exe(h: HWND) -> String { exe_de(h).and_then(|p| p.file_stem().map(|n| n.to_string_lossy().to_lowercase())).unwrap_or_default() }
fn lugar(h: HWND) -> &'static str {
    match classe(h).as_str() {
        "CabinetWClass" => "pasta",
        "Progman" | "WorkerW" => "mesa",
        "Chrome_WidgetWin_1" | "MozillaWindowClass" if ["chrome", "msedge", "brave", "opera", "vivaldi", "firefox", "zen", "arc", "chromium", "librewolf"].contains(&nome_exe(h).as_str()) => "navegador",
        _ => "outro",
    }
}

fn itens(l: &str, verso: bool) -> Vec<Item> { PADRAO.iter().find(|p| p.0 == l).map(|p| if verso { p.2 } else { p.1 }.iter().filter_map(|i| acao(i)).collect()).unwrap_or_default() }
fn acao(id: &str) -> Option<Item> { ACOES.iter().find(|a| a.0 == id).map(|a| Item { id: a.0.into(), nome: if id == "ilha" && crate::janelas::ESCONDIDA.load(Relaxed) { "Mostrar a ilha" } else { a.1 }.into() }) }

/// Tudo que pode entrar no menu, para a tela de personalizar.
#[tauri::command]
pub fn menu_acoes() -> serde_json::Value {
    serde_json::json!({ "todas": ACOES.iter().map(|a| Item { id: a.0.into(), nome: a.1.into() }).collect::<Vec<_>>(), "padrao": PADRAO.iter().map(|p| (p.0, p.1)).collect::<HashMap<_, _>>(), "verso": PADRAO.iter().map(|p| (p.0, p.2)).collect::<HashMap<_, _>>() })
}

/// Usa a escolha do usuario para esse lugar; sem escolha, o padrao.
/// O verso pode ficar vazio; a frente, nao.
fn montar(c: &serde_json::Value, l: &str, verso: bool) -> Vec<Item> {
    let Some(ids) = c[if verso { "versos" } else { "lugares" }][l].as_array() else { return itens(l, verso) };
    let v: Vec<Item> = ids.iter().filter_map(|i| i.as_str()).filter_map(|i| match i.strip_prefix("prog:") {
        Some(n) => programa(c, n).map(|p| Item { id: i.into(), nome: p.0 }),
        None => acao(i),
    }).take(8).collect();
    if v.is_empty() && !verso { itens(l, false) } else { v }
}
fn programa(c: &serde_json::Value, id: &str) -> Option<(String, String)> {
    c["programas"].as_array()?.iter().find(|p| p["id"].to_string() == id).and_then(|p| Some((p["nome"].as_str()?.into(), p["caminho"].as_str()?.into())))
}

// --- Onde a roda aparece. Medidas em pixels logicos, iguais as de roda.rs ---
pub const TAMANHO: (f64, f64) = (660.0, 600.0);
const RAIO: f64 = 196.0;
/// Centro da roda, sempre inteira na tela, e se as janelas abertas vao para cima dela.
fn onde(c: POINT, w: RECT, s: f64) -> (POINT, bool) {
    let r = (RAIO * s) as i32;
    let prende = |v: i32, a: i32, b: i32| if b - a < 2 * r { (a + b) / 2 } else { v.clamp(a + r, b - r) };
    let p = POINT { x: prende(c.x, w.left, w.right), y: prende(c.y, w.top, w.bottom) };
    (p, p.y + ((TAMANHO.1 - 200.0) * s) as i32 > w.bottom)
}

pub fn atalho(app: &AppHandle, estado: ShortcutState) {
    if estado == ShortcutState::Released {
        PRESO.store(false, Relaxed);
        pedir(Pedido::RodaSolta(ABRIU.lock().unwrap().is_some_and(|t| t.elapsed() < Duration::from_millis(280))));
        return;
    }
    if PRESO.swap(true, Relaxed) || roda::ABERTA.load(Relaxed) { return; }
    let h = unsafe { GetForegroundWindow() };
    ANTES.store(h.0 as isize, Relaxed);
    mascarar();
    let l = lugar(h);
    let c = cursor();
    let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    if !unsafe { GetMonitorInfoW(MonitorFromPoint(c, MONITOR_DEFAULTTONEAREST), &mut i) }.as_bool() { return; }
    let s = app.monitor_from_point(c.x.into(), c.y.into()).ok().flatten().map_or(1.0, |m| m.scale_factor());
    let (p, acima) = onde(c, i.rcWork, s);
    let x = p.x - (TAMANHO.0 / 2.0 * s) as i32;
    // Perto da borda a roda se afasta, e o mouse vai junto para o meio dela.
    if (p.x, p.y) != (c.x, c.y) { unsafe { let _ = SetCursorPos(p.x, p.y); } }
    *ABRIU.lock().unwrap() = Some(Instant::now());
    let d = crate::dados::dados_ler(app.clone(), "menu".into()).unwrap_or_default();
    let y = p.y - (if acima { TAMANHO.1 - 200.0 } else { 200.0 } * s) as i32;
    pedir(Pedido::RodaAbre(Box::new(roda::Abrir { lugar: l, lados: [montar(&d, l, false), montar(&d, l, true)], abertas: crate::programas::abertas(h), acima, pos: POINT { x, y }, s: s as f32, limites: [(f64::from(i.rcWork.left - x) / s) as f32, (f64::from(i.rcWork.right - x) / s) as f32] })));
}

fn tecla(k: VIRTUAL_KEY, solta: bool) -> INPUT {
    let mut f = if solta { KEYEVENTF_KEYUP } else { KEYBD_EVENT_FLAGS(0) };
    if [VK_LEFT, VK_RIGHT, VK_UP, VK_DOWN, VK_LWIN, VK_MEDIA_PLAY_PAUSE, VK_MEDIA_NEXT_TRACK, VK_VOLUME_MUTE].contains(&k) { f |= KEYEVENTF_EXTENDEDKEY; }
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: k, dwFlags: f, ..Default::default() } } }
}
pub fn combinar(ks: &[VIRTUAL_KEY]) {
    let v: Vec<_> = ks.iter().map(|&k| tecla(k, false)).chain(ks.iter().rev().map(|&k| tecla(k, true))).collect();
    unsafe { SendInput(&v, size_of::<INPUT>() as i32); }
}
fn alt_preso() -> bool { unsafe { GetAsyncKeyState(VK_MENU.0 as i32) < 0 } }
/// Soltar o Alt sozinho abre a barra de menus de muitos programas. Uma tecla sem funcao no meio evita isso.
fn mascarar() { if alt_preso() { combinar(&[VIRTUAL_KEY(0xE8)]); } }
/// Espera o usuario soltar o Alt, senao Ctrl+T viraria Ctrl+Alt+T.
pub fn esperar_alt() -> bool {
    for _ in 0..200 { if !alt_preso() { return true; } thread::sleep(Duration::from_millis(20)); }
    false
}
/// Traz de volta a janela de antes. So devolve certo quando ela esta mesmo na frente: um Ctrl+W nunca vai para a janela errada.
fn voltar() -> Result<HWND, String> {
    let h = antes();
    for _ in 0..25 {
        unsafe { if GetForegroundWindow() == h && !h.is_invalid() { return Ok(h); } let _ = SetForegroundWindow(h); }
        thread::sleep(Duration::from_millis(20));
    }
    Err("Não consegui voltar para a janela onde você estava. Nada foi feito.".into())
}

fn abrir(alvo: &str) -> Result<(), String> { Command::new("explorer.exe").arg(alvo).spawn().map(|_| ()).map_err(|e| e.to_string()) }

/// Abre o terminal na pasta que esta na tela. Os valores vao por variavel de ambiente: nunca viram parte do comando.
fn terminal() -> Result<(), String> {
    const S: &str = r#"
$l=@((New-Object -ComObject Shell.Application).Windows()|?{$_.HWND -eq [int64]$env:DEVITO_H})
if($l.Count -gt 1){$l=@($l|?{$env:DEVITO_T.StartsWith($_.LocationName)}|sort{$_.LocationName.Length} -desc|select -First 1)}
if(!$l.Count){exit 4}
$p=$l[0].Document.Folder.Self.Path
if(!$p -or !(Test-Path -LiteralPath $p -PathType Container)){exit 3}
$i=New-Object Diagnostics.ProcessStartInfo;$i.WorkingDirectory=$p;$i.UseShellExecute=$true
if(Get-Command wt.exe -ErrorAction SilentlyContinue){$i.FileName='wt.exe';$i.Arguments='-d .'}else{$i.FileName='powershell.exe'}
[void][Diagnostics.Process]::Start($i)"#;
    let mut b = [0u16; 512];
    let n = unsafe { GetWindowTextW(antes(), &mut b) } as usize;
    let r = Command::new("powershell").args(["-NoProfile", "-Command", S]).env("DEVITO_H", ANTES.load(Relaxed).to_string()).env("DEVITO_T", String::from_utf16_lossy(&b[..n])).creation_flags(0x0800_0000).status().map_err(|e| e.to_string())?;
    match r.code() { Some(0) => Ok(()), Some(3) => Err("O terminal não abre neste lugar. Entre numa pasta comum.".into()), _ => Err("Não consegui descobrir qual pasta está aberta.".into()) }
}

/// A roda ja sumiu: faz o que foi escolhido. Um erro vira aviso do Windows.
pub fn executar(app: AppHandle, id: Option<String>, na_frente: bool) {
    mascarar();
    if id.is_none() && na_frente { unsafe { let _ = SetForegroundWindow(antes()); } }
    let Some(id) = id else { return };
    if let Err(e) = fazer(&app, &id) { let _ = notificar(app, "Menu do mouse".into(), e); }
}
fn fazer(app: &AppHandle, id: &str) -> Result<(), String> {
    if let Some(h) = id.strip_prefix("janela:") { esperar_alt(); return crate::programas::trazer(h.parse().map_err(|_| "janela inválida")?); }
    if let Some(n) = id.strip_prefix("prog:") {
        let c = crate::dados::dados_ler(app.clone(), "menu".into())?;
        let (nome, p) = programa(&c, n).ok_or("Esse programa saiu da lista.")?;
        if !p.starts_with("https://") && !Path::new(&p).exists() { return Err(format!("{nome} não está mais em {p}.")); }
        return abrir(&p);
    }
    let na_ilha = |evento: &str, v: &str| { janelas::abrir(app, evento, v); Ok(()) };
    let solto = || if esperar_alt() { Ok(()) } else { Err("Solte o Alt e tente de novo.".to_string()) };
    match &ACOES.iter().find(|a| a.0 == id).ok_or("ação desconhecida")?.2 {
        Janela(t) => { solto()?; voltar()?; combinar(t); Ok(()) }
        Windows(t) => { solto()?; let _ = voltar(); combinar(t); Ok(()) }
        Abre(a) => abrir(a),
        Outro => match id {
            "traduzir" => { solto()?; voltar()?; crate::extras::traduzir_selecao(app.clone()); Ok(()) }
            "terminal" => terminal(),
            "anonima" => { solto()?; let h = voltar()?; combinar(&[VK_CONTROL, VK_SHIFT, if ["firefox", "zen", "librewolf"].contains(&nome_exe(h).as_str()) { VK_P } else { VK_N }]); Ok(()) }
            "minimizar" | "maximizar" => {
                let h = antes();
                if lugar(h) == "mesa" { return Err("Não há janela para mexer aqui.".into()); }
                unsafe { let _ = ShowWindowAsync(h, if id == "minimizar" { SW_MINIMIZE } else if IsZoomed(h).as_bool() { SW_RESTORE } else { SW_MAXIMIZE }); }
                Ok(())
            }
            "bloquear" => crate::sistema::pc_bloquear(),
            "painel" => { crate::janelas::alternar_painel(app); Ok(()) }
            "ilha" => { crate::janelas::alternar_barra(app); Ok(()) }
            "gravar" => { janelas::gravar(app); Ok(()) }
            "correio" => na_ilha("aba", "correio"),
            "whatsapp" | "instagram" => { crate::social::pedir(app, id); Ok(()) }
            _ => Err("ação desconhecida".into()),
        },
    }
}

// --- Icones dos programas ---
/// Icone que o Windows mostra para esse arquivo ou pasta: 48 x 48, em BGRA ja multiplicado pela transparencia.
fn icone_de(alvo: &Path) -> Option<Vec<u8>> {
    static C: Mutex<Option<HashMap<PathBuf, Option<Vec<u8>>>>> = Mutex::new(None);
    if let Some(i) = C.lock().unwrap().get_or_insert_default().get(alvo) { return i.clone(); }
    let i = ler_icone(alvo);
    let mut c = C.lock().unwrap();
    let c = c.get_or_insert_default();
    if c.len() > 40 { c.clear(); }
    c.insert(alvo.into(), i.clone());
    i
}
fn ler_icone(alvo: &Path) -> Option<Vec<u8>> {
    use windows::{core::HSTRING, Win32::{Foundation::SIZE, System::Com::*, UI::Shell::*}};
    const L: i32 = 48;
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let f: IShellItemImageFactory = SHCreateItemFromParsingName(&HSTRING::from(alvo.as_os_str()), None).ok()?;
        let b = f.GetImage(SIZE { cx: L, cy: L }, SIIGBF_ICONONLY).ok()?;
        let mut i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: L, biHeight: L, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u8; (L * L * 4) as usize];
        let dc = GetDC(None);
        let n = GetDIBits(dc, b, 0, L as u32, Some(px.as_mut_ptr() as _), &mut i, DIB_RGB_COLORS);
        ReleaseDC(None, dc);
        let _ = DeleteObject(b.into());
        if n != L { return None; }
        // Icones antigos vem sem transparencia nenhuma: sao opacos.
        if px.chunks(4).all(|p| p[3] == 0) { px.chunks_mut(4).for_each(|p| p[3] = 255); }
        Some(px)
    }
}
/// Imagem BMP com transparencia (cabecalho V4). O Windows entrega as cores ja multiplicadas pela transparencia; aqui isso e desfeito.
fn bmp(l: i32, px: &[u8]) -> Vec<u8> {
    let mut v = b"BM".to_vec();
    for n in [122 + px.len() as u32, 0, 122, 108] { v.extend(n.to_le_bytes()); }
    for n in [l, l] { v.extend(n.to_le_bytes()); }
    for n in [1u16, 32] { v.extend(n.to_le_bytes()); }
    for n in [3u32, px.len() as u32, 2835, 2835, 0, 0, 0x00ff_0000, 0x0000_ff00, 0x0000_00ff, 0xff00_0000, 0x7352_4742] { v.extend(n.to_le_bytes()); }
    v.resize(122, 0);
    for p in px.chunks(4) {
        let a = p[3];
        for c in &p[..3] { v.push(if a == 0 { 0 } else { (u32::from(*c) * 255 / u32::from(a)).min(255) as u8 }); }
        v.push(a);
    }
    v
}
/// `ids`: "janela:<numero>" ou "prog:<numero>". Vem depois da roda, para ela abrir na hora.
#[tauri::command(async)]
pub fn menu_icones(app: AppHandle, ids: Vec<String>) -> HashMap<String, String> {
    use base64::Engine;
    icones(app, ids).into_iter().map(|(k, p)| (k, format!("data:image/bmp;base64,{}", base64::engine::general_purpose::STANDARD.encode(bmp(48, &p))))).collect()
}
pub fn icones(app: AppHandle, ids: Vec<String>) -> HashMap<String, Vec<u8>> {
    let c = crate::dados::dados_ler(app, "menu".into()).unwrap_or_default();
    ids.into_iter().take(80).filter_map(|id| {
        let alvo = if let Some(h) = id.strip_prefix("janela:") { exe_de(HWND(h.parse::<isize>().ok()? as *mut _)).filter(|p| !p.ends_with("ApplicationFrameHost.exe"))? }
            else { PathBuf::from(programa(&c, id.strip_prefix("prog:")?)?.1) };
        if !alvo.is_absolute() { return None; }
        Some((id, icone_de(&alvo)?))
    }).collect()
}

/// Janela do Windows para escolher um programa ou uma pasta. Devolve nome e caminho, ou nada se a pessoa desistir.
#[tauri::command(async)]
pub fn menu_escolher(app: AppHandle, pasta: bool) -> Result<Option<(String, String)>, String> {
    let dono = janela(&app, "painel").and_then(|p| p.hwnd().ok()).map(|h| h.0 as isize).unwrap_or(0);
    thread::spawn(move || unsafe {
        use windows::{core::{w, HSTRING}, Win32::{System::Com::*, UI::Shell::*}};
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let r = (|| -> windows::core::Result<String> {
            let d: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER)?;
            let o = d.GetOptions()? | FOS_FORCEFILESYSTEM;
            if pasta { d.SetOptions(o | FOS_PICKFOLDERS)?; d.SetTitle(w!("Escolha a pasta"))?; }
            else {
                d.SetOptions(o | FOS_NODEREFERENCELINKS | FOS_FILEMUSTEXIST)?;
                d.SetTitle(w!("Escolha o programa ou arquivo"))?;
                let menu = std::env::var("ProgramData").unwrap_or_default() + r"\Microsoft\Windows\Start Menu\Programs";
                if let Ok(i) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(menu), None) { let _ = d.SetFolder(&i); }
            }
            d.Show(Some(HWND(dono as *mut _)))?;
            let n = d.GetResult()?.GetDisplayName(SIGDN_FILESYSPATH)?;
            let t = n.to_string().unwrap_or_default();
            CoTaskMemFree(Some(n.0 as _));
            Ok(t)
        })();
        CoUninitialize();
        match r {
            Ok(p) => { let c = PathBuf::from(&p); Ok(Some((if pasta { c.file_name() } else { c.file_stem() }.map_or_else(|| p.clone(), |n| n.to_string_lossy().into_owned()), p))) }
            Err(e) if e.code().0 as u32 == 0x8007_04C7 => Ok(None), // a pessoa cancelou
            Err(e) => Err(e.message()),
        }
    }).join().map_err(|_| "Não consegui abrir a janela de escolha.".to_string())?
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn padroes_existem_e_sao_feitos() {
        for (l, f, v) in PADRAO { assert_eq!(itens(l, false).len() + itens(l, true).len(), 16, "{l}"); let mut u = [*f, *v].concat(); u.sort(); u.dedup(); assert_eq!(u.len(), 16, "{l}"); }
        let mut ids: Vec<_> = ACOES.iter().map(|a| a.0).collect();
        ids.sort(); ids.dedup();
        assert_eq!(ids.len(), ACOES.len());
        // Todo caso proprio tem de estar tratado em `fazer`, e toda acao tem de ter desenho.
        let (eu, roda) = (include_str!("menu.rs").split("mod testes").next().unwrap(), include_str!("../../ui/roda.js"));
        for a in ACOES {
            if matches!(a.2, Outro) { assert!(eu.matches(&format!("\"{}\"", a.0)).count() >= 2, "{} sem acao", a.0); }
            assert!(roda.contains(&format!("\n  \"{}\":", a.0)), "{} sem icone", a.0);
        }
    }
    #[test]
    fn escolha_do_usuario_vale_nos_dois_lados() {
        let c = serde_json::json!({ "lugares": { "mesa": ["prog:7", "sumiu", "tela"], "outro": [] }, "versos": { "mesa": [] }, "programas": [{ "id": 7, "nome": "Jogo", "caminho": "C:\\j.exe" }] });
        let n = |l, v| montar(&c, l, v).into_iter().map(|i| i.id).collect::<Vec<_>>();
        assert_eq!(n("mesa", false), ["prog:7", "tela"]);
        assert!(n("mesa", true).is_empty());
        assert_eq!((n("outro", false).len(), n("pasta", true).len()), (8, 8));
    }
    #[test]
    fn roda_sempre_inteira_na_tela() {
        let w = RECT { left: 0, top: 0, right: 1920, bottom: 1040 };
        let f = |x, y, s| { let (p, a) = onde(POINT { x, y }, w, s); (p.x, p.y, a) };
        assert_eq!(f(900, 400, 1.0), (900, 400, false));
        assert_eq!(f(0, 0, 1.0), (196, 196, false));
        assert_eq!(f(1919, 1039, 1.0), (1724, 844, true));
        assert_eq!(f(900, 500, 1.5), (900, 500, true));
        let (p, _) = onde(POINT { x: -1900, y: 10 }, RECT { left: -1920, top: -200, right: 0, bottom: 880 }, 1.25);
        assert_eq!((p.x, p.y), (-1675, 45));
    }
    #[test]
    fn icone_de_programa_vira_imagem() {
        let i = ler_icone(Path::new(r"C:\Windows\explorer.exe")).unwrap();
        assert!(i.len() == 48 * 48 * 4 && i.chunks(4).any(|p| p[3] == 255));
        let v = bmp(1, &[10, 20, 30, 128]);
        assert_eq!((v.len(), &v[122..]), (126, &[19, 39, 59, 128][..]));
    }
}
