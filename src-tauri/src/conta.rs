//! Conta e moeda rapidas: "15% de 230", "3 x 4,50", "100 usd em reais". A conta e feita aqui; so a cotacao vem da internet.
use crate::info::Rede;
use serde::Serialize;
use serde_json::Value;

/// Codigo, como se escreve um e varios, e os outros jeitos de escrever (sem acento, em minusculas).
const MOEDAS: &[(&str, &str, &str, &[&str])] = &[
    ("BRL", "real", "reais", &["brl", "real", "reais", "r$"]),
    ("USD", "dólar", "dólares", &["usd", "dolar", "dolares", "us$", "$", "u$"]),
    ("EUR", "euro", "euros", &["eur", "euro", "euros", "€"]),
    ("GBP", "libra", "libras", &["gbp", "libra", "libras", "£"]),
    ("JPY", "iene", "ienes", &["jpy", "iene", "ienes", "yen", "¥"]),
    ("CHF", "franco suíço", "francos suíços", &["chf", "franco", "francos"]),
    ("CNY", "yuan", "yuans", &["cny", "yuan", "yuans"]),
    ("CAD", "dólar canadense", "dólares canadenses", &["cad"]),
    ("AUD", "dólar australiano", "dólares australianos", &["aud"]),
    ("ARS", "peso argentino", "pesos argentinos", &["ars", "peso", "pesos"]),
    ("CLP", "peso chileno", "pesos chilenos", &["clp"]),
    ("UYU", "peso uruguaio", "pesos uruguaios", &["uyu"]),
    ("MXN", "peso mexicano", "pesos mexicanos", &["mxn"]),
    ("PYG", "guarani", "guaranis", &["pyg", "guarani", "guaranis"]),
    ("BTC", "bitcoin", "bitcoins", &["btc", "bitcoin", "bitcoins"]),
];
/// Palavras que vem depois do nome da moeda e dizem de qual pais ela e.
const PAISES: &[(&str, &str)] = &[("canadense", "CAD"), ("australian", "AUD"), ("argentin", "ARS"), ("chilen", "CLP"), ("uruguai", "UYU"), ("mexican", "MXN"), ("american", "USD"), ("suico", "CHF"), ("esterlina", "GBP"), ("brasileir", "BRL")];

type Moeda = usize;
fn moeda(c: &str) -> Moeda { MOEDAS.iter().position(|m| m.0 == c).unwrap() }

#[derive(Clone, Copy, PartialEq, Debug)]
enum P { Num(f64), Op(char), Abre, Fecha, Cento, De, Raiz, Moeda(Moeda), Em }

const NAO_ENTENDI: &str = "Não entendi essa conta.";

/// "1.234,56", "1234.56", "1.500" (mil e quinhentos) e "1.5" (um e meio).
fn numero(t: &str) -> Option<f64> {
    let grupos = |s: &str, c: char| { let g: Vec<&str> = s.split(c).collect(); g.len() > 1 && (1..=3).contains(&g[0].len()) && g[0] != "0" && g[1..].iter().all(|x| x.len() == 3) };
    let (v, p) = (t.matches(',').count(), t.matches('.').count());
    let limpo = match (v, p) {
        (0, 0) => t.into(),
        (0, 1) => if grupos(t, '.') { t.replace('.', "") } else { t.into() },
        (0, _) => if grupos(t, '.') { t.replace('.', "") } else { return None },
        (1, 0) => t.replace(',', "."),
        (_, 0) => if grupos(t, ',') { t.replace(',', "") } else { return None },
        // Com os dois sinais, o ultimo separa os centavos.
        _ => { let (mil, cent) = if t.rfind(',') > t.rfind('.') { ('.', ',') } else { (',', '.') }; let (i, f) = t.rsplit_once(cent)?; if i.contains(cent) || !(grupos(i, mil)) { return None; } format!("{}.{f}", i.replace(mil, "")) }
    };
    limpo.parse().ok()
}

