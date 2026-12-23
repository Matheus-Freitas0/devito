//! Os ultimos textos copiados, para usar de novo. Ficam so na memoria e somem quando o Devito fecha; so os fixados vao para o disco.
//! O que um gerenciador de senhas marca como secreto nao entra.
use crate::{dados, desenho as d};
use serde_json::{json, Value};
use std::{sync::{atomic::{AtomicBool, AtomicU32, Ordering::Relaxed}, Mutex}, thread, time::{Duration, SystemTime, UNIX_EPOCH}};
use tauri::{AppHandle, Emitter};
use windows::{core::w, Win32::{Foundation::*, System::DataExchange::*, UI::WindowsAndMessaging::*}};

const CABEM: usize = 50;
/// Um texto maior que isto nao entra: o historico mora na memoria.
const MAIOR: usize = 200_000;

#[derive(Clone, PartialEq, Debug)]
struct Copia { id: u64, texto: String, quando: u64, fixa: bool }
/// Da mais nova para a mais antiga.
struct Lista { v: Vec<Copia>, prox: u64, ligada: bool }
static LISTA: Mutex<Lista> = Mutex::new(Lista { v: vec![], prox: 1, ligada: true });

impl Lista {
    fn entra(&mut self, texto: String, quando: u64) -> bool {
        if !self.ligada || texto.trim().is_empty() || texto.len() > MAIOR { return false; }
        // Copiar de novo a mesma coisa so a traz para cima, ainda fixada.
        let c = match self.v.iter().position(|c| c.texto == texto) { Some(0) => return false, Some(i) => Copia { quando, ..self.v.remove(i) }, None => { self.prox += 1; Copia { id: self.prox, texto, quando, fixa: false } } };
        self.v.insert(0, c);
        while self.v.iter().filter(|c| !c.fixa).count() > CABEM { let i = self.v.iter().rposition(|c| !c.fixa).unwrap(); self.v.remove(i); }
        true
    }
    fn guardar(&self) -> Value { json!({ "ligada": self.ligada, "fixas": self.v.iter().filter(|c| c.fixa).map(|c| json!({ "texto": c.texto, "quando": c.quando })).collect::<Vec<_>>() }) }
    fn abrir(&mut self, g: &Value) {
        self.ligada = g["ligada"].as_bool().unwrap_or(true);
        for f in g["fixas"].as_array().into_iter().flatten() {
            if let Some(t) = f["texto"].as_str() { self.prox += 1; self.v.push(Copia { id: self.prox, texto: t.into(), quando: f["quando"].as_u64().unwrap_or(0), fixa: true }); }
        }
    }
}

/// O Alt+T usa a area de transferencia por um instante; isso nao e uma copia da pessoa.
static PAUSA: AtomicBool = AtomicBool::new(false);
static VISTA: AtomicU32 = AtomicU32::new(0);
pub fn pausar(sim: bool) { if !sim { VISTA.store(unsafe { GetClipboardSequenceNumber() }, Relaxed); } PAUSA.store(sim, Relaxed); }

/// Marcas que os gerenciadores de senha poem no que copiam, seguindo o combinado da Microsoft.
fn secreta() -> bool {
    unsafe {
        if [w!("ExcludeClipboardContentFromMonitorProcessing"), w!("Clipboard Viewer Ignore")].into_iter().any(|n| IsClipboardFormatAvailable(RegisterClipboardFormatW(n)).is_ok()) { return true; }
        let f = RegisterClipboardFormatW(w!("CanIncludeInClipboardHistory"));
        // Com esta, o valor zero quer dizer "nao guarde". Sem conseguir ler, tambem nao guarda.
        IsClipboardFormatAvailable(f).is_ok() && crate::area::um(f).is_none_or(|b| b.iter().take(4).all(|x| *x == 0))
    }
}

