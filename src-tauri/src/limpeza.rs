//! Limpeza do PC: arquivos que sobram, o que abre com o Windows e desinstalar programas.
use crate::{ajustes, pc};
use serde::Serialize;
use std::{collections::HashSet, fs, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command, time::Duration};
use winreg::{enums::*, RegKey, RegValue};

// --- Arquivos que sobram ---
#[derive(Serialize, Default)]
pub struct Limpeza { arquivos: u64, bytes: u64, em_uso: u64 }
#[derive(Serialize)]
pub struct Sobra { id: &'static str, titulo: &'static str, desc: &'static str, arquivos: u64, bytes: u64, marcado: bool, obs: Option<String> }

const SOBRAS: &[(&str, &str, &str, bool)] = &[
    ("temp", "Arquivos temporários", "Restos de programas, só os seus e parados há mais de 2 dias.", true),
    ("navegador", "Cache dos navegadores", "Cópias de sites do Chrome e do Edge. Não apaga senhas, histórico nem logins.", true),
    ("miniaturas", "Miniaturas de imagens", "O Windows cria de novo quando precisa.", true),
    ("falhas", "Relatórios de programas que travaram", "Só servem para quem investiga o erro.", true),
    ("lixeira", "Lixeira", "O que você já jogou fora. Depois disso não dá para recuperar.", false),
];

fn local(p: &str) -> Option<PathBuf> { std::env::var_os("LOCALAPPDATA").map(|b| PathBuf::from(b).join(p)) }

/// Arquivos da pasta sem mudanca ha mais que `idade`. Nao segue atalhos de pasta.
fn juntar(d: &Path, idade: Duration, v: &mut Vec<(PathBuf, u64)>) {
    let Ok(l) = fs::read_dir(d) else { return };
    for e in l.flatten() {
        let Ok(m) = e.metadata() else { continue };
        if m.file_type().is_symlink() { continue; }
        if m.is_dir() { juntar(&e.path(), idade, v); }
        else if idade.is_zero() || m.modified().ok().and_then(|t| t.elapsed().ok()).is_some_and(|t| t > idade) { v.push((e.path(), m.len())); }
    }
}

/// So as pastas de cache de cada perfil; o resto do perfil (senhas, historico, logins) nunca entra.
fn caches(dados: &Path, v: &mut Vec<(PathBuf, u64)>) {
    for perfil in fs::read_dir(dados).into_iter().flatten().flatten() {
        for c in [r"Cache\Cache_Data", "Code Cache"] { juntar(&perfil.path().join(c), Duration::ZERO, v); }
    }
}

fn arquivos(id: &str) -> (Vec<(PathBuf, u64)>, Option<String>) {
    let (mut v, mut obs) = (vec![], None);
    match id {
        "temp" => if let Some(p) = local("Temp") { juntar(&p, Duration::from_secs(172_800), &mut v) },
        "falhas" => if let Some(p) = local("CrashDumps") { juntar(&p, Duration::ZERO, &mut v) },
        "miniaturas" => if let Some(p) = local(r"Microsoft\Windows\Explorer") {
            juntar(&p, Duration::ZERO, &mut v);
            v.retain(|(p, _)| p.file_name().map(|n| n.to_string_lossy().to_lowercase()).is_some_and(|n| n.starts_with("thumbcache_") && n.ends_with(".db")));
        },
        "navegador" => {
            let abertos = pc::nomes_abertos();
            let mut fora = vec![];
            for (nome, exe, dados) in [("Chrome", "chrome.exe", r"Google\Chrome\User Data"), ("Edge", "msedge.exe", r"Microsoft\Edge\User Data")] {
                let Some(d) = local(dados).filter(|d| d.is_dir()) else { continue };
                // Mexer no cache com o navegador aberto pode estragar o que ele esta usando.
                if abertos.contains(exe) { fora.push(nome) } else { caches(&d, &mut v) }
            }
            if !fora.is_empty() { obs = Some(format!("{} aberto: feche para limpar.", fora.join(" e "))); }
        }
        _ => {}
    }
    (v, obs)
}

fn lixeira() -> (u64, u64) {
    use windows::Win32::UI::Shell::{SHQueryRecycleBinW, SHQUERYRBINFO};
    let mut i = SHQUERYRBINFO { cbSize: std::mem::size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    match unsafe { SHQueryRecycleBinW(None, &mut i) } { Ok(()) => (i.i64NumItems as u64, i.i64Size as u64), Err(_) => (0, 0) }
}

#[tauri::command(async)]
pub fn sobras_ver() -> Vec<Sobra> {
    SOBRAS.iter().map(|&(id, titulo, desc, marcado)| {
        if id == "lixeira" { let (arquivos, bytes) = lixeira(); return Sobra { id, titulo, desc, arquivos, bytes, marcado, obs: None }; }
        let (v, obs) = arquivos(id);
        Sobra { id, titulo, desc, arquivos: v.len() as u64, bytes: v.iter().map(|x| x.1).sum(), marcado, obs }
    }).collect()
}

/// A tela ja mostrou os tamanhos e perguntou antes.
#[tauri::command(async)]
pub fn sobras_limpar(ids: Vec<String>) -> Limpeza {
    let mut r = Limpeza::default();
    for &(id, ..) in SOBRAS.iter().filter(|s| ids.iter().any(|i| i == s.0)) {
        if id == "lixeira" {
            use windows::Win32::UI::Shell::{SHEmptyRecycleBinW, SHERB_NOCONFIRMATION, SHERB_NOPROGRESSUI, SHERB_NOSOUND};
            let (n, b) = lixeira();
            if n == 0 { continue; }
            if unsafe { SHEmptyRecycleBinW(None, None, SHERB_NOCONFIRMATION | SHERB_NOPROGRESSUI | SHERB_NOSOUND) }.is_ok() { r.arquivos += n; r.bytes += b; } else { r.em_uso += n; }
            continue;
        }
        for (p, t) in arquivos(id).0 { if fs::remove_file(p).is_ok() { r.arquivos += 1; r.bytes += t; } else { r.em_uso += 1; } }
    }
    r
}

// --- O que abre com o Windows. Liga e desliga do mesmo jeito que o Gerenciador de Tarefas, sem apagar nada. ---
#[derive(Serialize)]
pub struct Inicio { id: String, nome: String, ligado: bool, admin: bool, sumiu: bool }

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";
const RUN32: &str = r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Run";
const APROVADOS: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved";
/// (id, do PC todo, chave de onde vem ou vazio se for pasta, chave onde o Windows guarda ligado/desligado)
const FONTES: &[(&str, bool, &str, &str)] = &[
    ("u", false, RUN, "Run"), ("m", true, RUN, "Run"), ("w", true, RUN32, "Run32"), ("pu", false, "", "StartupFolder"), ("pm", true, "", "StartupFolder"),
];
fn raiz(pc: bool) -> RegKey { RegKey::predef(if pc { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER }) }

/// Troca %windir% e parecidos pelo valor.
fn expandir(t: &str) -> String {
    let p: Vec<_> = t.split('%').collect();
    if p.len() < 3 { return t.into(); }
    p.iter().enumerate().map(|(i, x)| if i % 2 == 1 && i + 1 < p.len() { std::env::var(x).unwrap_or_else(|_| format!("%{x}%")) } else { x.to_string() }).collect()
}
/// Separa o programa do resto da linha de comando, com ou sem aspas.
fn separar(c: &str) -> (String, String) {
    let c = expandir(c.trim());
    if let Some((e, r)) = c.strip_prefix('"').and_then(|r| r.split_once('"')) { return (e.into(), r.trim().into()); }
    let fim = c.to_ascii_lowercase().find(".exe").map_or_else(|| c.find(' ').unwrap_or(c.len()), |i| i + 4);
    (c[..fim].into(), c[fim..].trim().into())
}

fn itens_da_fonte(&(_, pc, chave, _): &(&str, bool, &str, &str)) -> Vec<(String, String)> {
    if !chave.is_empty() {
        let Ok(k) = raiz(pc).open_subkey(chave) else { return vec![] };
        return k.enum_values().flatten().filter(|(n, _)| !n.is_empty()).filter_map(|(n, _)| k.get_value::<String, _>(&n).ok().map(|v| (n, v))).collect();
    }
    let base = std::env::var_os(if pc { "ProgramData" } else { "APPDATA" }).map(PathBuf::from).unwrap_or_default();
    fs::read_dir(base.join(r"Microsoft\Windows\Start Menu\Programs\Startup")).into_iter().flatten().flatten()
        .map(|e| (e.file_name().to_string_lossy().into_owned(), e.path().display().to_string())).filter(|(n, _)| !n.eq_ignore_ascii_case("desktop.ini")).collect()
}
/// Sem registro, ou com o primeiro byte par, esta ligado.
fn ligado(k: &RegKey, grupo: &str, nome: &str) -> bool {
    k.open_subkey(format!(r"{APROVADOS}\{grupo}")).and_then(|k| k.get_raw_value(nome)).map_or(true, |v| v.bytes.first().is_none_or(|b| b % 2 == 0))
}
fn marca(ligar: bool) -> Vec<u8> {
    let mut b = vec![if ligar { 2u8 } else { 3 }, 0, 0, 0];
    let t = if ligar { 0 } else { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64 / 100 + 116_444_736_000_000_000) };
    b.extend(t.to_le_bytes());
    b
}

#[tauri::command(async)]
pub fn inicio_lista() -> Vec<Inicio> {
    let mut v: Vec<Inicio> = FONTES.iter().flat_map(|f| itens_da_fonte(f).into_iter().filter(|(n, _)| n != "SecurityHealth").map(move |(n, cmd)| {
        let pasta = f.2.is_empty();
        let exe = separar(&cmd).0;
        let generico = ["rundll32.exe", "cmd.exe", "powershell.exe", "explorer.exe", "wscript.exe"].iter().any(|x| exe.to_lowercase().ends_with(x));
        let nome = if pasta { n.trim_end_matches(".lnk").to_string() } else if generico { n.clone() } else { pc::descricao(Path::new(&exe)).unwrap_or_else(|| n.clone()) };
        Inicio { id: format!("{}|{n}", f.0), nome, ligado: ligado(&raiz(f.1), f.3, &n), admin: f.1, sumiu: !pasta && exe.contains('\\') && fs::symlink_metadata(&exe).is_err() }
    })).collect();
    v.sort_by_key(|i| (!i.ligado, i.nome.to_lowercase()));
    v
}

#[tauri::command(async)]
pub fn inicio_mudar(id: String, ligar: bool) -> Result<(), String> {
    let (f, nome) = id.split_once('|').ok_or("item desconhecido")?;
    let f = FONTES.iter().find(|x| x.0 == f).ok_or("item desconhecido")?;
    if !itens_da_fonte(f).iter().any(|(n, _)| n == nome) { return Err("Esse programa não abre mais com o Windows.".into()); }
    let (chave, b) = (format!(r"{APROVADOS}\{}", f.3), marca(ligar));
    if f.1 {
        let n = nome.replace('\'', "''");
        let l = b.iter().map(u8::to_string).collect::<Vec<_>>().join(",");
        ajustes::como_admin(&format!("$p='Registry::HKEY_LOCAL_MACHINE\\{chave}';if(!(Test-Path $p)){{New-Item -Path $p -Force|Out-Null}};New-ItemProperty -LiteralPath $p -Name '{n}' -PropertyType Binary -Value ([byte[]]({l})) -Force|Out-Null;"))?;
    } else {
        raiz(false).create_subkey(&chave).and_then(|(k, _)| k.set_raw_value(nome, &RegValue { bytes: b, vtype: REG_BINARY })).map_err(|e| e.to_string())?;
    }
    if ligado(&raiz(f.1), f.3, nome) == ligar { Ok(()) } else { Err("O Windows não aceitou a mudança.".into()) }
}

// --- Programas instalados ---
#[derive(Serialize, Clone)]
pub struct Instalado { id: String, nome: String, autor: String, bytes: u64, apoio: bool }

const DESINSTALAR: [(&str, bool, &str); 3] = [
    ("m", true, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
    ("w", true, r"Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall"),
    ("u", false, r"Software\Microsoft\Windows\CurrentVersion\Uninstall"),
];
/// Pecas que outros programas ou o proprio PC usam: aparecem sem o botao de remover.
fn de_apoio(nome: &str) -> bool {
    let n = nome.to_lowercase();
    ["visual c++", ".net", "webview2", "microsoft edge", "driver", "processor graphics", "chipset", "compatibility fix", "windows sdk", "software development kit", "ferramentas de build", "build tools", "vs_"].iter().any(|x| n.contains(x))
}
fn instalados() -> Vec<(Instalado, String)> {
    let (mut v, mut vistos) = (vec![], HashSet::new());
    for (f, pc, base) in DESINSTALAR {
        let Ok(k) = raiz(pc).open_subkey(base) else { continue };
        for id in k.enum_keys().flatten() {
            let Ok(p) = k.open_subkey(&id) else { continue };
            let t = |n: &str| p.get_value::<String, _>(n).unwrap_or_default().trim().to_string();
            let (nome, cmd) = (t("DisplayName"), t("UninstallString"));
            if nome.is_empty() || cmd.is_empty() || p.get_value::<u32, _>("SystemComponent").unwrap_or(0) == 1 || !t("ParentKeyName").is_empty() { continue; }
            if !vistos.insert((nome.clone(), cmd.clone())) { continue; }
            let bytes = p.get_value::<u32, _>("EstimatedSize").unwrap_or(0) as u64 * 1024;
            v.push((Instalado { id: format!("{f}|{id}"), apoio: de_apoio(&nome), nome, autor: t("Publisher"), bytes }, cmd));
        }
    }
    v.sort_by(|a, b| (a.0.apoio, std::cmp::Reverse(a.0.bytes)).cmp(&(b.0.apoio, std::cmp::Reverse(b.0.bytes))));
    v
}
/// O "/I" do Windows Installer abre a manutencao; "/X" vai direto para remover.
fn comando_remover(cmd: &str) -> (String, String) {
    let (exe, resto) = separar(cmd);
    if !exe.to_ascii_lowercase().trim_end_matches(".exe").ends_with("msiexec") { return (exe, resto); }
    let r = if resto.get(..2).is_some_and(|x| x.eq_ignore_ascii_case("/i")) { format!("/X{}", &resto[2..]) } else { resto };
    ("msiexec.exe".into(), r)
}

#[tauri::command(async)]
pub fn instalados_lista() -> Vec<Instalado> { instalados().into_iter().map(|x| x.0).collect() }

/// Abre o desinstalador do proprio programa, que conduz o resto. A tela so manda o id; o comando vem do registro.
#[tauri::command(async)]
pub fn desinstalar(id: String) -> Result<(), String> {
    let (p, cmd) = instalados().into_iter().find(|x| x.0.id == id).ok_or("Esse programa não está mais instalado.")?;
    if p.apoio { return Err(format!("{} é usado por outros programas.", p.nome)); }
    let (exe, resto) = comando_remover(&cmd);
    // Pelo cmd, o Windows mostra o pedido de administrador quando o desinstalador precisa.
    Command::new("cmd").raw_arg(format!("/D /C \"start \"\" \"{exe}\" {resto}\"")).creation_flags(0x0800_0000).status()
        .map_err(|e| e.to_string()).and_then(|s| if s.success() { Ok(()) } else { Err(format!("O desinstalador de {} não abriu.", p.nome)) })
}

/// Telas das Configuracoes do Windows que completam a limpeza.
#[tauri::command]
pub fn windows_tela(qual: String) -> Result<(), String> {
    let t = match qual.as_str() { "inicio" => "ms-settings:startupapps", "apps" => "ms-settings:appsfeatures", "disco" => "ms-settings:storagerecommendations", _ => return Err("tela desconhecida".into()) };
    Command::new("explorer").arg(t).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn separa_programa_e_argumentos() {
        assert_eq!(separar(r#""C:\A B\x.exe" --y z"#), (r"C:\A B\x.exe".into(), "--y z".into()));
        assert_eq!(separar(r"C:\Program Files\JBL\un.exe"), (r"C:\Program Files\JBL\un.exe".into(), String::new()));
        assert!(!separar(r"%windir%\system32\a.exe /q").0.contains('%'));
    }
    #[test]
    fn msi_vai_direto_para_remover() {
        assert_eq!(comando_remover("MsiExec.exe /I{ABC}"), ("msiexec.exe".into(), "/X{ABC}".into()));
        assert_eq!(comando_remover("MsiExec.exe /X{ABC}").1, "/X{ABC}");
        assert_eq!(comando_remover(r#""C:\P\u.exe" /uninstall"#).1, "/uninstall");
    }
    #[test]
    fn marca_de_inicio_segue_o_windows() {
        assert_eq!(marca(true), [2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        assert!(marca(false).len() == 12 && marca(false)[0] == 3 && marca(false)[4..].iter().any(|b| *b != 0));
    }
    /// Usa entradas falsas, criadas e apagadas aqui.
    #[test]
    fn desliga_e_liga_o_inicio_sem_apagar() {
        let (n, id) = ("DevitoTesteInicio", "u|DevitoTesteInicio");
        let run = raiz(false).create_subkey(RUN).unwrap().0;
        run.set_value(n, &r"C:\nao\existe.exe").unwrap();
        let achar = || inicio_lista().into_iter().find(|i| i.id == id).unwrap();
        let antes = achar();
        let r1 = inicio_mudar(id.into(), false); let meio = achar();
        let r2 = inicio_mudar(id.into(), true); let fim = achar();
        run.delete_value(n).unwrap();
        raiz(false).open_subkey_with_flags(format!(r"{APROVADOS}\Run"), KEY_SET_VALUE).unwrap().delete_value(n).unwrap();
        assert!(r1.is_ok() && r2.is_ok());
        assert!(antes.ligado && antes.sumiu && !meio.ligado && fim.ligado);
        assert!(inicio_mudar(id.into(), false).is_err());
    }
    #[test]
    fn desinstalar_roda_o_comando_do_registro() {
        let base = format!(r"{}\DevitoTesteApp", DESINSTALAR[2].2);
        let d = std::env::temp_dir().join(format!("devito teste {}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("tira.cmd"), "@echo %1> \"%~dp0feito.txt\"\r\n@exit\r\n").unwrap();
        let k = raiz(false).create_subkey(&base).unwrap().0;
        k.set_value("DisplayName", &"Devito Teste App").unwrap();
        k.set_value("UninstallString", &format!("\"{}\" /ok", d.join("tira.cmd").display())).unwrap();
        let r = desinstalar("u|DevitoTesteApp".into());
        std::thread::sleep(Duration::from_millis(1500));
        let t = fs::read_to_string(d.join("feito.txt")).unwrap_or_default();
        raiz(false).delete_subkey_all(&base).unwrap();
        let _ = fs::remove_dir_all(&d);
        assert_eq!((r, t.trim()), (Ok(()), "/ok"));
        assert!(desinstalar("u|DevitoTesteApp".into()).is_err());
    }
    #[test]
    fn limpeza_respeita_idade_e_perfil() {
        let b = std::env::temp_dir().join(format!("devito-teste-{}", std::process::id()));
        for p in [r"Default\Cache\Cache_Data", r"Default\Code Cache\js", r"Default\Network"] { fs::create_dir_all(b.join(p)).unwrap(); }
        for p in [r"Default\Cache\Cache_Data\f1", r"Default\Code Cache\js\f2", r"Default\Network\Cookies", r"Default\Login Data"] { fs::write(b.join(p), "abc").unwrap(); }
        let (mut v, mut novos) = (vec![], vec![]);
        caches(&b, &mut v);
        juntar(&b, Duration::from_secs(172_800), &mut novos);
        fs::remove_dir_all(&b).unwrap();
        let mut n: Vec<_> = v.iter().map(|x| x.0.file_name().unwrap().to_string_lossy().into_owned()).collect();
        n.sort();
        assert_eq!(n, ["f1", "f2"]);
        assert!(novos.is_empty());
    }
}