fn partes(t: &str) -> Result<Vec<P>, String> {
    let c: Vec<char> = t.to_lowercase().chars().map(|c| match c { 'á' | 'à' | 'â' | 'ã' => 'a', 'é' | 'ê' => 'e', 'í' => 'i', 'ó' | 'ô' | 'õ' => 'o', 'ú' | 'ü' => 'u', 'ç' => 'c', '−' | '–' => '-', c => c }).collect();
    let (mut v, mut i) = (vec![], 0);
    while i < c.len() {
        let ini = i;
        let anda = |i: &mut usize, f: &dyn Fn(char) -> bool| { while *i < c.len() && f(c[*i]) { *i += 1; } c[ini..*i].iter().collect::<String>() };
        match c[i] {
            x if x.is_whitespace() => i += 1,
            '0'..='9' | ',' | '.' => { let n = anda(&mut i, &|x| x.is_ascii_digit() || x == ',' || x == '.'); v.push(P::Num(numero(n.trim_end_matches(['.', ','])).ok_or(NAO_ENTENDI)?)); }
            '+' | '-' | '/' | '^' => { v.push(P::Op(c[i])); i += 1 }
            '*' | '×' | '·' => { i += 1; if c.get(i) == Some(&'*') { i += 1; v.push(P::Op('^')) } else { v.push(P::Op('*')) } }
            '÷' | ':' => { v.push(P::Op('/')); i += 1 }
            '(' => { v.push(P::Abre); i += 1 } ')' => { v.push(P::Fecha); i += 1 }
            '%' => { v.push(P::Cento); i += 1 } '√' => { v.push(P::Raiz); i += 1 }
            // "=" e "?" no fim sao so jeito de perguntar.
            '=' | '?' => { i += 1; if c[i..].iter().any(|x| !x.is_whitespace() && *x != '?') { v.push(P::Em) } }
            x if x.is_alphabetic() || "$€£¥".contains(x) => {
                let mut p = anda(&mut i, &|x| x.is_alphabetic());
                if c.get(i) == Some(&'$') { p.push('$'); i += 1; } else if p.is_empty() { p.push(c[i]); i += 1; }
                match p.as_str() {
                    "x" | "vezes" => v.push(P::Op('*')), "mais" => v.push(P::Op('+')), "menos" => v.push(P::Op('-')), "dividido" => v.push(P::Op('/')), "elevado" => v.push(P::Op('^')),
                    "de" | "do" | "da" => if v.last() == Some(&P::Cento) { v.push(P::De) },
                    "raiz" => v.push(P::Raiz), "por" if v.last() == Some(&P::Op('/')) => {} "por" => v.push(P::Op('/')), "cento" if v.last() == Some(&P::Op('/')) => { v.pop(); v.push(P::Cento) }
                    "em" | "para" | "pra" | "to" | "in" => v.push(P::Em),
                    "a" | "ao" | "quanto" | "quantos" | "quantas" | "e" | "sao" | "quadrada" | "o" | "os" | "valor" | "vale" => {}
                    _ => if let Some(m) = MOEDAS.iter().position(|m| m.3.contains(&p.as_str())) { v.push(P::Moeda(m)) }
                        else if let (Some((_, k)), Some(P::Moeda(_))) = (PAISES.iter().find(|x| p.starts_with(x.0)), v.last()) { *v.last_mut().unwrap() = P::Moeda(moeda(k)) }
                        else { return Err(format!("Não conheço “{p}”.")) }
                }
            }
            x => return Err(format!("Não entendi o sinal “{x}”.")),
        }
    }
    Ok(v)
}

