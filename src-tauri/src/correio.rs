//! E-mail por IMAP: lista, leitura, anexos e marcar como lido. O envio fica em envio.rs. A senha fica no cofre do Windows e so e salva depois que o servidor a aceita.
use serde::Serialize;
use std::{io::{Read, Write}, net::{TcpStream, ToSocketAddrs}, os::windows::process::CommandExt, path::{Path, PathBuf}, process::Command, time::Duration};

fn cofre() -> Result<keyring::Entry, String> { keyring::Entry::new("Devito", "email").map_err(|e| e.to_string()) }
pub(crate) fn guardada() -> Result<Option<(String, String, String)>, String> {
    match cofre()?.get_password() {
        Ok(c) => serde_json::from_str(&c).map(Some).map_err(|_| "configuração do e-mail ilegível".into()),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

// --- Descobrir o provedor pelo endereco, para ninguem precisar saber o que e um servidor IMAP ---
#[derive(Clone, Copy)]
pub(crate) struct Provedor { nome: &'static str, pub(crate) imap: &'static str, web: &'static str, chave: &'static str, passos: &'static [&'static str] }
pub(crate) const GOOGLE: Provedor = Provedor { nome: "Gmail", imap: "imap.gmail.com", web: "https://mail.google.com/", chave: "https://myaccount.google.com/apppasswords",
    passos: &["Abra a página e entre na sua conta do Google.", "Escreva “Devito” no nome e clique em Criar.", "Copie as 16 letras que aparecem e cole aqui embaixo."] };
const MICROSOFT: Provedor = Provedor { nome: "Outlook", imap: "", web: "https://outlook.live.com/mail/", chave: "", passos: &[] };
const YAHOO: Provedor = Provedor { nome: "Yahoo", imap: "imap.mail.yahoo.com", web: "https://mail.yahoo.com/", chave: "https://login.yahoo.com/account/security",
    passos: &["Abra a página e entre na sua conta do Yahoo.", "Escolha gerar uma senha de app e dê o nome “Devito”.", "Copie a senha que aparece e cole aqui embaixo."] };
const APPLE: Provedor = Provedor { nome: "iCloud", imap: "imap.mail.me.com", web: "https://www.icloud.com/mail/", chave: "https://account.apple.com/account/manage",
    passos: &["Abra a página e entre na sua Conta Apple.", "Em Senhas de app, crie uma com o nome “Devito”.", "Copie a senha que aparece e cole aqui embaixo."] };
const fn comum(nome: &'static str, imap: &'static str, web: &'static str) -> Provedor { Provedor { nome, imap, web, chave: "", passos: &[] } }

fn por_dominio(d: &str) -> Option<Provedor> {
    let base = d.split('.').next().unwrap_or("");
    Some(match d {
        "gmail.com" | "googlemail.com" => GOOGLE,
        "icloud.com" | "me.com" | "mac.com" => APPLE,
        "uol.com.br" => comum("UOL", "imap.uol.com.br", "https://email.uol.com.br/"),
        "bol.com.br" => comum("BOL", "imap.bol.com.br", "https://email.bol.uol.com.br/"),
        "terra.com.br" => comum("Terra", "imap.terra.com.br", "https://mail.terra.com.br/"),
        "zoho.com" | "zohomail.com" => comum("Zoho", "imap.zoho.com", "https://mail.zoho.com/"),
        _ if ["outlook", "hotmail", "live", "msn"].contains(&base) => MICROSOFT,
        _ if ["yahoo", "ymail", "rocketmail"].contains(&base) => YAHOO,
        _ => return None,
    })
}
/// Dominio proprio: quem recebe o e-mail (registro MX) diz de qual empresa ele e.
fn por_mx(mx: &str) -> Option<Provedor> {
    let m = mx.to_lowercase();
    let tem = |x: &str| m.contains(x);
    Some(if tem("google.com") || tem("googlemail.com") { Provedor { nome: "Google Workspace", ..GOOGLE } }
    else if tem("outlook.com") { Provedor { nome: "Microsoft 365", web: "https://outlook.office.com/mail/", ..MICROSOFT } }
    else if tem("hostinger") { comum("Hostinger", "imap.hostinger.com", "https://mail.hostinger.com/") }
    else if tem("titan.email") { comum("Titan", "imap.titan.email", "https://app.titan.email/") }
    else if tem("zoho") { comum("Zoho", "imappro.zoho.com", "https://mail.zoho.com/") }
    else if tem("locaweb") { comum("Locaweb", "email-ssl.com.br", "https://webmail-seguro.com.br/") }
    else { return None })
}
pub(crate) fn dominio(email: &str) -> Result<String, String> {
    let e = email.trim().to_lowercase();
    let (u, d) = e.rsplit_once('@').ok_or("Escreva o e-mail completo, como nome@empresa.com.br.")?;
    let ok = !u.is_empty() && !u.contains(char::is_whitespace) && d.contains('.') && !d.starts_with(['.', '-']) && !d.ends_with('.') && d.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'.' || b == b'-');
    if ok { Ok(d.into()) } else { Err("Esse e-mail não parece completo. Confira se faltou algo.".into()) }
}
fn mx(dominio: &str) -> String {
    // O dominio vai por variavel de ambiente: nunca vira parte do comando.
    Command::new("powershell").args(["-NoProfile", "-Command", "(Resolve-DnsName -Name $env:DEVITO_DOM -Type MX -DnsOnly -QuickTimeout -ErrorAction SilentlyContinue).NameExchange"])
        .env("DEVITO_DOM", dominio).creation_flags(0x0800_0000).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default()
}

#[derive(Serialize)]
pub struct Achado { nome: String, servidor: String, web: String, chave: String, passos: Vec<&'static str>, da: bool }

#[tauri::command(async)]
pub fn email_descobrir(email: String) -> Result<Achado, String> {
    let d = dominio(&email)?;
    if let Some(p) = por_dominio(&d).or_else(|| por_mx(&mx(&d))) {
        return Ok(Achado { nome: p.nome.into(), servidor: p.imap.into(), web: p.web.into(), chave: p.chave.into(), passos: p.passos.to_vec(), da: !p.imap.is_empty() });
    }
    let servidor = [format!("imap.{d}"), format!("mail.{d}")].into_iter().find(|h| ligar(h, 4).is_ok()).unwrap_or_default();
    Ok(Achado { nome: d, servidor, web: String::new(), chave: String::new(), passos: vec![], da: true })
}

// --- Leitura ---
#[derive(Serialize, Debug, PartialEq)]
pub struct Carta { uid: u32, lida: bool, de: String, assunto: String, data: String }
#[derive(Serialize, Debug, PartialEq)]
pub struct Caixa { conta: String, web: String, nao_lidas: usize, cartas: Vec<Carta> }
#[derive(Serialize, Debug, PartialEq)]
pub struct Anexo { nome: String, bytes: usize }
/// O html vai como veio: a tela o mostra numa caixa isolada, onde nada roda e nada e baixado sozinho.
#[derive(Serialize, Debug, Default)]
pub struct Mensagem { uid: u32, de: String, para: String, assunto: String, data: String, html: Option<String>, texto: String, anexos: Vec<Anexo>, web: String,
    /// Para responder: a quem, quem mais estava na conversa e de qual mensagem se trata.
    responder: String, outros: Vec<String>, id: String, referencias: String }

pub(crate) fn ligar(host: &str, seg: u64) -> Result<native_tls::TlsStream<TcpStream>, String> {
    let erro = || format!("Não consegui conectar ao servidor {host}. Confira o endereço e a internet.");
    let t = Duration::from_secs(seg);
    let tcp = (host, 993).to_socket_addrs().map_err(|_| erro())?.find_map(|a| TcpStream::connect_timeout(&a, t).ok()).ok_or_else(erro)?;
    let _ = tcp.set_read_timeout(Some(Duration::from_secs(20)));
    let _ = tcp.set_write_timeout(Some(Duration::from_secs(20)));
    native_tls::TlsConnector::new().map_err(|e| e.to_string())?.connect(host, tcp).map_err(|_| erro())
}

fn recusa(host: &str, e: &imap::Error) -> String {
    let imap::Error::No(m) = e else { return "O servidor de e-mail parou de responder. Tente de novo.".into() };
    let m = m.to_lowercase();
    if m.contains("application-specific") || (host == GOOGLE.imap && m.contains("invalid credentials")) { "O Google não aceitou. Use a senha de app de 16 letras, não a senha normal da conta.".into() }
    else if m.contains("disabled") || m.contains("not enabled") { "O acesso por outros programas (IMAP) está desligado nessa conta. Ligue nas configurações do e-mail.".into() }
    else { "O servidor não aceitou o e-mail ou a senha.".into() }
}

/// Entra, faz o que foi pedido e sai.
pub(crate) fn entrar<T: Read + Write, X>(fio: T, host: &str, usuario: &str, senha: &str, faz: impl FnOnce(&mut imap::Session<T>) -> Result<X, String>) -> Result<X, String> {
    let mut cli = imap::Client::new(fio);
    cli.read_greeting().map_err(|_| "O servidor de e-mail não respondeu.")?;
    let mut s = cli.login(usuario, senha).map_err(|(e, _)| recusa(host, &e))?;
    let r = faz(&mut s);
    let _ = s.logout();
    r
}

fn pagina(host: &str, usuario: &str) -> &'static str {
    dominio(usuario).ok().and_then(|d| por_dominio(&d)).map(|p| p.web)
        .or_else(|| [GOOGLE.imap, "imap.hostinger.com", "imap.titan.email", "imappro.zoho.com", "email-ssl.com.br"].iter().position(|h| *h == host)
            .map(|i| [GOOGLE.web, "https://mail.hostinger.com/", "https://app.titan.email/", "https://mail.zoho.com/", "https://webmail-seguro.com.br/"][i])).unwrap_or("")
}

/// Quantas mensagens a lista mostra.
const LISTA: u32 = 30;
fn listar<T: Read + Write>(s: &mut imap::Session<T>, todas: bool) -> Result<(usize, Vec<Carta>), String> {
    let r = (|| -> Result<_, imap::Error> {
        let total = s.examine("INBOX")?.exists; // examine + PEEK: olhar a lista nao marca nada como lido
        let mut ids: Vec<_> = s.uid_search("UNSEEN")?.into_iter().collect();
        ids.sort_unstable_by(|a, b| b.cmp(a));
        let nao_lidas = ids.len();
        ids.truncate(LISTA as usize);
        const Q: &str = "(UID FLAGS BODY.PEEK[HEADER.FIELDS (FROM SUBJECT DATE)])";
        let l = if todas && total > 0 { s.fetch(format!("{}:{total}", total.saturating_sub(LISTA - 1).max(1)), Q)? }
            else if !todas && !ids.is_empty() { s.uid_fetch(ids.iter().map(u32::to_string).collect::<Vec<_>>().join(","), Q)? }
            else { return Ok((nao_lidas, vec![])) };
        let mut cartas: Vec<_> = l.iter().filter_map(|m| {
            use mailparse::MailHeaderMap;
            let (h, _) = mailparse::parse_headers(m.header()?).ok()?;
            let v = |n: &str| h.get_first_value(n).unwrap_or_default();
            Some(Carta { uid: m.uid?, lida: m.flags().contains(&imap::types::Flag::Seen), de: v("From"), assunto: v("Subject"), data: v("Date") })
        }).collect();
        cartas.sort_by_key(|c| std::cmp::Reverse(c.uid));
        Ok((nao_lidas, cartas))
    })();
    r.map_err(|_| "Não consegui ler a caixa de entrada.".into())
}

const MAIOR: u32 = 40_000_000;
fn baixar<T: Read + Write>(s: &mut imap::Session<T>, uid: u32) -> Result<Vec<u8>, String> {
    let erro = |_: imap::Error| "Não consegui abrir essa mensagem.".to_string();
    s.examine("INBOX").map_err(erro)?;
    let tam = s.uid_fetch(uid.to_string(), "(UID RFC822.SIZE)").map_err(erro)?.iter().find_map(|m| m.size).ok_or("Essa mensagem não está mais na caixa de entrada.")?;
    if tam > MAIOR { return Err("Essa mensagem é grande demais para abrir aqui.".into()); }
    let l = s.uid_fetch(uid.to_string(), "(UID BODY.PEEK[])").map_err(erro)?;
    let corpo = l.iter().find_map(|m| m.body().map(<[u8]>::to_vec));
    corpo.ok_or_else(|| "Essa mensagem não está mais na caixa de entrada.".into())
}

/// Nome seguro para gravar: sem pastas, sem caracteres que o Windows recusa e sem os que escondem a extensao de verdade.
pub(crate) fn nome_seguro(n: &str) -> String {
    let n: String = n.rsplit(['/', '\\']).next().unwrap_or("").chars()
        .filter(|c| !c.is_control() && !"<>:\"|?*".contains(*c) && !matches!(*c, '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}')).collect();
    let n = n.trim().trim_end_matches(['.', ' ']);
    let (base, ext) = match n.rsplit_once('.') { Some((b, e)) if !b.is_empty() && e.chars().count() <= 12 => (b, format!(".{e}")), _ => (n, String::new()) };
    let base: String = base.chars().take(100).collect();
    let raiz = base.split('.').next().unwrap_or("").trim().to_uppercase();
    let reservado = ["CON", "PRN", "AUX", "NUL"].contains(&raiz.as_str()) || (raiz.chars().count() == 4 && (raiz.starts_with("COM") || raiz.starts_with("LPT")));
    if base.is_empty() { format!("anexo{ext}") } else if reservado { format!("_{base}{ext}") } else { format!("{base}{ext}") }
}

struct Dentro { id: String, tipo: String, nome: Option<String>, dados: Vec<u8> }
pub(crate) type Solto = (String, Vec<u8>);
/// Separa texto, html, anexos e as imagens que podem estar no meio da propria mensagem (cid).
fn partes(p: &mailparse::ParsedMail, m: &mut Mensagem, dentro: &mut Vec<Dentro>, soltos: &mut Vec<Solto>) {
    use mailparse::{DispositionType, MailHeaderMap};
    if !p.subparts.is_empty() { for x in &p.subparts { partes(x, m, dentro, soltos); } return; }
    let (tipo, d) = (p.ctype.mimetype.as_str(), p.get_content_disposition());
    let nome = d.params.get("filename").or_else(|| p.ctype.params.get("name")).cloned();
    if let (Some(id), true) = (p.headers.get_first_value("Content-ID"), tipo.starts_with("image/") && tipo.bytes().all(|c| c.is_ascii_alphanumeric() || b"/.+-".contains(&c))) {
        if let Ok(dados) = p.get_body_raw() { dentro.push(Dentro { id: id.trim().trim_matches(['<', '>']).into(), tipo: tipo.into(), nome, dados }); return; }
    }
    let anexo = d.disposition == DispositionType::Attachment || nome.is_some();
    match tipo {
        "text/html" if !anexo && m.html.is_none() => m.html = p.get_body().ok(),
        "text/plain" if !anexo && m.texto.is_empty() => m.texto = p.get_body().unwrap_or_default(),
        _ if anexo => soltos.push((nome_seguro(&nome.unwrap_or_else(|| if tipo == "message/rfc822" { "mensagem.eml".into() } else { "anexo".into() })), p.get_body_raw().unwrap_or_default())),
        _ => {}
    }
}
fn montar(cru: &[u8], uid: u32, web: &str, eu: &str) -> Result<(Mensagem, Vec<Solto>), String> {
    use mailparse::MailHeaderMap;
    let p = mailparse::parse_mail(cru).map_err(|_| "Essa mensagem veio num formato que não entendi.")?;
    let v = |n: &str| p.headers.get_first_value(n).unwrap_or_default();
    // No Gmail da para ir direto a mensagem; nos outros, abre a caixa.
    let id_todo = v("Message-ID").trim().to_string();
    let id = id_todo.trim_matches(['<', '>']);
    let web = if web == GOOGLE.web && !id.is_empty() {
        let id: String = id.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect();
        format!("{web}mail/#search/rfc822msgid%3A{id}")
    } else { web.into() };
    let lista = |n: &str| p.headers.get_first_header(n).and_then(|h| mailparse::addrparse_header(h).ok()).map(|l| l.iter().flat_map(|a| match a {
        mailparse::MailAddr::Single(s) => vec![s.addr.clone()], mailparse::MailAddr::Group(g) => g.addrs.iter().map(|s| s.addr.clone()).collect() }).collect::<Vec<_>>()).unwrap_or_default();
    let mut responder = lista("Reply-To");
    if responder.is_empty() { responder = lista("From"); }
    let mut outros: Vec<String> = vec![];
    for a in [lista("To"), lista("Cc")].concat() { if ![&responder[..], &outros[..], &[eu.to_string()]].concat().iter().any(|x| x.eq_ignore_ascii_case(&a)) { outros.push(a); } }
    let mut m = Mensagem { uid, de: v("From"), para: v("To"), assunto: v("Subject"), data: v("Date"), web, responder: responder.join(", "), outros, id: id_todo.clone(), referencias: v("References"), ..Default::default() };
    let (mut dentro, mut soltos) = (vec![], vec![]);
    partes(&p, &mut m, &mut dentro, &mut soltos);
    for d in dentro {
        use base64::Engine;
        let marca = format!("cid:{}", d.id);
        match &mut m.html {
            Some(h) if !d.id.is_empty() && h.contains(&marca) => *h = h.replace(&marca, &format!("data:{};base64,{}", d.tipo, base64::engine::general_purpose::STANDARD.encode(&d.dados))),
            // Muitos programas dao um Content-ID tambem as fotos anexadas: se o texto nao usa, e anexo.
            _ => soltos.push((nome_seguro(&d.nome.unwrap_or_else(|| "imagem".into())), d.dados)),
        }
    }
    m.anexos = soltos.iter().map(|(nome, b)| Anexo { nome: nome.clone(), bytes: b.len() }).collect();
    Ok((m, soltos))
}

/// Google e Yahoo mostram a senha de app com espacos que nao fazem parte dela.
fn limpar_senha(host: &str, s: &str) -> String {
    if [GOOGLE.imap, YAHOO.imap].contains(&host) { s.split_whitespace().collect() } else { s.into() }
}

/// Entra de verdade antes de guardar: senha errada nunca fica salva.
#[tauri::command(async)]
pub fn email_entrar(email: String, servidor: String, senha: String) -> Result<Caixa, String> {
    let (email, host) = (email.trim(), servidor.trim().to_lowercase());
    dominio(email)?;
    if host.is_empty() { return Err("Falta o servidor de e-mail.".into()); }
    let senha = limpar_senha(&host, &senha);
    if senha.is_empty() { return Err("Falta a senha.".into()); }
    let (nao_lidas, cartas) = entrar(ligar(&host, 10)?, &host, email, &senha, |s| listar(s, false))?;
    let c = Caixa { conta: email.into(), web: pagina(&host, email).into(), nao_lidas, cartas };
    cofre()?.set_password(&serde_json::json!([host, email, senha]).to_string()).map_err(|e| e.to_string())?;
    Ok(c)
}
#[tauri::command]
pub fn email_sair() -> Result<(), String> {
    match cofre()?.delete_credential() { Ok(()) | Err(keyring::Error::NoEntry) => Ok(()), Err(e) => Err(e.to_string()) }
}
#[tauri::command(async)]
pub fn email(todas: bool) -> Result<Option<Caixa>, String> {
    let Some((host, usuario, senha)) = guardada()? else { return Ok(None) };
    let (nao_lidas, cartas) = entrar(ligar(&host, 10)?, &host, &usuario, &senha, |s| listar(s, todas))?;
    Ok(Some(Caixa { web: pagina(&host, &usuario).into(), conta: usuario, nao_lidas, cartas }))
}
#[tauri::command(async)]
pub fn email_abrir(uid: u32) -> Result<Mensagem, String> {
    let (host, usuario, senha) = guardada()?.ok_or("Nenhum e-mail conectado.")?;
    let cru = entrar(ligar(&host, 10)?, &host, &usuario, &senha, |s| baixar(s, uid))?;
    Ok(montar(&cru, uid, pagina(&host, &usuario), &usuario)?.0)
}

/// Grava sem nunca passar por cima de outro arquivo, com a marca de "veio da internet", que faz o Windows avisar antes de abrir.
fn salvar(pasta: &Path, nome: &str, dados: &[u8]) -> Result<String, String> {
    let (base, ext) = match nome.rsplit_once('.') { Some((b, e)) if !b.is_empty() => (b, format!(".{e}")), _ => (nome, String::new()) };
    for n in 0..1000 {
        let nome = if n == 0 { nome.to_string() } else { format!("{base} ({n}){ext}") };
        let alvo = pasta.join(&nome);
        match std::fs::OpenOptions::new().write(true).create_new(true).open(&alvo) {
            Ok(mut f) => {
                if f.write_all(dados).is_err() { drop(f); let _ = std::fs::remove_file(&alvo); return Err("Não consegui gravar o anexo. Confira o espaço no disco.".into()); }
                drop(f);
                let mut marca = alvo.into_os_string();
                marca.push(":Zone.Identifier");
                let _ = std::fs::write(marca, "[ZoneTransfer]\r\nZoneId=3\r\n");
                return Ok(nome);
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(_) => return Err("Não consegui gravar na pasta Downloads.".into()),
        }
    }
    Err("Já existem arquivos demais com esse nome em Downloads.".into())
}
fn downloads(app: &tauri::AppHandle) -> Result<PathBuf, String> { use tauri::Manager; app.path().download_dir().map_err(|_| "Não achei a pasta Downloads.".into()) }

/// `quais` sao as posicoes na lista de anexos da mensagem. Devolve os nomes gravados.
#[tauri::command(async)]
pub fn email_anexos(app: tauri::AppHandle, uid: u32, quais: Vec<usize>) -> Result<Vec<String>, String> {
    let pasta = downloads(&app)?;
    let (host, usuario, senha) = guardada()?.ok_or("Nenhum e-mail conectado.")?;
    let cru = entrar(ligar(&host, 10)?, &host, &usuario, &senha, |s| baixar(s, uid))?;
    let (_, soltos) = montar(&cru, uid, "", &usuario)?;
    quais.iter().map(|i| { let (n, d) = soltos.get(*i).ok_or("Esse anexo não está mais na mensagem.")?; salvar(&pasta, n, d) }).collect()
}
/// Mostra o arquivo na pasta, sem abrir.
#[tauri::command]
pub fn email_anexo_mostrar(app: tauri::AppHandle, nome: String) -> Result<(), String> {
    let alvo = downloads(&app)?.join(nome_seguro(&nome));
    if !alvo.is_file() { return Err("O arquivo não está mais em Downloads.".into()); }
    Command::new("explorer").raw_arg(format!("/select,\"{}\"", alvo.display())).spawn().map(|_| ()).map_err(|e| e.to_string())
}
/// So quando a pessoa clica no botao.
#[tauri::command(async)]
pub fn email_lido(uid: u32) -> Result<(), String> {
    let (host, usuario, senha) = guardada()?.ok_or("Nenhum e-mail conectado.")?;
    entrar(ligar(&host, 10)?, &host, &usuario, &senha, |s| marcar(s, uid))
}
fn marcar<T: Read + Write>(s: &mut imap::Session<T>, uid: u32) -> Result<(), String> {
    s.select("INBOX").and_then(|_| s.uid_store(uid.to_string(), "+FLAGS.SILENT (\\Seen)")).map(|_| ()).map_err(|_| "Não consegui marcar como lido.".into())
}

/// Baixa uma imagem da mensagem, so depois que a pessoa pede. So https e so enderecos da internet.
fn imagem_valida(url: &str) -> Option<reqwest::Url> {
    let mut u = reqwest::Url::parse(url).ok()?;
    if u.scheme() == "http" { u.set_scheme("https").ok()?; }
    let h = u.host_str()?.to_lowercase();
    let numero = h.starts_with('[') || h.parse::<std::net::Ipv4Addr>().is_ok();
    (u.scheme() == "https" && !numero && h.contains('.') && !h.ends_with(".local") && !h.ends_with(".localhost")).then_some(u)
}
#[tauri::command]
pub async fn email_imagem(rede: tauri::State<'_, crate::info::Rede>, url: String) -> Result<String, String> {
    use base64::Engine;
    let u = imagem_valida(&url).ok_or("imagem recusada")?;
    let r = rede.0.get(u).send().await.and_then(|r| r.error_for_status()).map_err(|_| "imagem indisponível")?;
    let tipo = r.headers().get("content-type").and_then(|t| t.to_str().ok()).unwrap_or("").split(';').next().unwrap_or("").trim().to_lowercase();
    if !["image/png", "image/jpeg", "image/jpg", "image/gif", "image/webp", "image/svg+xml", "image/avif", "image/bmp"].contains(&tipo.as_str()) || r.content_length().is_some_and(|n| n > 8_000_000) { return Err("imagem recusada".into()); }
    let b = r.bytes().await.map_err(|_| "imagem indisponível")?;
    if b.len() > 8_000_000 { return Err("imagem recusada".into()); }
    Ok(format!("data:{tipo};base64,{}", base64::engine::general_purpose::STANDARD.encode(b)))
}

#[cfg(test)]
mod testes {
    use super::*;
    use std::{io::{BufRead, BufReader}, net::TcpListener, thread};

    #[test]
    fn descobre_o_provedor() {
        assert_eq!(por_dominio(&dominio(" Ana@Gmail.com ").unwrap()).unwrap().imap, "imap.gmail.com");
        assert!(por_dominio("hotmail.com").unwrap().imap.is_empty() && por_dominio("yahoo.com.br").unwrap().nome == "Yahoo");
        assert!(por_dominio("empresa.com.br").is_none());
        assert_eq!(por_mx("mx1.hostinger.com\r\nmx2.hostinger.com").unwrap().imap, "imap.hostinger.com");
        assert_eq!(por_mx("ASPMX.L.GOOGLE.COM").unwrap().nome, "Google Workspace");
        assert!(por_mx("").is_none());
        for ruim in ["ana", "ana@", "@x.com", "ana@x", "ana@x.com;calc", "a b@x.com"] { assert!(dominio(ruim).is_err(), "{ruim}"); }
        assert_eq!(limpar_senha("imap.gmail.com", "abcd efgh"), "abcdefgh");
        assert_eq!(limpar_senha("imap.uol.com.br", "com espaço"), "com espaço");
    }

    const CARTA: &str = concat!("From: =?UTF-8?Q?Jo=C3=A3o?= <joao@x.com>\r\nTo: ana@gmail.com, \"Lima, Bia\" <bia@z.com>\r\nSubject: Oi\r\nMessage-ID: <a+1@x.com>\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=B\r\n\r\n",
        "--B\r\nContent-Type: multipart/alternative; boundary=C\r\n\r\n--C\r\nContent-Type: text/plain; charset=iso-8859-1\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nOl=E1\r\n--C\r\nContent-Type: text/html; charset=utf-8\r\n\r\n<p>Oi <img src=\"cid:foto@x\"></p>\r\n--C--\r\n",
        "--B\r\nContent-Type: image/png\r\nContent-ID: <foto@x>\r\nContent-Transfer-Encoding: base64\r\n\r\nQUJD\r\n",
        "--B\r\nContent-Type: image/png; name=\"praia.png\"\r\nContent-ID: <f_1>\r\nContent-Disposition: attachment\r\nContent-Transfer-Encoding: base64\r\n\r\nQUJD\r\n",
        "--B\r\nContent-Type: application/pdf\r\nContent-Disposition: attachment; filename=\"conta.pdf\"\r\nContent-Transfer-Encoding: base64\r\n\r\nQUJDRA==\r\n--B--\r\n");

    /// Servidor de mentira, so neste PC, que fala o minimo de IMAP.
    fn servidor() -> TcpStream {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let fio = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        thread::spawn(move || {
            let (mut w, _) = l.accept().unwrap();
            let mut r = BufReader::new(w.try_clone().unwrap());
            w.write_all(b"* OK pronto\r\n").unwrap();
            let mut t = String::new();
            while r.read_line(&mut t).unwrap_or(0) > 0 {
                let (id, c) = t.trim().split_once(' ').unwrap();
                let c = c.to_uppercase();
                let h = "From: =?UTF-8?Q?Jo=C3=A3o?= <joao@x.com>\r\nSubject: Oi\r\nDate: Mon, 21 Dec 2026 10:00:00 -0300\r\n\r\n";
                let resp = if c.starts_with("LOGIN") && !c.contains("CERTA") { format!("{id} NO [AUTHENTICATIONFAILED] Invalid credentials\r\n") }
                    else if c.starts_with("EXAMINE") { format!("* 3 EXISTS\r\n{id} OK [READ-ONLY] ok\r\n") }
                    else if c.starts_with("SELECT") { format!("* 3 EXISTS\r\n{id} OK [READ-WRITE] ok\r\n") }
                    else if c.starts_with("UID SEARCH") { format!("* SEARCH 20 31\r\n{id} OK ok\r\n") }
                    else if c.contains("RFC822.SIZE") { let n = if c.contains(" 99 ") { 90_000_000 } else { 500 }; if c.contains(" 7 ") { format!("{id} OK ok\r\n") } else { format!("* 2 FETCH (UID 20 RFC822.SIZE {n})\r\n{id} OK ok\r\n") } }
                    else if c.contains("PEEK[]") { format!("* 2 FETCH (UID 20 BODY[] {{{}}}\r\n{CARTA})\r\n{id} OK ok\r\n", CARTA.len()) }
                    else if c.contains("FETCH") { assert!(c.contains("PEEK") && !c.contains("STORE")); format!("* 2 FETCH (UID 20 FLAGS () BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{0}}}\r\n{h})\r\n* 3 FETCH (UID 31 FLAGS (\\Seen) BODY[HEADER.FIELDS (FROM SUBJECT DATE)] {{{0}}}\r\n{h})\r\n{id} OK ok\r\n", h.len()) }
                    else if c.starts_with("UID STORE") { assert!(c.contains("20 +FLAGS.SILENT (\\SEEN)"), "{c}"); format!("{id} OK ok\r\n") }
                    else { format!("{id} OK ok\r\n") };
                w.write_all(resp.as_bytes()).unwrap();
                t.clear();
            }
        });
        fio
    }
    fn com<X>(host: &str, senha: &str, f: impl FnOnce(&mut imap::Session<TcpStream>) -> Result<X, String>) -> Result<X, String> { entrar(servidor(), host, "ana@gmail.com", senha, f) }
    #[test]
    fn le_a_caixa_e_explica_a_recusa() {
        for todas in [false, true] {
            let (n, l) = com("imap.gmail.com", "certa", |s| listar(s, todas)).unwrap();
            assert_eq!((n, l.len(), l[0].uid, l[0].lida, l[1].uid, l[1].lida), (2, 2, 31, true, 20, false));
            assert_eq!((l[1].de.as_str(), l[1].assunto.as_str()), ("João <joao@x.com>", "Oi"));
        }
        assert!(com("imap.gmail.com", "errada", |s| listar(s, false)).unwrap_err().contains("16 letras"));
        assert!(com("imap.x.com", "errada", |s| listar(s, false)).unwrap_err().contains("não aceitou"));
        assert_eq!(pagina("imap.hostinger.com", "ana@empresa.com.br"), "https://mail.hostinger.com/");
    }
    #[test]
    fn abre_a_mensagem_inteira() {
        let cru = com("imap.gmail.com", "certa", |s| baixar(s, 20)).unwrap();
        let (m, soltos) = montar(&cru, 20, GOOGLE.web, "Ana@gmail.com").unwrap();
        assert_eq!((m.responder.as_str(), m.outros.clone(), m.id.as_str(), soltos[0].1.as_slice()), ("joao@x.com", vec!["bia@z.com".to_string()], "<a+1@x.com>", &b"ABCD"[..]));
        assert_eq!((m.texto.trim(), m.de.as_str(), m.para.starts_with("ana@gmail.com")), ("Olá", "João <joao@x.com>", true));
        assert!(m.html.unwrap().contains("src=\"data:image/png;base64,QUJD\""));
        assert_eq!(m.anexos, [Anexo { nome: "conta.pdf".into(), bytes: 4 }, Anexo { nome: "praia.png".into(), bytes: 3 }]);
        assert!(m.web.ends_with("rfc822msgid%3Aa%2B1%40x.com"));
        assert!(com("imap.gmail.com", "certa", |s| baixar(s, 99)).unwrap_err().contains("grande"));
        assert!(com("imap.gmail.com", "certa", |s| baixar(s, 7)).unwrap_err().contains("não está mais"));
        com("imap.gmail.com", "certa", |s| marcar(s, 20)).unwrap();
    }
    #[test]
    fn anexo_nao_sai_da_pasta_nem_apaga_outro() {
        for (a, b) in [("..\\..\\a.exe", "a.exe"), ("/etc/x.txt", "x.txt"), ("foto\u{202e}gpj.exe", "fotogpj.exe"), ("a:b?.pdf ", "ab.pdf"), ("nul.txt", "_nul.txt"), ("com1", "_com1"), ("...", "anexo"), ("", "anexo"), ("conta de luz.pdf", "conta de luz.pdf"), ("a.pdf::$DATA", "a.pdf$DATA")] { assert_eq!(nome_seguro(a), b, "{a}"); }
        assert!(nome_seguro(&format!("{}.pdf", "é".repeat(400))).ends_with("é.pdf"));
        let p = std::env::temp_dir().join(format!("devito-anexos-{}", std::process::id()));
        std::fs::create_dir_all(&p).unwrap();
        assert_eq!((salvar(&p, "a.pdf", b"um").unwrap(), salvar(&p, "a.pdf", b"dois").unwrap()), ("a.pdf".into(), "a (1).pdf".into()));
        assert_eq!((std::fs::read(p.join("a.pdf")).unwrap(), std::fs::read(p.join("a (1).pdf")).unwrap()), (b"um".to_vec(), b"dois".to_vec()));
        assert!(std::fs::read_to_string(p.join("a.pdf:Zone.Identifier")).unwrap().contains("ZoneId=3"));
        std::fs::remove_dir_all(&p).unwrap();
    }
    #[test]
    fn imagem_so_da_internet() {
        assert_eq!(imagem_valida("http://x.com/a.png").unwrap().as_str(), "https://x.com/a.png");
        for u in ["https://127.0.0.1/a", "https://192.168.0.1/a", "https://[::1]/a", "https://localhost/a", "file:///c:/a", "https://roteador.local/a"] { assert!(imagem_valida(u).is_none(), "{u}"); }
    }
}