thread_local! { static MUDOU: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
unsafe extern "system" fn recebe(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    if m == WM_CLIPBOARDUPDATE { MUDOU.set(true); return LRESULT(0); }
    DefWindowProcW(h, m, wp, l)
}
pub fn vigiar(app: AppHandle) {
    match dados::dados_ler(app.clone(), "copias".into()) { Ok(g) => LISTA.lock().unwrap().abrir(&g), Err(e) => eprintln!("cópias: {e}") }
    thread::spawn(move || escutar(|| { let _ = app.emit_to("painel", "copias", ()); }));
}
fn escutar(entrou: impl Fn()) {
    let h = match d::janela(w!("DevitoCopias"), "", Some(recebe), WINDOW_EX_STYLE(0)) { Ok(h) => h, Err(e) => return eprintln!("cópias: {e}") };
    if let Err(e) = unsafe { AddClipboardFormatListener(h) } { return eprintln!("cópias: {e}"); }
    let mut m = MSG::default();
    while unsafe { GetMessageW(&mut m, None, 0, 0) }.as_bool() {
        unsafe { DispatchMessageW(&m); }
        if !MUDOU.take() { continue; }
        // Quem copiou pode ainda estar entregando os outros formatos.
        thread::sleep(Duration::from_millis(60));
        if olhar() { entrou(); }
    }
}
/// Guarda o que acabou de ser copiado. Devolve se a lista mudou.
fn olhar() -> bool {
    let n = unsafe { GetClipboardSequenceNumber() };
    if PAUSA.load(Relaxed) || VISTA.swap(n, Relaxed) == n || !LISTA.lock().unwrap().ligada || secreta() { return false; }
    let Ok(t) = arboard::Clipboard::new().and_then(|mut c| c.get_text()) else { return false };
    // Mudou enquanto lia: o que foi conferido como nao secreto pode nao ser o que foi lido. O proximo recado cuida.
    if unsafe { GetClipboardSequenceNumber() } != n || PAUSA.load(Relaxed) { VISTA.store(0, Relaxed); return false; }
    LISTA.lock().unwrap().entra(t, agora())
}
fn agora() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_millis() as u64) }

/// O comeco de cada texto, que e o que cabe na tela. O texto inteiro so sai daqui para a area de transferencia.
#[tauri::command]
pub fn copias_lista(busca: String) -> Value {
    let (l, b) = (LISTA.lock().unwrap(), busca.trim().to_lowercase());
    let v: Vec<_> = l.v.iter().filter(|c| b.is_empty() || c.texto.to_lowercase().contains(&b)).map(|c| json!({ "id": c.id, "texto": c.texto.trim().chars().take(400).collect::<String>(), "letras": c.texto.chars().count(), "quando": c.quando, "fixa": c.fixa })).collect();
    json!({ "ligada": l.ligada, "total": l.v.len(), "itens": v })
}
#[tauri::command(async)]
pub fn copia_usar(id: u64) -> Result<(), String> {
    let t = LISTA.lock().unwrap().v.iter().find(|c| c.id == id).map(|c| c.texto.clone()).ok_or("Essa cópia já saiu da lista.")?;
    copiar(t)
}
#[tauri::command(async)]
pub fn copiar(texto: String) -> Result<(), String> { arboard::Clipboard::new().and_then(|mut c| c.set_text(texto)).map_err(|_| "Outro programa está usando a área de transferência. Tente de novo.".into()) }

/// Muda a lista e grava. Se nao der para gravar, nada muda.
fn mudar(app: AppHandle, f: impl FnOnce(&mut Lista)) -> Result<(), String> {
    let mut l = LISTA.lock().unwrap();
    let antes = (l.v.clone(), l.ligada, l.guardar());
    f(&mut l);
    let g = l.guardar();
    if g == antes.2 { return Ok(()); }
    dados::dados_salvar(app, "copias".into(), g).inspect_err(|_| (l.v, l.ligada) = (antes.0, antes.1))
}
#[tauri::command(async)]
pub fn copia_fixar(app: AppHandle, id: u64, fixa: bool) -> Result<(), String> { mudar(app, |l| for c in l.v.iter_mut().filter(|c| c.id == id) { c.fixa = fixa; }) }
#[tauri::command(async)]
pub fn copia_apagar(app: AppHandle, id: u64) -> Result<(), String> { mudar(app, |l| l.v.retain(|c| c.id != id)) }
/// As fixadas ficam: para tirar uma delas, a pessoa desafixa ou apaga.
#[tauri::command(async)]
pub fn copias_limpar(app: AppHandle) -> Result<(), String> { mudar(app, |l| l.v.retain(|c| c.fixa)) }
#[tauri::command(async)]
pub fn copias_ligar(app: AppHandle, ligada: bool) -> Result<(), String> { mudar(app, |l| { l.ligada = ligada; if !ligada { l.v.retain(|c| c.fixa); } }) }