/// A conta, com as prioridades de sempre. Um porcento depois de + ou - vale sobre o que veio antes: 200 + 10% = 220.
struct Conta<'a> { p: &'a [P], i: usize, fundo: u32 }
impl Conta<'_> {
    fn olha(&self) -> Option<P> { self.p.get(self.i).copied() }
    fn soma(&mut self) -> Result<f64, String> {
        let mut a = self.vezes()?.0;
        while let Some(P::Op(o @ ('+' | '-'))) = self.olha() { self.i += 1; let (b, cento) = self.vezes()?; let b = if cento { a * b } else { b }; a = if o == '+' { a + b } else { a - b }; }
        Ok(a)
    }
    /// O segundo valor diz se foi so um porcento, sozinho.
    fn vezes(&mut self) -> Result<(f64, bool), String> {
        let (mut a, mut cento) = self.sinal()?;
        loop {
            let o = match self.olha() { Some(P::Op(o @ ('*' | '/'))) => o, Some(P::De) => '*', Some(P::Abre | P::Raiz) => { a *= self.sinal()?.0; cento = false; continue } _ => return Ok((a, cento)) };
            self.i += 1;
            let b = self.sinal()?.0;
            if o == '/' && b == 0.0 { return Err("Não dá para dividir por zero.".into()); }
            (a, cento) = (if o == '*' { a * b } else { a / b }, false);
        }
    }
    fn sinal(&mut self) -> Result<(f64, bool), String> {
        self.fundo += 1;
        if self.fundo > 200 { return Err(NAO_ENTENDI.into()); }
        let r = match self.olha() {
            Some(P::Op('-')) => { self.i += 1; self.sinal().map(|(v, c)| (-v, c)) }
            Some(P::Op('+')) => { self.i += 1; self.sinal() }
            _ => self.potencia(),
        };
        self.fundo -= 1;
        r
    }
    fn potencia(&mut self) -> Result<(f64, bool), String> {
        let mut a = match self.olha() {
            Some(P::Num(n)) => { self.i += 1; n }
            Some(P::Abre) => { self.i += 1; let v = self.soma()?; if self.olha() == Some(P::Fecha) { self.i += 1; } else if self.olha().is_some() { return Err(NAO_ENTENDI.into()); } v }
            Some(P::Raiz) => { self.i += 1; let v = self.sinal()?.0; if v < 0.0 { return Err("Não existe raiz de número negativo.".into()); } v.sqrt() }
            _ => return Err(NAO_ENTENDI.into()),
        };
        if self.olha() == Some(P::Op('^')) { self.i += 1; a = a.powf(self.sinal()?.0); }
        let cento = self.olha() == Some(P::Cento);
        if cento { self.i += 1; a /= 100.0; }
        Ok((a, cento))
    }
}
fn conta(p: &[P]) -> Result<f64, String> {
    let mut c = Conta { p, i: 0, fundo: 0 };
    let v = c.soma()?;
    if c.i != p.len() { return Err(NAO_ENTENDI.into()); }
    if v.is_finite() { Ok(v) } else { Err("O resultado é grande demais.".into()) }
}

/// O que foi pedido: a conta e, se houver, de qual moeda para qual.
fn ler(t: &str) -> Result<(f64, Option<(Moeda, Moeda)>), String> {
    let p = partes(t)?;
    let ms: Vec<Moeda> = p.iter().filter_map(|x| if let P::Moeda(m) = x { Some(*m) } else { None }).collect();
    if ms.is_empty() { return conta(&p).map(|v| (v, None)); }
    let corte = p.iter().position(|x| *x == P::Em);
    let (antes, depois) = corte.map_or((&p[..], &p[..0]), |i| (&p[..i], &p[i + 1..]));
    let de = antes.iter().find_map(|x| if let P::Moeda(m) = x { Some(*m) } else { None });
    let para = match depois { [] => None, [P::Moeda(m)] => Some(*m), _ => return Err("Escreva assim: 100 dólares em reais.".into()) };
    // "R$ 10 + 5 euros" misturaria moedas sem dizer como.
    if antes.iter().any(|x| matches!(x, P::Moeda(m) if Some(*m) != de)) { return Err("Escreva assim: 100 dólares em reais.".into()); }
    let n: Vec<P> = antes.iter().copied().filter(|x| !matches!(x, P::Moeda(_))).collect();
    let real = moeda("BRL");
    let de = de.unwrap_or(real);
    // Sem dizer o destino: real vira dolar, o resto vira real. "dolar" sozinho e um dolar.
    Ok((if n.is_empty() { 1.0 } else { conta(&n)? }, Some((de, para.unwrap_or(if de == real { moeda("USD") } else { real })))))
}

