//! Leitura do estado do PC: processador, memoria, discos, rede e processos.
use serde::Serialize;
use std::{collections::{HashMap, HashSet}, path::{Path, PathBuf}, sync::Mutex, thread, time::{Duration, Instant}};
use sysinfo::{Disks, Networks, ProcessesToUpdate, System};

/// Uso do processador nos ultimos 80 segundos. Fica aqui porque a pagina do painel nem sempre existe.
static HISTORICO: Mutex<Vec<f32>> = Mutex::new(vec![]);
#[tauri::command]
pub fn pc_historico() -> Vec<f32> { HISTORICO.lock().unwrap().clone() }

pub struct Monitor(Mutex<Interno>);
struct Interno { sys: System, redes: Networks, ultima: Instant, medido: Instant }

#[derive(Serialize)]
pub struct Disco { nome: String, total: u64, livre: u64 }
#[derive(Serialize)]
pub struct Grupo { exe: String, nome: String, memoria: u64, cpu: f32, partes: u32, protegido: bool }
#[derive(Serialize)]
pub struct Estado {
    cpu: f32, cpu_nome: String, nucleos: usize, mem_total: u64, mem_usada: u64,
    ligado_seg: u64, sistema: String, baixando: u64, enviando: u64, discos: Vec<Disco>,
}

impl Monitor {
    pub fn novo() -> Self {
        let mut sys = System::new();
        sys.refresh_cpu_all();
        sys.refresh_memory();
        Self(Mutex::new(Interno { sys, redes: Networks::new_with_refreshed_list(), ultima: Instant::now(), medido: Instant::now() }))
    }
    /// Mede processador e memoria a cada dois segundos, para a capsula e o historico.
    pub fn vigiar(app: tauri::AppHandle) {
        use tauri::Manager;
        thread::spawn(move || loop {
            thread::sleep(Duration::from_secs(2));
            if !crate::ilha::NA_TELA.load(std::sync::atomic::Ordering::Relaxed) { continue; }
            let (c, m) = { let e = app.state::<Monitor>(); let mut g = e.0.lock().unwrap(); g.medir(); (g.sys.global_cpu_usage(), g.sys.used_memory() as f32 / g.sys.total_memory().max(1) as f32 * 100.0) };
            { let mut h = HISTORICO.lock().unwrap(); h.push(c); if h.len() > 40 { h.remove(0); } }
            crate::ilha::pedir(crate::ilha::Pedido::Pc(c, m));
        });
    }
}

impl Interno {
    /// Duas leituras coladas dariam um uso sem sentido: a segunda aproveita a primeira.
    fn medir(&mut self) { if self.medido.elapsed() > Duration::from_millis(900) { self.medido = Instant::now(); self.sys.refresh_cpu_usage(); self.sys.refresh_memory(); } }
}

#[tauri::command]
pub fn pc_estado(m: tauri::State<'_, Monitor>) -> Estado {
    let mut g = m.0.lock().unwrap();
    g.medir();
    g.redes.refresh(true);
    let seg = g.ultima.elapsed().as_secs_f64().max(0.2);
    g.ultima = Instant::now();
    let (rx, tx) = g.redes.iter().fold((0, 0), |a, (_, d)| (a.0 + d.received(), a.1 + d.transmitted()));
    Estado {
        cpu: g.sys.global_cpu_usage(),
        cpu_nome: g.sys.cpus().first().map(|c| c.brand().trim().to_string()).unwrap_or_default(),
        nucleos: g.sys.cpus().len(),
        mem_total: g.sys.total_memory(),
        mem_usada: g.sys.used_memory(),
        ligado_seg: System::uptime(),
        sistema: System::long_os_version().unwrap_or_default(),
        baixando: (rx as f64 / seg) as u64,
        enviando: (tx as f64 / seg) as u64,
        discos: Disks::new_with_refreshed_list().iter().map(|d| Disco {
            nome: d.mount_point().display().to_string(), total: d.total_space(), livre: d.available_space(),
        }).collect(),
    }
}

