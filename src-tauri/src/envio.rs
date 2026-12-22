//! Enviar e-mails novos e respostas (SMTP). A conexao e sempre cifrada, com certificado conferido, e usa a mesma conta da leitura.
use crate::correio::{dominio, entrar, guardada, ligar, nome_seguro, Solto, GOOGLE};
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::{collections::{hash_map::RandomState, HashMap}, hash::{BuildHasher, Hasher}, io::{Read, Write}, net::{TcpStream, ToSocketAddrs}, sync::Mutex, time::{Duration, SystemTime, UNIX_EPOCH}};

/// Quem recebe o e-mail em imap.x envia por smtp.x; as excecoes estao aqui.
fn servidor_de_envio(imap: &str) -> String {
    match imap {
        "imap.uol.com.br" => "smtps.uol.com.br".into(),
        "imap.bol.com.br" => "smtps.bol.com.br".into(),
        "imappro.zoho.com" => "smtppro.zoho.com".into(),
        _ => imap.strip_prefix("imap.").map_or_else(|| imap.into(), |r| format!("smtp.{r}")),
    }
}

struct Conversa<T>(T);
impl<T: Read + Write> Conversa<T> {
    /// Le uma resposta inteira. Um byte por vez: nada que venha antes da cifra pode ficar guardado para depois dela.
    fn ler(&mut self) -> Option<(u16, String)> {
        let mut tudo = String::new();
        loop {
            let (mut l, mut b) = (vec![], [0u8]);
            while !l.ends_with(b"\n") { if l.len() > 4096 || self.0.read(&mut b).ok()? == 0 { return None; } l.push(b[0]); }
            let l = String::from_utf8_lossy(&l).trim_end().to_string();
            let cod = l.get(..3)?.parse().ok()?;
            tudo.push_str(l.get(4..).unwrap_or(""));
            tudo.push('\n');
            if l.as_bytes().get(3) != Some(&b'-') { return Some((cod, tudo)); }
            if tudo.len() > 65536 { return None; }
        }
    }
    fn diz(&mut self, l: &str) -> Option<(u16, String)> { self.0.write_all(format!("{l}\r\n").as_bytes()).ok()?; self.0.flush().ok()?; self.ler() }
}
const PAROU: &str = "O servidor de envio parou de responder. Nada foi enviado; tente de novo.";

/// Entra e entrega. Qualquer erro antes do fim significa que nada saiu; so a ultima resposta pode deixar duvida.
fn entregar<T: Read + Write>(c: &mut Conversa<T>, google: bool, de: &str, senha: &str, para: &[String], carta: &str) -> Result<(), String> {
    let (n, pode) = c.diz("EHLO [127.0.0.1]").ok_or(PAROU)?;
    if n != 250 { return Err("O servidor de envio não aceitou a conexão.".into()); }
    if let Some(max) = pode.lines().find_map(|l| l.to_uppercase().strip_prefix("SIZE ")?.trim().parse::<usize>().ok()).filter(|n| *n > 0) {
        if carta.len() > max { return Err(format!("O e-mail ficou grande demais: o servidor aceita até {} MB, já contando o espaço extra que os anexos ocupam no envio. Nada foi enviado.", max / 1_000_000)); }
    }
    let modos = pode.lines().find(|l| l.to_uppercase().starts_with("AUTH")).unwrap_or("").to_uppercase();
    let (n, _) = if modos.contains("LOGIN") && !modos.contains("PLAIN") {
        c.diz("AUTH LOGIN").ok_or(PAROU)?;
        c.diz(&B64.encode(de)).ok_or(PAROU)?;
        c.diz(&B64.encode(senha)).ok_or(PAROU)?
    } else { c.diz(&format!("AUTH PLAIN {}", B64.encode(format!("\0{de}\0{senha}")))).ok_or(PAROU)? };
    if n != 235 { return Err(if google { "O Google não aceitou a senha para enviar. Desconecte e conecte de novo com uma senha de app nova.".into() } else { "O servidor não aceitou a senha para enviar. Talvez o envio por outros programas (SMTP) esteja desligado nessa conta.".into() }); }
    let nao = |m: String| format!("O servidor recusou o envio: {}", m.trim().chars().take(200).collect::<String>().replace('\n', " "));
    let (n, m) = c.diz(&format!("MAIL FROM:<{de}>")).ok_or(PAROU)?;
    if n != 250 { return Err(nao(m)); }
    for p in para {
        let (n, _) = c.diz(&format!("RCPT TO:<{p}>")).ok_or(PAROU)?;
        if n != 250 && n != 251 { return Err(format!("O servidor não aceitou o endereço {p}. Nada foi enviado.")); }
    }
    let (n, m) = c.diz("DATA").ok_or(PAROU)?;
    if n != 354 { return Err(nao(m)); }
    c.0.write_all(carta.replace("\r\n.", "\r\n..").as_bytes()).map_err(|_| PAROU)?;
    match c.diz(".") {
        Some((250, _)) => { let _ = c.diz("QUIT"); Ok(()) }
        Some((_, m)) => Err(nao(m)),
        None => Err("A conexão caiu bem no fim. Não dá para saber se o e-mail saiu: confira em Enviados antes de tentar de novo.".into()),
    }
}