#[cfg(test)]
mod testes {
    use super::*;
    fn nova() -> Lista { Lista { v: vec![], prox: 0, ligada: true } }
    #[test]
    fn repetida_sobe_e_fixada_nao_sai() {
        let mut l = nova();
        assert!(l.entra("um".into(), 1) && l.entra("dois".into(), 2));
        assert!(!l.entra("dois".into(), 3) && !l.entra("  \n".into(), 3) && !l.entra("x".repeat(MAIOR + 1), 3));
        assert!(l.entra("um".into(), 4));
        assert_eq!(l.v.iter().map(|c| c.texto.as_str()).collect::<Vec<_>>(), ["um", "dois"]);
        l.v[1].fixa = true;
        for n in 0..80 { l.entra(format!("t{n}"), 5); }
        assert_eq!((l.v.len(), l.v[0].texto.as_str(), l.v.last().unwrap().texto.as_str()), (CABEM + 1, "t79", "dois"));
        l.ligada = false;
        assert!(!l.entra("tres".into(), 6));
    }
    /// Numa estacao de janelas propria, com outra area de transferencia: a da pessoa nao e lida nem trocada.
    /// Vale para o processo inteiro, entao roda sozinho: cargo test ouve_o_windows -- --ignored
    #[test]
    #[ignore = "troca a estacao de janelas do processo"]
    fn ouve_o_windows_e_pula_senhas() {
        use windows::{core::PCWSTR, Win32::System::StationsAndDesktops::*};
        unsafe fn mesa() -> HDESK { CreateDesktopW(w!("teste"), PCWSTR::null(), None, Default::default(), 0x01ff, None).unwrap() }
        unsafe { SetProcessWindowStation(CreateWindowStationW(PCWSTR::null(), 0, 0x000f_037f, None).unwrap()).unwrap(); }
        thread::spawn(|| { unsafe { SetThreadDesktop(mesa()).unwrap(); } escutar(|| {}) });
        thread::sleep(Duration::from_millis(400));
        let utf = |t: &str| t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
        let marca = |n| unsafe { RegisterClipboardFormatW(n) };
        let copia = |t: &str, extra: Vec<(u32, Vec<u8>)>| { let mut c = vec![(13, utf(t))]; c.extend(extra); crate::area::devolver(&c).unwrap(); thread::sleep(Duration::from_millis(250)); };
        let lista = || LISTA.lock().unwrap().v.iter().map(|c| c.texto.clone()).collect::<Vec<_>>();
        copia("ação", vec![]);
        copia("senha 1", vec![(marca(w!("ExcludeClipboardContentFromMonitorProcessing")), vec![1])]);
        copia("senha 2", vec![(marca(w!("CanIncludeInClipboardHistory")), vec![0; 4])]);
        copia("senha 3", vec![(marca(w!("Clipboard Viewer Ignore")), vec![1])]);
        copia("pode", vec![(marca(w!("CanIncludeInClipboardHistory")), vec![1, 0, 0, 0])]);
        assert_eq!(lista(), ["pode", "ação"]);
        // O Alt+T copia e devolve o que estava la: nada disso e novidade.
        pausar(true); copia("selecionado", vec![]); crate::area::devolver(&vec![(13, utf("ação"))]).unwrap(); pausar(false);
        thread::sleep(Duration::from_millis(250));
        assert_eq!(lista(), ["pode", "ação"]);
        let id = LISTA.lock().unwrap().v[1].id;
        copia_usar(id).unwrap();
        thread::sleep(Duration::from_millis(250));
        assert_eq!(lista(), ["ação", "pode"]);
        assert!(copia_usar(9999).is_err());
    }
    /// So o que a pessoa fixou pode ir para o disco.
    #[test]
    fn so_as_fixadas_sao_guardadas() {
        let mut l = nova();
        l.entra("segredo".into(), 1); l.entra("endereço".into(), 2);
        l.v[0].fixa = true;
        let g = l.guardar();
        assert!(!g.to_string().contains("segredo"));
        let mut n = nova();
        n.abrir(&g);
        assert_eq!((n.v.len(), n.v[0].texto.as_str(), n.v[0].fixa, n.ligada), (1, "endereço", true, true));
        n.abrir(&Value::Null);
        assert!(n.ligada);
    }
}