/// O que nao pode ser fechado por aqui: o Windows, a protecao e o proprio Devito. Sem caminho visivel tambem conta,
/// porque so acontece com processos do sistema ou abertos como administrador.
fn protegido(exe: &str, caminho: Option<&Path>) -> bool {
    const NOMES: &[&str] = &["msmpeng.exe", "nissrv.exe", "devito.exe", "msedgewebview2.exe"];
    let Some(c) = caminho else { return true };
    let win = std::env::var("windir").unwrap_or_else(|_| r"C:\Windows".into()).to_lowercase() + r"\";
    let c = c.to_string_lossy().to_lowercase();
    NOMES.contains(&exe.to_lowercase().as_str()) || (c.starts_with(&win) && !c.ends_with(r"\notepad.exe") && !c.ends_with(r"\mspaint.exe"))
}

/// O nome que o programa da a si mesmo ("Google Chrome" em vez de chrome.exe). Le o arquivo uma vez so.
pub fn descricao(exe: &Path) -> Option<String> {
    static C: Mutex<Option<HashMap<PathBuf, Option<String>>>> = Mutex::new(None);
    let mut c = C.lock().unwrap();
    c.get_or_insert_with(HashMap::new).entry(exe.into()).or_insert_with(|| ler_descricao(exe)).clone()
}
fn ler_descricao(exe: &Path) -> Option<String> {
    use windows::{core::{w, HSTRING}, Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW}};
    let h = HSTRING::from(exe.as_os_str());
    unsafe {
        let n = GetFileVersionInfoSizeW(&h, None);
        if n == 0 { return None; }
        let mut b = vec![0u8; n as usize];
        GetFileVersionInfoW(&h, None, n, b.as_mut_ptr() as _).ok()?;
        let (mut p, mut t) = (std::ptr::null_mut(), 0u32);
        if !VerQueryValueW(b.as_ptr() as _, w!("\\VarFileInfo\\Translation"), &mut p, &mut t).as_bool() || t < 4 { return None; }
        let (lingua, pagina) = (*(p as *const u16), *(p as *const u16).add(1));
        let q = HSTRING::from(format!(r"\StringFileInfo\{lingua:04x}{pagina:04x}\FileDescription"));
        if !VerQueryValueW(b.as_ptr() as _, &q, &mut p, &mut t).as_bool() || t == 0 { return None; }
        let s = String::from_utf16_lossy(std::slice::from_raw_parts(p as *const u16, t as usize));
        let s = s.split('\0').next().unwrap_or("").trim().to_string();
        (!s.is_empty() && s.chars().count() <= 60).then_some(s)
    }
}

/// Todos os processos, somados por programa, do que mais ocupa memoria para o que menos ocupa.
#[tauri::command(async)]
pub fn pc_programas(m: tauri::State<'_, Monitor>) -> Vec<Grupo> {
    let mut g = m.0.lock().unwrap();
    g.sys.refresh_processes(ProcessesToUpdate::All, true);
    let mut v: HashMap<String, Grupo> = HashMap::new();
    for p in g.sys.processes().values() {
        let exe = p.name().to_string_lossy().into_owned();
        let prot = protegido(&exe, p.exe());
        let x = v.entry(exe.to_lowercase()).or_insert_with(|| Grupo {
            nome: p.exe().and_then(descricao).unwrap_or_else(|| exe.strip_suffix(".exe").unwrap_or(&exe).into()), exe, memoria: 0, cpu: 0.0, partes: 0, protegido: false,
        });
        x.memoria += p.memory(); x.cpu += p.cpu_usage(); x.partes += 1; x.protegido |= prot;
    }
    let mut v: Vec<_> = v.into_values().collect();
    v.sort_by(|a, b| b.memoria.cmp(&a.memoria));
    v
}