/// Do jeito brasileiro, sem zeros sobrando depois do minimo de casas.
fn escrever(v: f64, min: usize, max: usize) -> String {
    let t = format!("{:.max$}", v.abs());
    let (i, f) = t.split_once('.').unwrap_or((&t, ""));
    let mut f = f.to_string();
    while f.len() > min && f.ends_with('0') { f.pop(); }
    let mut r = String::new();
    for (k, c) in i.chars().enumerate() { if k > 0 && (i.len() - k) % 3 == 0 { r.push('.'); } r.push(c); }
    if !f.is_empty() { r.push(','); r += &f; }
    if v < 0.0 && r.bytes().any(|b| (b'1'..=b'9').contains(&b)) { r.insert(0, '-'); }
    r
}
/// Uma conta comum mostra ate dez algarismos: 0,1 + 0,2 da 0,3, e nao 0,30000000000000004.
fn resultado(v: f64) -> String { let i = if v.abs() < 1.0 { 1 } else { v.abs().log10() as usize + 1 }; escrever(v, 0, 12usize.saturating_sub(i).min(10)) }
fn dinheiro(v: f64, m: Moeda) -> String {
    // Um valor muito pequeno em reais nao pode aparecer como zero.
    let casas = if MOEDAS[m].0 == "BTC" { 8 } else if v != 0.0 && v.abs() < 0.1 { 6 } else { 2 };
    let n = escrever(v, 2, casas);
    if MOEDAS[m].0 == "BRL" { return if let Some(n) = n.strip_prefix('-') { format!("-R$ {n}") } else { format!("R$ {n}") }; }
    format!("{n} {}", if (v.abs() - 1.0).abs() < 1e-9 { MOEDAS[m].1 } else { MOEDAS[m].2 })
}

#[derive(Serialize)]
pub struct Resposta { texto: String, copiar: String, detalhe: String }

fn trocar(v: f64, de: Moeda, para: Moeda, cot: &Value) -> Result<Resposta, String> {
    // Tudo passa pelo real: e a moeda em que o servico responde.
    let vale = |m: Moeda| if MOEDAS[m].0 == "BRL" { Some(1.0) } else { cot[format!("{}BRL", MOEDAS[m].0)]["bid"].as_str().and_then(|b| b.parse::<f64>().ok()).filter(|b| *b > 0.0) };
    let (Some(a), Some(b)) = (vale(de), vale(para)) else { return Err("O serviço de cotações não mandou essa moeda agora.".into()) };
    let r = v * a / b;
    if !r.is_finite() { return Err("O resultado é grande demais.".into()); }
    // "2026-12-22 18:37:14" vira "22/12, 18:37". Das duas moedas, vale a hora da mais antiga.
    let hora = [de, para].iter().filter_map(|m| cot[format!("{}BRL", MOEDAS[*m].0)]["create_date"].as_str()).min().and_then(|d| Some(format!(" · cotação de {}/{}, {}", d.get(8..10)?, d.get(5..7)?, d.get(11..16)?))).unwrap_or_default();
    let um = a / b;
    let n = if um < 0.1 { escrever(um, 2, 6) } else { escrever(um, 2, 4) };
    let um = if MOEDAS[para].0 == "BRL" { format!("R$ {n}") } else { format!("{n} {}", MOEDAS[para].2) };
    let texto = dinheiro(r, para);
    let copiar = texto.trim_start_matches("R$ ").split(' ').next().unwrap_or("").to_string();
    Ok(Resposta { copiar: texto.strip_prefix("-R$ ").map_or(copiar, |n| format!("-{n}")), texto, detalhe: format!("1 {} = {um}{hora}", MOEDAS[de].1) })
}

