//! Ajustes do Windows. O valor anterior e guardado antes de cada mudanca, para poder voltar.
use base64::Engine;
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, os::windows::process::CommandExt, path::PathBuf, process::Command};
use winreg::{enums::*, RegKey};

const SEM_JANELA: u32 = 0x0800_0000;

#[derive(Clone, Copy)]
enum V { D(u32), S(&'static str) }
#[derive(Clone, Copy)]
struct R { hklm: bool, chave: &'static str, nome: &'static str, valor: V }
struct Ajuste { id: &'static str, grupo: &'static str, titulo: &'static str, desc: &'static str, regs: &'static [R],
    /// Tela das Configuracoes, quando o Windows so aceita a mudanca feita pela pessoa.
    abrir: Option<&'static str> }

const fn u(chave: &'static str, nome: &'static str, valor: V) -> R { R { hklm: false, chave, nome, valor } }
const fn m(chave: &'static str, nome: &'static str, valor: V) -> R { R { hklm: true, chave, nome, valor } }

const ADV: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced";
const CDM: &str = r"Software\Microsoft\Windows\CurrentVersion\ContentDeliveryManager";
const DESK: &str = r"Control Panel\Desktop";
const MOUSE: &str = r"Control Panel\Mouse";
const EDGE: &str = r"SOFTWARE\Policies\Microsoft\Edge";

macro_rules! aj { ($id:literal, $g:literal, $t:literal, $d:literal, [$($r:expr),+ $(,)?]) => {
    Ajuste { id: $id, grupo: $g, titulo: $t, desc: $d, regs: &[$($r),+], abrir: None } } }

static AJUSTES: &[Ajuste] = &[
    aj!("fechar", "Velocidade", "Fechar apps travados mais rápido", "Espera 2 segundos em vez de 5 ao desligar.", [u(DESK, "WaitToKillAppTimeout", V::S("2000")), u(DESK, "HungAppTimeout", V::S("2000"))]),
    aj!("menus", "Velocidade", "Menus sem demora", "Reduz a pausa antes de abrir submenus.", [u(DESK, "MenuShowDelay", V::S("50"))]),
    aj!("inicio", "Velocidade", "Abrir apps de inicialização sem espera", "Tira a pausa que o Windows faz ao entrar.", [u(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Serialize", "StartupDelayInMSec", V::D(0))]),
    aj!("transp", "Velocidade", "Sem transparência", "Alivia placas de vídeo mais fracas.", [u(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize", "EnableTransparency", V::D(0))]),
    // A protecao UCPD do Windows recusa esta mudanca vinda de programas, ate como administrador. Aqui so se le.
    Ajuste { id: "widgets", grupo: "Velocidade", titulo: "Desligar Widgets", desc: "Remove o painel de notícias da barra. O Windows só deixa você mudar: na tela que abre, desligue \"Widgets\".",
        regs: &[u(ADV, "TaskbarDa", V::D(0))], abrir: Some("ms-settings:taskbar") },
    aj!("p2p", "Velocidade", "Não enviar atualizações a outros PCs", "Baixa atualizações só da Microsoft.", [m(r"SOFTWARE\Policies\Microsoft\Windows\DeliveryOptimization", "DODownloadMode", V::D(0))]),
    aj!("edge", "Velocidade", "Edge sem ficar em segundo plano", "O Edge só abre quando você usa.", [m(EDGE, "StartupBoostEnabled", V::D(0)), m(EDGE, "BackgroundModeEnabled", V::D(0))]),
    aj!("mouse", "Jogos", "Mouse sem aceleração", "O cursor segue a mão com precisão.", [u(MOUSE, "MouseSpeed", V::S("0")), u(MOUSE, "MouseThreshold1", V::S("0")), u(MOUSE, "MouseThreshold2", V::S("0"))]),
    aj!("gpu", "Jogos", "Agendamento de GPU por hardware", "Pode reduzir o atraso. Pede reinício.", [m(r"SYSTEM\CurrentControlSet\Control\GraphicsDrivers", "HwSchMode", V::D(2))]),
    aj!("modojogo", "Jogos", "Modo de Jogo ligado", "O Windows prioriza o jogo aberto.", [u(r"Software\Microsoft\GameBar", "AutoGameModeEnabled", V::D(1))]),
    aj!("dvr", "Jogos", "Sem gravação em segundo plano", "Desliga a captura automática da Game Bar.", [u(r"System\GameConfigStore", "GameDVR_Enabled", V::D(0)), u(r"Software\Microsoft\Windows\CurrentVersion\GameDVR", "AppCaptureEnabled", V::D(0))]),
    aj!("aderencia", "Jogos", "Sem aviso das teclas de aderência", "Apertar Shift 5 vezes não interrompe.", [u(r"Control Panel\Accessibility\StickyKeys", "Flags", V::S("506"))]),
    aj!("anuncio", "Privacidade", "Sem ID de anúncio", "Apps não usam seu ID para propaganda.", [u(r"Software\Microsoft\Windows\CurrentVersion\AdvertisingInfo", "Enabled", V::D(0))]),
    aj!("iniciar", "Privacidade", "Sem sugestões no Iniciar", "Tira propagandas do menu Iniciar.", [u(CDM, "SystemPaneSuggestionsEnabled", V::D(0)), u(CDM, "SubscribedContent-338388Enabled", V::D(0)), u(CDM, "SubscribedContent-338389Enabled", V::D(0))]),
    aj!("bloqueio", "Privacidade", "Sem dicas na tela de bloqueio", "Mostra só a imagem.", [u(CDM, "RotatingLockScreenOverlayEnabled", V::D(0)), u(CDM, "SubscribedContent-338387Enabled", V::D(0))]),
    aj!("config", "Privacidade", "Sem sugestões nas Configurações", "Remove ofertas do app Configurações.", [u(CDM, "SubscribedContent-338393Enabled", V::D(0)), u(CDM, "SubscribedContent-353694Enabled", V::D(0)), u(CDM, "SubscribedContent-353696Enabled", V::D(0))]),
    aj!("silencioso", "Privacidade", "Sem apps instalados sozinhos", "Bloqueia apps sugeridos pela loja.", [u(CDM, "SilentInstalledAppsEnabled", V::D(0))]),
    aj!("bing", "Privacidade", "Pesquisa do Iniciar sem Bing", "Procura só no PC.", [u(r"Software\Policies\Microsoft\Windows\Explorer", "DisableSearchBoxSuggestions", V::D(1))]),
    aj!("telemetria", "Privacidade", "Telemetria mínima", "Envia só o diagnóstico obrigatório.", [m(r"SOFTWARE\Policies\Microsoft\Windows\DataCollection", "AllowTelemetry", V::D(1))]),
    aj!("sobmedida", "Privacidade", "Sem experiências personalizadas", "Seu diagnóstico não vira sugestão.", [u(r"Software\Microsoft\Windows\CurrentVersion\Privacy", "TailoredExperiencesWithDiagnosticDataEnabled", V::D(0))]),
    aj!("atividade", "Privacidade", "Sem histórico de atividades", "Não publica o que você abriu.", [m(r"SOFTWARE\Policies\Microsoft\Windows\System", "PublishUserActivities", V::D(0))]),
    aj!("extensao", "Explorador", "Mostrar extensão dos arquivos", "Ajuda a notar um .exe disfarçado.", [u(ADV, "HideFileExt", V::D(0))]),
    aj!("estepc", "Explorador", "Abrir em Este Computador", "Em vez da página inicial.", [u(ADV, "LaunchTo", V::D(1))]),
    aj!("finalizar", "Explorador", "Finalizar tarefa na barra", "Botão direito no ícone fecha app travado.", [u(r"Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced\TaskbarDeveloperSettings", "TaskbarEndTask", V::D(1))]),
];

#[derive(Serialize, Deserialize, Clone, PartialEq)]
#[serde(tag = "t", content = "v")]
enum Antes { Nada, D(u32), S(String) }
type Copia = HashMap<String, Vec<Antes>>;

#[derive(Serialize)]
pub struct Item { id: &'static str, grupo: &'static str, titulo: &'static str, desc: &'static str, feito: bool, pode_voltar: bool, admin: bool, manual: bool }

fn arquivo(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    let d = crate::dados::pasta(app)?;
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join("ajustes-antes.json"))
}
fn copia(app: &tauri::AppHandle) -> Result<Copia, String> {
    match fs::read_to_string(arquivo(app)?) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| format!("cópia dos ajustes ilegível: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Copia::new()),
        Err(e) => Err(e.to_string()),
    }
}
fn guardar(app: &tauri::AppHandle, c: &Copia) -> Result<(), String> {
    fs::write(arquivo(app)?, serde_json::to_string_pretty(c).unwrap()).map_err(|e| e.to_string())
}

/// Precisa de administrador? Tudo do PC (HKLM), e tambem Software\Policies do usuario: o Windows so deixa ler.
fn admin(r: &R) -> bool { r.hklm || r.chave.to_ascii_lowercase().starts_with(r"software\policies\") }

fn raiz(r: &R) -> RegKey { RegKey::predef(if r.hklm { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER }) }
fn ler(r: &R) -> Result<Antes, String> {
    let k = match raiz(r).open_subkey(r.chave) {
        Ok(k) => k,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Antes::Nada),
        Err(e) => return Err(e.to_string()),
    };
    match k.get_raw_value(r.nome) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Antes::Nada),
        Err(e) => Err(e.to_string()),
        Ok(v) if v.vtype == REG_DWORD => k.get_value::<u32, _>(r.nome).map(Antes::D).map_err(|e| e.to_string()),
        Ok(v) if v.vtype == REG_SZ => k.get_value::<String, _>(r.nome).map(Antes::S).map_err(|e| e.to_string()),
        Ok(_) => Err(format!("{} tem um tipo inesperado; não vou mexer", r.nome)),
    }
}
fn alvo(r: &R) -> Antes { match r.valor { V::D(n) => Antes::D(n), V::S(s) => Antes::S(s.into()) } }

/// Grava o que o usuario pode gravar sozinho. O que pede administrador fica para o `script_admin`.
fn escrever_usuario(regs: &[R], valores: &[Antes]) -> Result<(), String> {
    for (r, v) in regs.iter().zip(valores).filter(|(r, _)| !admin(r)) {
        let e = |e: std::io::Error| format!("{}: {e}", r.nome);
        match v {
            Antes::Nada => match raiz(r).open_subkey_with_flags(r.chave, KEY_SET_VALUE) {
                Ok(k) => match k.delete_value(r.nome) {
                    Err(x) if x.kind() != std::io::ErrorKind::NotFound => return Err(e(x)),
                    _ => {}
                },
                Err(x) if x.kind() == std::io::ErrorKind::NotFound => {}
                Err(x) => return Err(e(x)),
            },
            Antes::D(x) => raiz(r).create_subkey(r.chave).and_then(|(k, _)| k.set_value(r.nome, x)).map_err(e)?,
            Antes::S(x) => raiz(r).create_subkey(r.chave).and_then(|(k, _)| k.set_value(r.nome, x)).map_err(e)?,
        }
    }
    Ok(())
}

/// Monta os comandos para rodar como administrador. Um que falhe nao impede os outros; no fim, $f diz se algum falhou.
/// Com outra conta de administrador, HKCU seria o dela: por isso o usuario vai pelo SID.
fn script_admin(regs: &[R], valores: &[Antes], sid: &str) -> String {
    regs.iter().zip(valores).map(|(r, v)| {
        let p = if r.hklm { format!("Registry::HKEY_LOCAL_MACHINE\\{}", r.chave) } else { format!("Registry::HKEY_USERS\\{sid}\\{}", r.chave) };
        let n = r.nome;
        let cria = format!("if(!(Test-Path '{p}')){{New-Item -Path '{p}' -Force|Out-Null}};");
        let c = match v {
            Antes::Nada => format!("if((Test-Path '{p}') -and ((Get-Item '{p}').GetValueNames() -contains '{n}')){{Remove-ItemProperty -Path '{p}' -Name '{n}'}}"),
            Antes::D(x) => format!("{cria}New-ItemProperty -Path '{p}' -Name '{n}' -PropertyType DWord -Value {x} -Force|Out-Null"),
            Antes::S(x) => format!("{cria}New-ItemProperty -Path '{p}' -Name '{n}' -PropertyType String -Value '{}' -Force|Out-Null", x.replace('\'', "''")),
        };
        format!("try{{{c}}}catch{{$f=1}};")
    }).collect()
}

/// Identificador do usuario atual no Windows.
fn sid() -> Result<String, String> {
    let o = Command::new(r"C:\Windows\System32\whoami.exe").args(["/user", "/fo", "csv", "/nh"]).creation_flags(SEM_JANELA).output().map_err(|e| e.to_string())?;
    let t = String::from_utf8_lossy(&o.stdout).into_owned();
    let s = t.trim().rsplit(',').next().unwrap_or("").trim_matches('"').to_string();
    if s.starts_with("S-1-") && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') { Ok(s) } else { Err("não consegui identificar o usuário do Windows".into()) }
}

/// Grava varios ajustes: cada um por si, e um pedido de permissao so para todos que precisam. Devolve o primeiro erro.
fn escrever(grupos: &[(&[R], Vec<Antes>)]) -> Result<(), String> {
    let mut erro = None;
    let (mut regs, mut vals) = (vec![], vec![]);
    for (rs, vs) in grupos {
        if let Err(e) = escrever_usuario(rs, vs) { erro.get_or_insert(e); }
        for (r, v) in rs.iter().zip(vs).filter(|(r, _)| admin(r)) { regs.push(*r); vals.push(v.clone()); }
    }
    if !regs.is_empty() {
        let r = sid().and_then(|s| como_admin(&script_admin(&regs, &vals, &s)));
        if let Err(e) = r { erro.get_or_insert(e); }
    }
    erro.map_or(Ok(()), Err)
}

/// Roda um comando com a permissao de administrador que o proprio Windows pede na tela.
pub fn como_admin(script: &str) -> Result<(), String> {
    let s = format!("$ErrorActionPreference='Stop';$f=0;{script}exit $f");
    let b: Vec<u8> = s.encode_utf16().flat_map(u16::to_le_bytes).collect();
    let b = base64::engine::general_purpose::STANDARD.encode(b);
    let fora = format!("try{{$p=Start-Process powershell -Verb RunAs -WindowStyle Hidden -Wait -PassThru -ArgumentList '-NoProfile -EncodedCommand {b}';exit $p.ExitCode}}catch{{exit 5}}");
    let st = Command::new("powershell").args(["-NoProfile", "-Command", &fora]).creation_flags(SEM_JANELA).status().map_err(|e| e.to_string())?;
    match st.code() {
        Some(0) => Ok(()),
        Some(5) => Err("O Windows não recebeu a permissão de administrador.".into()),
        _ => Err("O Windows recusou a mudança.".into()),
    }
}

fn achar(id: &str) -> Result<&'static Ajuste, String> { AJUSTES.iter().find(|a| a.id == id).ok_or_else(|| "ajuste desconhecido".into()) }

fn agora(a: &Ajuste) -> Result<Vec<Antes>, String> { a.regs.iter().map(ler).collect() }
fn alvos(a: &Ajuste) -> Vec<Antes> { a.regs.iter().map(alvo).collect() }
fn feito(a: &Ajuste) -> bool { agora(a).is_ok_and(|v| v == alvos(a)) }
/// So ha o que voltar se o valor de agora for diferente do guardado.
fn da_para_voltar(a: &Ajuste, c: &Copia) -> bool { a.abrir.is_none() && c.get(a.id).is_some_and(|v| agora(a).is_ok_and(|x| x != *v)) }

#[tauri::command]
pub fn ajustes_lista(app: tauri::AppHandle) -> Result<Vec<Item>, String> {
    let c = copia(&app)?;
    Ok(AJUSTES.iter().map(|a| Item {
        id: a.id, grupo: a.grupo, titulo: a.titulo, desc: a.desc,
        feito: feito(a), pode_voltar: da_para_voltar(a, &c), admin: a.regs.iter().any(admin), manual: a.abrir.is_some(),
    }).collect())
}

#[derive(Serialize)]
pub struct Resultado { feitos: usize, falhas: Vec<&'static str>, erro: Option<String> }

/// Guarda o valor de agora, muda, confere no registro o que mudou mesmo e tira da copia o que ficou como era.
fn mudar(app: &tauri::AppHandle, quais: &[&'static Ajuste], aplicar: bool) -> Result<Resultado, String> {
    let mut c = copia(app)?;
    let mut grupos: Vec<(&[R], Vec<Antes>)> = vec![];
    for a in quais {
        if aplicar {
            if !da_para_voltar(a, &c) { c.insert(a.id.into(), agora(a)?); }
            grupos.push((a.regs, alvos(a)));
        } else {
            grupos.push((a.regs, c.get(a.id).ok_or("não há valor anterior guardado")?.clone()));
        }
    }
    if aplicar { guardar(app, &c)?; }
    let erro = escrever(&grupos).err();
    let falhas: Vec<_> = quais.iter().zip(&grupos).filter(|(a, (_, v))| !agora(a).is_ok_and(|x| x == *v)).map(|(a, _)| a.titulo).collect();
    for a in quais { if agora(a).is_ok_and(|x| Some(&x) == c.get(a.id)) { c.remove(a.id); } }
    guardar(app, &c)?;
    Ok(Resultado { feitos: quais.len() - falhas.len(), falhas, erro })
}
fn um(app: &tauri::AppHandle, id: &str, aplicar: bool) -> Result<(), String> {
    let a = achar(id)?;
    if let Some(tela) = a.abrir { return Command::new("explorer").arg(tela).spawn().map(|_| ()).map_err(|e| e.to_string()); }
    let r = mudar(app, &[a], aplicar)?;
    if r.falhas.is_empty() { Ok(()) } else { Err(r.erro.unwrap_or_else(|| "O Windows não aceitou a mudança.".into())) }
}

#[tauri::command(async)]
pub fn ajuste_aplicar(app: tauri::AppHandle, id: String) -> Result<(), String> { um(&app, &id, true) }

#[tauri::command(async)]
pub fn ajuste_voltar(app: tauri::AppHandle, id: String) -> Result<(), String> { um(&app, &id, false) }

/// Aplica todos os que faltam, ou volta todos os que o Devito mudou, com um unico pedido de permissao.
#[tauri::command(async)]
pub fn ajustes_todos(app: tauri::AppHandle, aplicar: bool) -> Result<Resultado, String> {
    let c = copia(&app)?;
    let quais: Vec<_> = AJUSTES.iter().filter(|a| if a.abrir.is_some() { false } else if aplicar { !feito(a) } else { da_para_voltar(a, &c) }).collect();
    mudar(&app, &quais, aplicar)
}

#[cfg(test)]
mod testes {
    use super::*;
    const K: &str = r"Software\DevitoTesteAutomatico";
    #[test]
    fn aplicar_e_voltar_devolve_o_valor_original() {
        let (k, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(K).unwrap();
        k.set_value("texto", &"400").unwrap();
        let regs = [u(K, "texto", V::S("50")), u(K, "novo", V::D(1))];
        let antes: Vec<_> = regs.iter().map(|r| ler(r).unwrap()).collect();
        escrever_usuario(&regs, &regs.iter().map(alvo).collect::<Vec<_>>()).unwrap();
        let depois: Vec<_> = regs.iter().map(|r| ler(r).unwrap()).collect();
        escrever_usuario(&regs, &antes).unwrap();
        let fim: Vec<_> = regs.iter().map(|r| ler(r).unwrap()).collect();
        RegKey::predef(HKEY_CURRENT_USER).delete_subkey_all(K).unwrap();
        assert!(antes[0] == Antes::S("400".into()) && antes[1] == Antes::Nada);
        assert!(depois[0] == Antes::S("50".into()) && depois[1] == Antes::D(1));
        assert!(fim == antes);
    }
    #[test]
    fn policies_do_usuario_pede_administrador() {
        assert!(achar("bing").unwrap().regs.iter().all(admin));
        assert!(!achar("menus").unwrap().regs.iter().any(admin));
    }
    /// Roda o script de administrador de verdade, mas numa chave de teste que o usuario pode gravar.
    #[test]
    fn script_de_administrador_grava_volta_e_nao_para_no_erro() {
        const T: &str = r"Software\DevitoTesteScript\Novo";
        let hk = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hk.delete_subkey_all(r"Software\DevitoTesteScript");
        let roda = |s: String| Command::new("powershell").args(["-NoProfile", "-Command", &format!("$ErrorActionPreference='Stop';$f=0;{s}exit $f")]).status().unwrap().code();
        // O primeiro e negado (Policies, sem administrador); os outros tem de ser gravados mesmo assim.
        let regs = [u(r"Software\Policies\DevitoTesteScript", "x", V::D(1)), u(T, "num", V::D(1)), u(T, "txt", V::S("d'agua"))];
        let sid = sid().unwrap();
        let cod = roda(script_admin(&regs, &regs.iter().map(alvo).collect::<Vec<_>>(), &sid));
        let depois: Vec<_> = regs.iter().map(|r| ler(r).unwrap()).collect();
        let cod2 = roda(script_admin(&regs[1..], &[Antes::Nada, Antes::Nada], &sid));
        let fim: Vec<_> = regs.iter().map(|r| ler(r).unwrap()).collect();
        hk.delete_subkey_all(r"Software\DevitoTesteScript").unwrap();
        assert_eq!((cod, cod2), (Some(1), Some(0)));
        assert!(depois[0] == Antes::Nada && depois[1] == Antes::D(1) && depois[2] == Antes::S("d'agua".into()));
        assert!(fim.iter().all(|v| *v == Antes::Nada));
    }
    #[test]
    fn ids_sao_unicos() {
        let mut v: Vec<_> = AJUSTES.iter().map(|a| a.id).collect();
        v.sort(); v.dedup();
        assert_eq!(v.len(), 24);
    }
}