fn abertos() -> System { let mut s = System::new(); s.refresh_processes(ProcessesToUpdate::All, true); s }
pub fn nomes_abertos() -> HashSet<String> { abertos().processes().values().map(|p| p.name().to_string_lossy().to_lowercase()).collect() }

/// Pede para as janelas desses processos fecharem, como clicar no X.
fn pedir_para_fechar(pids: &HashSet<u32>) {
    use windows::{core::BOOL, Win32::{Foundation::{HWND, LPARAM, WPARAM}, UI::WindowsAndMessaging::*}};
    unsafe extern "system" fn cada(h: HWND, l: LPARAM) -> BOOL {
        let mut pid = 0;
        GetWindowThreadProcessId(h, Some(&mut pid));
        if (*(l.0 as *const HashSet<u32>)).contains(&pid) && IsWindowVisible(h).as_bool() { let _ = PostMessageW(Some(h), WM_CLOSE, WPARAM(0), LPARAM(0)); }
        BOOL(1)
    }
    unsafe { let _ = EnumWindows(Some(cada), LPARAM(pids as *const _ as isize)); }
}

/// Fecha um programa. Sem `forcar`, pede com educacao e espera ate 4 segundos, para ele poder salvar.
/// Devolve quantas partes continuam abertas.
#[tauri::command(async)]
pub fn programa_fechar(exe: String, forcar: bool) -> Result<usize, String> {
    let alvo = |s: &System| -> Vec<(u32, Option<PathBuf>)> {
        s.processes().values().filter(|p| p.name().to_string_lossy().eq_ignore_ascii_case(&exe)).map(|p| (p.pid().as_u32(), p.exe().map(Into::into))).collect()
    };
    let s = abertos();
    let v = alvo(&s);
    if v.is_empty() { return Ok(0); }
    if v.iter().any(|(id, c)| *id == std::process::id() || protegido(&exe, c.as_deref())) { return Err("Esse faz parte do Windows, do Devito ou foi aberto como administrador.".into()); }
    if forcar { for p in s.processes().values().filter(|p| v.iter().any(|x| x.0 == p.pid().as_u32())) { p.kill(); } }
    else { pedir_para_fechar(&v.iter().map(|x| x.0).collect()); }
    let ini = Instant::now();
    loop {
        thread::sleep(Duration::from_millis(400));
        let n = alvo(&abertos()).iter().filter(|x| v.iter().any(|y| y.0 == x.0)).count();
        if n == 0 || ini.elapsed() > Duration::from_secs(4) { return Ok(n); }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn protege_o_windows_e_o_devito() {
        assert!(protegido("svchost.exe", Some(Path::new(r"C:\Windows\System32\svchost.exe"))));
        assert!(protegido("System", None));
        assert!(protegido("Devito.exe", Some(Path::new(r"C:\x\Devito.exe"))));
        assert!(!protegido("chrome.exe", Some(Path::new(r"C:\Program Files\Google\Chrome\Application\chrome.exe"))));
        assert!(programa_fechar("svchost.exe".into(), true).is_err());
    }
    /// Abre um programa so deste teste (copia do ping com outro nome) e fecha a forca.
    #[test]
    fn fecha_so_o_programa_pedido() {
        let c = std::env::temp_dir().join(format!("devito-alvo-{}.exe", std::process::id()));
        std::fs::copy(r"C:\Windows\System32\ping.exe", &c).unwrap();
        let mut f = std::process::Command::new(&c).args(["-n", "60", "127.0.0.1"]).stdout(std::process::Stdio::null()).spawn().unwrap();
        thread::sleep(Duration::from_millis(500));
        let r = programa_fechar(c.file_name().unwrap().to_string_lossy().into_owned(), true);
        let _ = f.kill(); let _ = f.wait();
        thread::sleep(Duration::from_millis(200));
        let _ = std::fs::remove_file(&c);
        assert_eq!(r, Ok(0));
    }
}