fn tcp(host: &str, porta: u16) -> Option<TcpStream> {
    let t = (host, porta).to_socket_addrs().ok()?.find_map(|a| TcpStream::connect_timeout(&a, Duration::from_secs(8)).ok())?;
    let _ = t.set_read_timeout(Some(Duration::from_secs(180)));
    let _ = t.set_write_timeout(Some(Duration::from_secs(60)));
    Some(t)
}
/// 465 ja comeca cifrada; 587 cifra logo depois do cumprimento. Sem cifra, nao ha conversa.
fn conectar(host: &str) -> Result<Conversa<native_tls::TlsStream<TcpStream>>, String> {
    let tls = native_tls::TlsConnector::new().map_err(|e| e.to_string())?;
    if let Some(f) = tcp(host, 465).and_then(|t| tls.connect(host, t).ok()) {
        let mut c = Conversa(f);
        if c.ler().is_some_and(|r| r.0 == 220) { return Ok(c); }
    }
    (|| {
        let mut c = Conversa(tcp(host, 587)?);
        (c.ler()?.0 == 220 && c.diz("EHLO [127.0.0.1]")?.0 == 250 && c.diz("STARTTLS")?.0 == 220).then_some(())?;
        tls.connect(host, c.0).ok().map(Conversa)
    })().ok_or_else(|| format!("Não consegui conectar ao servidor de envio {host}. Nada foi enviado."))
}

// --- Montar a carta ---
/// Data no formato dos e-mails, em UTC.
fn data(seg: u64) -> String {
    let (d, s) = ((seg / 86400) as i64, seg % 86400);
    let z = d + 719_468;
    let (era, doe) = (z / 146_097, z % 146_097);
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let (dia, mes) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
    let ano = yoe + era * 400 + i64::from(mes <= 2);
    format!("{}, {dia} {} {ano} {:02}:{:02}:{:02} +0000", ["Thu", "Fri", "Sat", "Sun", "Mon", "Tue", "Wed"][(d % 7) as usize],
        ["Jan", "Feb", "Mar", "Apr", "May", "Jun", "Jul", "Aug", "Sep", "Oct", "Nov", "Dec"][mes as usize - 1], s / 3600, s / 60 % 60, s % 60)
}
/// Quebras de linha viram espaco: um assunto nunca cria outro cabecalho.
fn titulo(t: &str) -> String {
    let t = t.split(|c: char| c.is_control() || c.is_whitespace()).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
    if t.is_ascii() && t.len() < 60 && !t.contains("=?") { return t; }
    let mut partes = vec![String::new()];
    for c in t.chars() { if partes.last().unwrap().len() + c.len_utf8() > 42 { partes.push(String::new()); } partes.last_mut().unwrap().push(c); }
    partes.iter().map(|p| format!("=?UTF-8?B?{}?=", B64.encode(p))).collect::<Vec<_>>().join("\r\n ")
}
fn enderecos(t: &str) -> Result<Vec<String>, String> {
    let t = t.trim().trim_end_matches([',', ';']).replace([';', '\r', '\n'], ",");
    if t.trim().is_empty() { return Ok(vec![]); }
    let ruim = |x: &str| format!("Confira este endereço: {x}");
    let l = mailparse::addrparse(&t).map_err(|_| ruim(&t))?;
    let mut fim: Vec<String> = vec![];
    for a in l.iter().flat_map(|a| match a { mailparse::MailAddr::Single(s) => vec![s.addr.clone()], mailparse::MailAddr::Group(g) => g.addrs.iter().map(|s| s.addr.clone()).collect() }) {
        let certo = dominio(&a).is_ok() && a.matches('@').count() == 1 && a.bytes().all(|b| b.is_ascii_graphic() && !b"<>()[],;:\\\"".contains(&b));
        if !certo { return Err(ruim(&a)); }
        if !fim.iter().any(|x| x.eq_ignore_ascii_case(&a)) { fim.push(a); }
    }
    Ok(fim)
}
/// So identificadores bem formados do e-mail original.
fn fio(t: &str) -> Vec<&str> {
    let l: Vec<_> = t.split_whitespace().filter(|x| x.len() > 4 && x.len() < 400 && x.starts_with('<') && x.ends_with('>') && x.bytes().all(|b| b.is_ascii_graphic()) && x.matches(['<', '>']).count() == 2).collect();
    l[l.len().saturating_sub(20)..].to_vec()
}

