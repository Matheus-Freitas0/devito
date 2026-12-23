//! Janelas abertas (com previa) e volume.
use std::sync::Mutex;
use windows::{core::BOOL, Win32::{Foundation::{HWND, LPARAM, RECT}, Graphics::Dwm::*, Media::Audio::{Endpoints::IAudioEndpointVolume, *}, System::Com::*, UI::WindowsAndMessaging::*}};

pub struct Aberta { pub id: isize, pub titulo: String, pub minimizada: bool }

unsafe extern "system" fn cada(h: HWND, l: LPARAM) -> BOOL {
    let v = &mut *(l.0 as *mut Vec<Aberta>);
    let mut pid = 0;
    GetWindowThreadProcessId(h, Some(&mut pid));
    let mut oculta = 0u32;
    let _ = DwmGetWindowAttribute(h, DWMWA_CLOAKED, &mut oculta as *mut _ as _, 4);
    let ferramenta = GetWindowLongW(h, GWL_EXSTYLE) as u32 & (WS_EX_TOOLWINDOW.0 | WS_EX_TRANSPARENT.0 | WS_EX_NOACTIVATE.0) != 0;
    if IsWindowVisible(h).as_bool() && oculta == 0 && !ferramenta && pid != std::process::id() && GetWindow(h, GW_OWNER).unwrap_or_default().is_invalid() {
        let mut b = [0u16; 200];
        let n = GetWindowTextW(h, &mut b) as usize;
        if n > 0 && crate::janelas::classe(h) != "Progman" { v.push(Aberta { id: h.0 as isize, titulo: String::from_utf16_lossy(&b[..n]), minimizada: IsIconic(h).as_bool() }); }
    }
    BOOL((v.len() < 12) as i32)
}
/// As quatro janelas usadas por ultimo, sem contar a que ja esta na frente.
pub fn abertas(menos: HWND) -> Vec<Aberta> { let mut v = todas(); v.retain(|a| a.id != menos.0 as isize); v.truncate(4); v }
fn todas() -> Vec<Aberta> {
    let mut v: Vec<Aberta> = vec![];
    unsafe { let _ = EnumWindows(Some(cada), LPARAM(&mut v as *mut _ as isize)); }
    v
}
pub fn trazer(id: isize) -> Result<(), String> {
    if !todas().iter().any(|a| a.id == id) { return Err("Essa janela já foi fechada.".into()); }
    let h = HWND(id as *mut _);
    unsafe {
        if IsIconic(h).as_bool() { let _ = ShowWindow(h, SW_RESTORE); }
        let _ = SetForegroundWindow(h);
    }
    Ok(())
}

static PREVIAS: Mutex<Vec<isize>> = Mutex::new(vec![]);
/// O proprio Windows desenha a previa; o Devito nao captura nem guarda a imagem das janelas.
/// Cada caixa em pixels da janela da roda: x, y, largura, altura.
pub fn previas(m: HWND, lista: &[(isize, [i32; 4])]) {
    limpar_previas();
    let mut g = PREVIAS.lock().unwrap();
    for &(id, c) in lista {
        unsafe {
            let t = match DwmRegisterThumbnail(m, HWND(id as *mut _)) { Ok(t) => t, Err(e) => { eprintln!("prévia: {e}"); continue } };
            let s = DwmQueryThumbnailSourceSize(t).unwrap_or_default();
            // Mantem a proporcao dentro da caixa.
            let e = (c[2] as f64 / s.cx.max(1) as f64).min(c[3] as f64 / s.cy.max(1) as f64);
            let (w, a) = ((s.cx as f64 * e) as i32, (s.cy as f64 * e) as i32);
            let (x, y) = (c[0] + (c[2] - w) / 2, c[1] + (c[3] - a) / 2);
            let p = DWM_THUMBNAIL_PROPERTIES { dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE, rcDestination: RECT { left: x, top: y, right: x + w, bottom: y + a }, fVisible: true.into(), ..Default::default() };
            if let Err(e) = DwmUpdateThumbnailProperties(t, &p) { eprintln!("prévia: {e}"); }
            g.push(t);
        }
    }
}
pub fn limpar_previas() { for t in PREVIAS.lock().unwrap().drain(..) { unsafe { let _ = DwmUnregisterThumbnail(t); } } }

/// Le o volume e, se pedido, soma `passo` (de -100 a 100).
pub fn volume(passo: i32) -> Result<u32, String> {
    let f = || unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let e: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let v: IAudioEndpointVolume = e.GetDefaultAudioEndpoint(eRender, eMultimedia)?.Activate(CLSCTX_ALL, None)?;
        let mut n = v.GetMasterVolumeLevelScalar()?;
        if passo != 0 { n = (n + passo as f32 / 100.0).clamp(0.0, 1.0); v.SetMasterVolumeLevelScalar(n, &crate::avisos::DEVITO)?; }
        windows::core::Result::Ok((n * 100.0).round() as u32)
    };
    f().map_err(|_| "Não achei a saída de som.".into())
}