#[tauri::command]
pub async fn conta_fazer(r: tauri::State<'_, Rede>, texto: String) -> Result<Resposta, String> {
    if texto.chars().count() > 300 { return Err("Essa conta é longa demais.".into()); }
    match ler(&texto)? {
        (v, None) => { let t = resultado(v); Ok(Resposta { copiar: t.clone(), texto: t, detalhe: String::new() }) }
        (v, Some((de, para))) => {
            let pares: Vec<String> = MOEDAS.iter().filter(|m| m.0 != "BRL").map(|m| format!("{}-BRL", m.0)).collect();
            trocar(v, de, para, &r.guardado(&format!("https://economia.awesomeapi.com.br/json/last/{}", pares.join(",")), &[], 5).await?)
        }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    fn faz(t: &str) -> String { match ler(t) { Ok((v, None)) => resultado(v), Ok((v, Some((a, b)))) => format!("{} {}>{}", resultado(v), MOEDAS[a].0, MOEDAS[b].0), Err(e) => e } }
    #[test]
    fn contas() {
        for (t, r) in [
            ("2+2", "4"), ("2 + 3 x 4", "14"), ("(2+3)*4", "20"), ("10/4", "2,5"), ("0,1+0,2", "0,3"), ("1.234,56 + 1", "1.235,56"), ("1.500 + 1", "1.501"), ("1.5 + 1", "2,5"), ("1,234.56", "1.234,56"),
            ("15% de 230", "34,5"), ("200 + 10%", "220"), ("200 - 10%", "180"), ("50 por cento de 80", "40"), ("200 * 10%", "20"), ("-3 + 5", "2"), ("2^10", "1.024"), ("-2^2", "-4"), ("2**3", "8"), ("2^-1", "0,5"),
            ("raiz de 81", "9"), ("√16 + 1", "5"), ("raiz quadrada de 9", "3"), ("12 dividido por 5", "2,4"), ("7 vezes 8 =", "56"), ("2(3+4)", "14"), ("(1+1)(2+2)", "8"), ("1/3", "0,3333333333"), ("1000000*3", "3.000.000"),
            ("5/0", "Não dá para dividir por zero."), ("2 +", NAO_ENTENDI), ("3 4", NAO_ENTENDI), ("", NAO_ENTENDI), ("2 bananas", "Não conheço “bananas”."), ("raiz de -4", "Não existe raiz de número negativo."), ("9^9^9^9", "O resultado é grande demais."), ("1.2.3", NAO_ENTENDI),
        ] { assert_eq!(faz(t), r, "{t}"); }
        assert_eq!(faz(&"(".repeat(290)), NAO_ENTENDI);
        assert_eq!(faz(&"-".repeat(290)), NAO_ENTENDI);
    }
    #[test]
    fn moedas() {
        for (t, r) in [
            ("100 usd em reais", "100 USD>BRL"), ("US$ 1.500,50 para euro", "1.500,5 USD>EUR"), ("R$ 50 em dólar", "50 BRL>USD"), ("100 dólares", "100 USD>BRL"), ("50 reais", "50 BRL>USD"), ("dólar", "1 USD>BRL"), ("3x25 euros em reais", "75 EUR>BRL"),
            ("10 dólares canadenses em reais", "10 CAD>BRL"), ("1000 pesos argentinos", "1.000 ARS>BRL"), ("5 libras esterlinas em usd", "5 GBP>USD"), ("100 usd to brl =", "100 USD>BRL"), ("€20", "20 EUR>BRL"), ("quanto é 10 euros em reais?", "10 EUR>BRL"), ("1 btc em reais", "1 BTC>BRL"),
        ] { assert_eq!(faz(t), r, "{t}"); }
        for t in ["10 euros + 5 dólares", "100 usd em 5 reais", "10 usd em reais em euro"] { assert_eq!(faz(t), "Escreva assim: 100 dólares em reais.", "{t}"); }
    }
    #[test]
    fn troca() {
        let c = json!({ "USDBRL": { "bid": "5.6587", "create_date": "2026-12-22 18:37:14" }, "EURBRL": { "bid": "6.0516", "create_date": "2026-12-22 16:03:11" }, "PYGBRL": { "bid": "0.00088514", "create_date": "2026-12-22 09:19:10" } });
        let t = |v, a, b| trocar(v, moeda(a), moeda(b), &c).map(|r| (r.texto, r.copiar, r.detalhe));
        assert_eq!(t(100.0, "USD", "BRL").unwrap(), ("R$ 565,87".into(), "565,87".into(), "1 dólar = R$ 5,6587 · cotação de 22/12, 18:37".into()));
        assert_eq!(t(1.0, "EUR", "USD").unwrap().0, "1,07 dólares");
        assert!(t(1.0, "EUR", "USD").unwrap().2.ends_with("cotação de 22/12, 16:03"));
        assert_eq!(t(1.0, "PYG", "BRL").unwrap().0, "R$ 0,000885");
        assert_eq!(t(-10.0, "USD", "BRL").unwrap().1, "-56,59");
        assert!(t(1.0, "GBP", "BRL").is_err());
    }
}