fn linhas(c: &mut String, b64: &str) { for l in b64.as_bytes().chunks(76) { c.push_str(std::str::from_utf8(l).unwrap()); c.push_str("\r\n"); } }
fn tipo(nome: &str) -> &'static str {
    match nome.rsplit('.').next().unwrap_or("").to_lowercase().as_str() {
        "pdf" => "application/pdf", "png" => "image/png", "jpg" | "jpeg" => "image/jpeg", "gif" => "image/gif", "webp" => "image/webp", "txt" => "text/plain", "csv" => "text/csv", "zip" => "application/zip",
        "mp3" => "audio/mpeg", "mp4" => "video/mp4", "doc" => "application/msword", "docx" => "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
        "xls" => "application/vnd.ms-excel", "xlsx" => "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", "pptx" => "application/vnd.openxmlformats-officedocument.presentationml.presentation",
        _ => "application/octet-stream",
    }
}
/// Nome do arquivo no cabecalho; com acento, vai no formato proprio para isso (RFC 2231).
fn arquivo(nome: &str) -> String {
    if nome.is_ascii() { return format!("filename=\"{nome}\""); }
    let (base, ext) = nome.rsplit_once('.').map_or((nome, String::new()), |(b, e)| (b, format!(".{e}")));
    let curto = base.chars().take(60).collect::<String>() + &ext;
    format!("filename*=UTF-8''{}", curto.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>())
}

struct Carta<'a> { novo: bool, anexos: &'a [Solto], de: &'a str, para: &'a [String], cc: &'a [String], assunto: &'a str, texto: &'a str, id: &'a str, referencias: &'a str }
fn carta(r: &Carta, novo_id: &str, seg: u64) -> String {
    let lista = |l: &[String]| l.iter().map(|x| format!("<{x}>")).collect::<Vec<_>>().join(",\r\n ");
    let a = r.assunto.trim();
    let assunto = if r.novo || a.get(..3).is_some_and(|x| x.eq_ignore_ascii_case("re:")) { a.to_string() } else { format!("Re: {a}") };
    let mut c = format!("From: <{}>\r\nTo: {}\r\n", r.de, lista(r.para));
    if !r.cc.is_empty() { c += &format!("Cc: {}\r\n", lista(r.cc)); }
    c += &format!("Subject: {}\r\nDate: {}\r\nMessage-ID: {novo_id}\r\n", titulo(assunto.trim()), data(seg));
    if let [id] = fio(r.id)[..] {
        let mut refs = fio(r.referencias);
        refs.retain(|x| *x != id);
        refs.push(id);
        c += &format!("In-Reply-To: {id}\r\nReferences: {}\r\n", refs.join("\r\n "));
    }
    c += "MIME-Version: 1.0\r\n";
    let texto = B64.encode(r.texto.replace("\r\n", "\n").replace('\r', "\n").replace('\n', "\r\n"));
    const TEXTO: &str = "Content-Type: text/plain; charset=utf-8\r\nContent-Transfer-Encoding: base64\r\n\r\n";
    if r.anexos.is_empty() { c += TEXTO; linhas(&mut c, &texto); return c; }
    // O separador nunca aparece no conteudo: tudo vai em base64, que nao tem "_".
    let sep = format!("devito_{}", novo_id.bytes().filter(u8::is_ascii_alphanumeric).take(32).map(char::from).collect::<String>());
    c.reserve(r.anexos.iter().map(|a| a.1.len() * 7 / 5 + 2000).sum());
    c += &format!("Content-Type: multipart/mixed; boundary=\"{sep}\"\r\n\r\n--{sep}\r\n{TEXTO}");
    linhas(&mut c, &texto);
    for (nome, dados) in r.anexos {
        c += &format!("--{sep}\r\nContent-Type: {}\r\nContent-Disposition: attachment;\r\n {}\r\nContent-Transfer-Encoding: base64\r\n\r\n", tipo(nome), arquivo(nome));
        linhas(&mut c, &B64.encode(dados));
    }
    c += &format!("--{sep}--\r\n");
    c
}

