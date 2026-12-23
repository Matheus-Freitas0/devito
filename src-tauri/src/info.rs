//! Clima, cotacoes, noticias, traducao e dicionario. So vai para a internet o que cada consulta precisa.
use serde_json::{json, Value};
use std::{collections::HashMap, sync::Mutex, time::{Duration, Instant}};

/// O cliente e as ultimas respostas. Reabrir o painel nao repete um pedido de poucos minutos atras.
pub struct Rede(pub reqwest::Client, Mutex<HashMap<String, (Instant, Value)>>);
impl Rede {
    pub fn nova() -> Self {
        Self(reqwest::Client::builder().user_agent("Devito/0.1").timeout(Duration::from_secs(15)).build().expect("cliente de rede"), Mutex::default())
    }
    async fn pedir(&self, url: &str, q: &[(&str, &str)]) -> Result<reqwest::Response, String> {
        self.0.get(url).query(q).send().await.and_then(|r| r.error_for_status()).map_err(|e| {
            if e.is_connect() || e.is_timeout() { "Sem conexão com o serviço. Confira a internet.".into() }
            else { format!("O serviço respondeu com erro ({}).", e.status().map(|s| s.as_u16()).unwrap_or(0)) }
        })
    }
    async fn json(&self, url: &str, q: &[(&str, &str)]) -> Result<Value, String> {
        self.pedir(url, q).await?.json().await.map_err(|_| "O serviço mandou uma resposta que não entendi.".into())
    }
    pub async fn guardado(&self, url: &str, q: &[(&str, &str)], minutos: u64) -> Result<Value, String> {
        let k = format!("{url}{q:?}");
        if let Some((t, v)) = self.1.lock().unwrap().get(&k) { if t.elapsed() < Duration::from_secs(minutos * 60) { return Ok(v.clone()); } }
        let v = self.json(url, q).await?;
        let mut g = self.1.lock().unwrap();
        if g.len() > 8 { g.clear(); }
        g.insert(k, (Instant::now(), v.clone()));
        Ok(v)
    }
}
type R<'a> = tauri::State<'a, Rede>;

#[tauri::command]
pub async fn cidade_buscar(r: R<'_>, nome: String) -> Result<Value, String> {
    let v = r.json("https://geocoding-api.open-meteo.com/v1/search", &[("name", &nome), ("count", "6"), ("language", "pt")]).await?;
    Ok(v["results"].as_array().map(|a| a.iter().map(|c| json!({
        "nome": c["name"], "regiao": c["admin1"], "pais": c["country"], "lat": c["latitude"], "lon": c["longitude"]
    })).collect()).unwrap_or_else(|| json!([])))
}

#[tauri::command]
pub async fn clima(r: R<'_>, lat: f64, lon: f64) -> Result<Value, String> {
    r.guardado("https://api.open-meteo.com/v1/forecast", &[
        ("latitude", &lat.to_string()), ("longitude", &lon.to_string()), ("timezone", "auto"), ("forecast_days", "4"),
        ("current", "temperature_2m,apparent_temperature,weather_code,relative_humidity_2m,is_day"),
        ("daily", "weather_code,temperature_2m_max,temperature_2m_min,precipitation_probability_max"),
    ], 10).await
}

#[tauri::command]
pub async fn cotacoes(r: R<'_>) -> Result<Value, String> {
    let v = r.guardado("https://economia.awesomeapi.com.br/json/last/USD-BRL,EUR-BRL,BTC-BRL", &[], 5).await?;
    Ok(v.as_object().map(|m| m.values().map(|c| json!({
        "moeda": c["code"], "nome": c["name"], "valor": c["bid"], "variacao": c["pctChange"]
    })).collect()).unwrap_or_else(|| json!([])))
}

#[tauri::command]
pub async fn noticias(r: R<'_>, tema: String) -> Result<Vec<Value>, String> {
    let base = [("hl", "pt-BR"), ("gl", "BR"), ("ceid", "BR:pt-419")];
    let t = tema.trim();
    let resp = if t.is_empty() { r.pedir("https://news.google.com/rss", &base).await? }
        else { r.pedir("https://news.google.com/rss/search", &[&[("q", t)][..], &base].concat()).await? };
    let b = resp.bytes().await.map_err(|e| e.to_string())?;
    let c = rss::Channel::read_from(&b[..]).map_err(|_| "Não consegui ler as notícias.")?;
    Ok(c.items().iter().take(15).map(|i| json!({
        "titulo": i.title().map(|t| t.rsplit_once(" - ").map_or(t, |x| x.0)), "link": i.link(), "fonte": i.source().and_then(|s| s.title()), "data": i.pub_date()
    })).collect())
}

#[tauri::command]
pub async fn traduzir(r: R<'_>, texto: String, de: String, para: String) -> Result<String, String> {
    // O servico conta caracteres, nao bytes: um texto com acentos ocupa mais bytes e ainda assim cabe.
    if texto.chars().count() > 500 { return Err("Use um trecho menor, de até 500 caracteres.".into()); }
    let v = r.json("https://api.mymemory.translated.net/get", &[("q", &texto), ("langpair", &format!("{de}|{para}"))]).await?;
    if v["responseStatus"].as_u64() != Some(200) { return Err("O tradutor não respondeu. O limite do dia pode ter acabado.".into()); }
    v["responseData"]["translatedText"].as_str().map(Into::into).ok_or_else(|| "Tradução vazia.".into())
}

#[tauri::command]
pub async fn significado(r: R<'_>, palavra: String) -> Result<String, String> {
    let v = r.json("https://pt.wiktionary.org/w/api.php", &[("action", "query"), ("prop", "extracts"), ("explaintext", "1"), ("redirects", "1"), ("format", "json"), ("titles", palavra.trim())]).await?;
    let t = v["query"]["pages"].as_object().and_then(|p| p.values().next()).and_then(|p| p["extract"].as_str()).unwrap_or("");
    if t.trim().is_empty() { return Err("Não achei essa palavra no dicionário.".into()); }
    Ok(t.lines().filter(|l| !l.trim().is_empty()).take(18).collect::<Vec<_>>().join("\n"))
}

/// So enderecos da web. O http tambem vale: ha sites que nao tem https, e trocar um pelo outro os deixava sem abrir.
fn link_da_web(url: &str) -> Result<reqwest::Url, String> {
    let u = reqwest::Url::parse(url).map_err(|_| "link inválido")?;
    if matches!(u.scheme(), "https" | "http") { Ok(u) } else { Err("só abro links da web".into()) }
}
/// Abre so links da web no navegador padrao.
#[tauri::command]
pub fn link_abrir(url: String) -> Result<(), String> {
    let u = link_da_web(&url)?;
    std::process::Command::new("rundll32").args(["url.dll,FileProtocolHandler", u.as_str()]).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
#[test]
fn so_abre_links_da_web() {
    for bom in ["https://a.com/x?y=1", "http://a.com/"] { assert_eq!(link_da_web(bom).unwrap().as_str(), bom); }
    for ruim in ["", "a.com", "file:///C:/Windows/System32/calc.exe", "javascript:alert(1)", "ms-settings:display", "http://"] { assert!(link_da_web(ruim).is_err(), "{ruim}"); }
}