/// O Gmail guarda sozinho o que saiu. Nos outros, poe uma copia em Enviados, se ainda nao houver.
fn guardar_copia<T: Read + Write>(s: &mut imap::Session<T>, carta: &str, id: &str) -> Result<(), String> {
    let e = |_: imap::Error| String::new();
    let nomes: Vec<(String, bool)> = s.list(Some(""), Some("*")).map_err(e)?.iter().map(|n| (n.name().to_string(),
        n.attributes().iter().any(|a| matches!(a, imap::types::NameAttribute::Custom(x) if x.eq_ignore_ascii_case("\\Sent"))))).collect();
    let conhecida = |n: &str| { let f = n.rsplit(['.', '/']).next().unwrap_or(n).to_lowercase(); ["sent", "sent items", "sent messages", "sent mail", "enviados", "enviadas", "itens enviados", "mensagens enviadas"].contains(&f.as_str()) };
    let pasta = nomes.iter().find(|n| n.1).or_else(|| nomes.iter().find(|n| conhecida(&n.0))).map(|n| &n.0).filter(|n| !n.contains(['"', '\\'])).ok_or("")?;
    s.examine(pasta).map_err(e)?;
    if s.uid_search(format!("HEADER Message-ID \"{id}\"")).is_ok_and(|l| !l.is_empty()) { return Ok(()); }
    s.append_with_flags(pasta, carta, &[imap::types::Flag::Seen]).map_err(e)
}

/// Arquivos que a tela ja entregou, separados por envio. Saem daqui assim que o envio comeca.
static ANEXOS: Mutex<Option<HashMap<String, Vec<Solto>>>> = Mutex::new(None);
const LIMITE: usize = 25_000_000;

/// Recebe um arquivo escolhido pela pessoa. Vem em bytes puros, com o nome e o envio nos cabecalhos.
#[tauri::command]
pub fn email_anexar(request: tauri::ipc::Request) -> Result<(), String> {
    let tauri::ipc::InvokeBody::Raw(dados) = request.body() else { return Err("Não consegui ler o arquivo.".into()) };
    let cab = |n: &str| request.headers().get(n).and_then(|v| v.to_str().ok()).unwrap_or("").to_string();
    let nome = B64.decode(cab("x-nome")).ok().and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
    juntar(&cab("x-envio"), &nome, dados)
}
fn juntar(envio: &str, nome: &str, dados: &[u8]) -> Result<(), String> {
    if envio.is_empty() { return Err("Não consegui ler o arquivo.".into()); }
    let mut g = ANEXOS.lock().unwrap();
    let l = g.get_or_insert_default().entry(envio.into()).or_default();
    if l.iter().map(|a| a.1.len()).sum::<usize>() + dados.len() > LIMITE { return Err("Os anexos passam de 25 MB no total.".into()); }
    l.push((nome_seguro(nome), dados.to_vec()));
    Ok(())
}
fn pegar(envio: &str) -> Vec<Solto> { ANEXOS.lock().unwrap().as_mut().and_then(|m| m.remove(envio)).unwrap_or_default() }
/// Desistiu ou deu erro no meio: devolve a memoria.
#[tauri::command]
pub fn email_soltar(envio: String) { pegar(&envio); }

#[derive(serde::Deserialize)]
pub struct Pedido { novo: bool, para: String, cc: String, assunto: String, texto: String, #[serde(default)] id: String, #[serde(default)] referencias: String, envio: String, anexos: usize }

/// Devolve se a copia ficou em Enviados. So roda quando a pessoa clica em Enviar.
#[tauri::command(async)]
pub fn email_enviar(pedido: Pedido) -> Result<bool, String> {
    let anexos = pegar(&pedido.envio);
    if anexos.len() != pedido.anexos { return Err("Algum anexo não foi lido. Nada foi enviado; tente de novo.".into()); }
    let (host, de, senha) = guardada()?.ok_or("Nenhum e-mail conectado.")?;
    let (para, mut cc) = (enderecos(&pedido.para)?, enderecos(&pedido.cc)?);
    if para.is_empty() { return Err("Falta para quem enviar.".into()); }
    cc.retain(|x| !para.iter().any(|p| p.eq_ignore_ascii_case(x)));
    if para.len() + cc.len() > 50 { return Err("São endereços demais para um e-mail só (máximo de 50).".into()); }
    if pedido.texto.trim().is_empty() && anexos.is_empty() { return Err("Escreva a mensagem antes de enviar.".into()); }
    if enderecos(&de)? != [de.as_str()] { return Err("O endereço da sua conta tem um formato que não consigo usar para enviar.".into()); }
    let agora = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    let acaso = |n: u64| { let mut h = RandomState::new().build_hasher(); h.write_u128(agora.as_nanos()); h.write_u64(n); h.finish() };
    let novo = format!("<{:016x}{:016x}@{}>", acaso(1), acaso(2), dominio(&de)?);
    let c = carta(&Carta { novo: pedido.novo, anexos: &anexos, de: &de, para: &para, cc: &cc, assunto: &pedido.assunto, texto: &pedido.texto, id: &pedido.id, referencias: &pedido.referencias }, &novo, agora.as_secs());
    drop(anexos);
    let google = host == GOOGLE.imap;
    entregar(&mut conectar(&servidor_de_envio(&host))?, google, &de, &senha, &[para, cc].concat(), &c)?;
    Ok(google || ligar(&host, 10).and_then(|f| entrar(f, &host, &de, &senha, |s| guardar_copia(s, &c, &novo))).is_ok())
}

#[cfg(test)]
mod testes {
    use super::*;
    use mailparse::MailHeaderMap;
    use std::{io::{BufRead, BufReader}, net::TcpListener, sync::mpsc, thread};

    /// Servidor de envio de mentira, so neste PC. Devolve tudo que ouviu.
    fn servidor(cai: bool) -> (Conversa<TcpStream>, mpsc::Receiver<String>) {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let fio = TcpStream::connect(l.local_addr().unwrap()).unwrap();
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let (mut w, _) = l.accept().unwrap();
            let mut r = BufReader::new(w.try_clone().unwrap());
            let (mut t, mut tudo, mut dados) = (String::new(), String::new(), false);
            while r.read_line(&mut t).unwrap_or(0) > 0 {
                tudo += &t;
                let l = t.trim_end().to_string();
                t.clear();
                let resp = if dados { if l != "." { continue; } if cai { break; } dados = false; "250 recebido" }
                    else if l.starts_with("EHLO") { "250-oi\r\n250-SIZE 100000\r\n250 AUTH LOGIN PLAIN" }
                    else if l.starts_with("AUTH") { if l.ends_with(&B64.encode("\0ana@x.com\0certa")) { "235 ok" } else { "535 nao" } }
                    else if l.contains("sumiu@") { "550 nao existe" }
                    else if l == "DATA" { dados = true; "354 pode" } else { "250 ok" };
                w.write_all(format!("{resp}\r\n").as_bytes()).unwrap();
            }
            let _ = tx.send(tudo);
        });
        (Conversa(fio), rx)
    }
    fn exemplo<'a>(para: &'a [String], cc: &'a [String]) -> Carta<'a> {
        Carta { novo: false, anexos: &[], de: "ana@x.com", para, cc, assunto: "Reunião de amanhã às 15h, com pauta comprida para quebrar\r\nBcc: x@y.com", texto: "Olá!\n.ponto\nAté", id: "<a@b>", referencias: "<z@b> lixo <a@b>" }
    }

    #[test]
    fn a_carta_chega_inteira() {
        let (p, cc) = (vec!["joao@y.com".to_string()], vec!["bia@z.com".to_string()]);
        let c = carta(&exemplo(&p, &cc), "<n@x.com>", 1_797_811_200);
        assert!(c.lines().all(|l| l.len() < 200) && c.is_ascii());
        let (mut s, rx) = servidor(false);
        entregar(&mut s, false, "ana@x.com", "certa", &[p, cc].concat(), &c).unwrap();
        drop(s);
        let t = rx.recv().unwrap();
        assert!(t.contains("MAIL FROM:<ana@x.com>") && t.contains("RCPT TO:<joao@y.com>") && t.contains("RCPT TO:<bia@z.com>"));
        let cru = t.split("DATA\r\n").nth(1).unwrap().split("\r\n.\r\n").next().unwrap();
        let m = mailparse::parse_mail(cru.as_bytes()).unwrap();
        let v = |n: &str| m.headers.get_first_value(n);
        assert_eq!(v("Subject").unwrap(), "Re: Reunião de amanhã às 15h, com pauta comprida para quebrar Bcc: x@y.com");
        assert_eq!((v("Bcc"), v("In-Reply-To").unwrap(), v("References").unwrap()), (None, "<a@b>".into(), "<z@b> <a@b>".into()));
        assert_eq!(v("Date").unwrap(), "Mon, 21 Dec 2026 00:00:00 +0000");
        assert_eq!(m.get_body().unwrap(), "Olá!\r\n.ponto\r\nAté");
    }
    #[test]
    fn anexos_chegam_inteiros() {
        let bin: Vec<u8> = (0..=255u8).cycle().take(300_000).collect();
        juntar("t1", "..\\fatura.pdf", &bin).unwrap();
        juntar("t1", "relatório de março.xlsx", b"abc").unwrap();
        juntar("t2", "outro.txt", b"x").unwrap();
        assert!(juntar("t2", "y", &vec![0; LIMITE]).unwrap_err().contains("25 MB"));
        let a = pegar("t1");
        assert_eq!((a.len(), pegar("t1").len(), pegar("t2").len()), (2, 0, 1));
        let p = vec!["joao@y.com".to_string()];
        let c = carta(&Carta { novo: true, anexos: &a, assunto: "Fatura", id: "", ..exemplo(&p, &[]) }, "<ab12@x.com>", 0);
        assert!(c.is_ascii() && c.lines().all(|l| l.len() < 200) && !c.contains("In-Reply-To"));
        let m = mailparse::parse_mail(c.as_bytes()).unwrap();
        assert_eq!((m.headers.get_first_value("Subject").unwrap().as_str(), m.subparts.len()), ("Fatura", 3));
        assert_eq!(m.subparts[0].get_body().unwrap(), "Olá!\r\n.ponto\r\nAté");
        let nome = |i: usize| m.subparts[i].get_content_disposition().params.get("filename").cloned().unwrap();
        assert_eq!((nome(1).as_str(), nome(2).as_str()), ("fatura.pdf", "relatório de março.xlsx"));
        assert!(m.subparts[1].get_body_raw().unwrap() == bin && m.subparts[2].get_body_raw().unwrap() == b"abc");
        let (mut s, rx) = servidor(false);
        let e = entregar(&mut s, false, "ana@x.com", "certa", &p, &c).unwrap_err();
        drop(s);
        assert!(e.contains("grande demais") && !rx.recv().unwrap().contains("AUTH"));
    }
    #[test]
    fn explica_quando_nao_envia() {
        let um = |senha: &str, para: &str, cai| { let (mut s, rx) = servidor(cai); let e = entregar(&mut s, false, "ana@x.com", senha, &[para.into()], "Subject: a\r\n\r\nb\r\n").unwrap_err(); drop(s); (e, rx.recv().unwrap()) };
        let (e, t) = um("errada", "j@y.com", false);
        assert!(e.contains("senha") && !t.contains("MAIL FROM"));
        let (e, t) = um("certa", "sumiu@y.com", false);
        assert!(e.contains("sumiu@y.com") && e.contains("Nada foi enviado") && !t.contains("DATA"));
        assert!(um("certa", "j@y.com", true).0.contains("confira em Enviados"));
    }
    #[test]
    fn enderecos_e_servidores() {
        assert_eq!(enderecos("João, o chefe; x").is_err(), true);
        assert_eq!(enderecos("\"Silva, João\" <j@y.com>; bia@z.com, J@Y.com,").unwrap(), ["j@y.com", "bia@z.com"]);
        for r in ["a@b", "a b@c.com", "a@b.com>\r\nRCPT TO:<x@y.com", "a@@b.com"] { assert!(enderecos(r).is_err(), "{r}"); }
        assert_eq!((servidor_de_envio("imap.gmail.com").as_str(), servidor_de_envio("email-ssl.com.br").as_str()), ("smtp.gmail.com", "email-ssl.com.br"));
        assert_eq!(data(951_825_600), "Tue, 29 Feb 2000 12:00:00 +0000");
    }
    #[test]
    fn copia_vai_para_enviados_uma_vez() {
        for (ja, busca) in [(true, "* SEARCH 9\r\n"), (false, "* SEARCH\r\n")] {
            let l = TcpListener::bind("127.0.0.1:0").unwrap();
            let fio = TcpStream::connect(l.local_addr().unwrap()).unwrap();
            let (tx, rx) = mpsc::channel();
            thread::spawn(move || {
                let (mut w, _) = l.accept().unwrap();
                let mut r = BufReader::new(w.try_clone().unwrap());
                w.write_all(b"* OK pronto\r\n").unwrap();
                let (mut t, mut guardou) = (String::new(), String::new());
                while r.read_line(&mut t).unwrap_or(0) > 0 {
                    let (id, c) = t.trim().split_once(' ').unwrap();
                    let resp = if c.starts_with("LIST") { format!("* LIST (\\HasNoChildren) \"/\" \"INBOX\"\r\n* LIST (\\HasNoChildren \\Sent) \"/\" \"Itens\"\r\n{id} OK ok\r\n") }
                        else if c.starts_with("EXAMINE") { format!("* 3 EXISTS\r\n{id} OK ok\r\n") }
                        else if c.contains("SEARCH") { format!("{busca}{id} OK ok\r\n") }
                        else if c.starts_with("APPEND") {
                            let n: usize = c.rsplit('{').next().unwrap().trim_end_matches('}').parse().unwrap();
                            w.write_all(b"+ manda\r\n").unwrap();
                            let mut b = vec![0; n + 2];
                            r.read_exact(&mut b).unwrap();
                            guardou = format!("{c} {}", String::from_utf8_lossy(&b));
                            format!("{id} OK ok\r\n")
                        } else { format!("{id} OK ok\r\n") };
                    w.write_all(resp.as_bytes()).unwrap();
                    t.clear();
                }
                let _ = tx.send(guardou);
            });
            entrar(fio, "x", "ana", "certa", |s| guardar_copia(s, "Subject: a\r\n\r\nb", "<n@x>")).unwrap();
            let g = rx.recv().unwrap();
            assert_eq!(g.is_empty(), ja);
            if !ja { assert!(g.starts_with("APPEND \"Itens\" (\\Seen)") && g.contains("Subject: a"), "{g}"); }
        }
    }
    /// Usa a internet, por isso so roda quando pedido: conecta e cumprimenta, sem conta nem senha.
    #[test]
    #[ignore]
    fn conecta_com_cifra() {
        for h in ["smtp.gmail.com", "smtp.mail.me.com"] {
            let (n, m) = conectar(h).unwrap().diz("EHLO [127.0.0.1]").unwrap();
            assert!(n == 250 && m.to_uppercase().contains("AUTH") && m.to_uppercase().contains("PLAIN"), "{h}: {m}");
        }
        assert!(conectar("smtp.nao-existe.invalid").is_err());
    }
}
