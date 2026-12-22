//! Versoes novas do Devito, publicadas no GitHub. O Devito procura sozinho e avisa; so instala quando a pessoa manda.
//! O instalador baixado so roda se tiver a assinatura da chave do titular (construir.ps1), conferida com a chave publica
//! que foi posta neste programa quando ele foi gerado. Sem essa chave, como numa copia de desenvolvimento, nada e procurado.
use crate::{dados, janelas};
use serde::Serialize;
use std::{sync::{atomic::{AtomicBool, Ordering::Relaxed}, Mutex}, thread, time::Duration};
use tauri::{AppHandle, Emitter};
use tauri_plugin_updater::{Update, UpdaterExt};

static NOVA: Mutex<Option<Update>> = Mutex::new(None);
static BAIXANDO: AtomicBool = AtomicBool::new(false);

#[derive(Serialize)]
pub struct Versao { atual: String, nova: Option<String>, procura: bool }

/// Numa copia de teste, DEVITO_ATUALIZA traz outro endereco e a chave publica dele, separados por espaco.
fn de_teste() -> Option<(String, String)> {
    #[cfg(debug_assertions)]
    if let Ok(t) = std::env::var("DEVITO_ATUALIZA") { return t.split_once(' ').map(|(e, c)| (e.into(), c.into())); }
    None
}
fn procura(app: &AppHandle) -> bool {
    de_teste().is_some() || app.config().plugins.0.get("updater").and_then(|u| u["pubkey"].as_str()).is_some_and(|c| !c.is_empty())
}

async fn procurar(app: &AppHandle) -> Result<Option<String>, String> {
    let erro = |e: tauri_plugin_updater::Error| { eprintln!("atualização: {e}"); "Não consegui procurar versões novas. Confira a internet e tente de novo.".to_string() };
    let mut b = app.updater_builder().timeout(Duration::from_secs(20));
    if let Some((endereco, chave)) = de_teste() { b = b.endpoints(vec![endereco.parse().map_err(|_| "endereço de teste inválido")?]).map_err(erro)?.pubkey(chave); }
    let mut u = b.build().map_err(erro)?.check().await.map_err(erro)?;
    // O prazo curto e so para a pergunta; baixar numa internet lenta demora mais.
    if let Some(u) = &mut u { u.timeout = Some(Duration::from_secs(900)); }
    let v = u.as_ref().map(|u| u.version.clone());
    *NOVA.lock().unwrap() = u;
    Ok(v)
}

/// Procura um pouco depois de abrir e duas vezes por dia. Cada versao nova e avisada uma vez so.
pub fn vigiar(app: AppHandle) {
    if !procura(&app) { return; }
    thread::spawn(move || {
        thread::sleep(Duration::from_secs(60));
        loop {
            if let Ok(Some(v)) = tauri::async_runtime::block_on(procurar(&app)) {
                let avisada = dados::dados_ler(app.clone(), "versao-avisada".into()).unwrap_or_default();
                if avisada.as_str() != Some(&v) {
                    let _ = janelas::notificar(app.clone(), format!("Devito {v} disponível"), "Para atualizar, abra o Devito e vá em Mais.".into());
                    if let Err(e) = dados::dados_salvar(app.clone(), "versao-avisada".into(), v.into()) { eprintln!("atualização: {e}"); }
                }
            }
            thread::sleep(Duration::from_secs(12 * 3600));
        }
    });
}

/// A versao deste programa e a nova, se houver. Com `agora`, pergunta de novo ao GitHub.
#[tauri::command]
pub async fn versao(app: AppHandle, agora: bool) -> Result<Versao, String> {
    let procura = procura(&app);
    if agora && procura { procurar(&app).await?; }
    let nova = NOVA.lock().unwrap().as_ref().map(|u| u.version.clone());
    Ok(Versao { atual: app.package_info().version.to_string(), nova, procura })
}

/// Baixa, confere a assinatura e abre o instalador, que fecha este programa e abre o novo. So volta daqui se algo der errado.
#[tauri::command]
pub async fn atualizar(app: AppHandle) -> Result<(), String> {
    let u = NOVA.lock().unwrap().clone().ok_or("Nenhuma versão nova encontrada.")?;
    if BAIXANDO.swap(true, Relaxed) { return Err("A atualização já está sendo baixada.".into()); }
    let r = baixar_e_instalar(&app, &u).await;
    BAIXANDO.store(false, Relaxed);
    r
}
async fn baixar_e_instalar(app: &AppHandle, u: &Update) -> Result<(), String> {
    let gravando = || if janelas::gravando_agora() { Err("Pare a gravação de tela antes de atualizar.".to_string()) } else { Ok(()) };
    gravando()?;
    let (mut veio, mut antes) = (0u64, 0);
    let b = u.download(|n, total| {
        veio += n as u64;
        let p = porcento(veio, total);
        if p != antes { antes = p; let _ = app.emit_to("painel", "atualizando", p); }
    }, || {}).await.map_err(|e| { eprintln!("atualização: {e}"); motivo(&e) })?;
    // Uma gravacao pode ter comecado enquanto baixava.
    gravando()?;
    u.install(b).map_err(|e| { eprintln!("atualização: {e}"); "O instalador não abriu. Nada foi mudado; tente de novo.".into() })
}
fn porcento(veio: u64, total: Option<u64>) -> u64 { total.filter(|t| *t > 0).map_or(0, |t| (veio * 100 / t).min(100)) }
fn motivo(e: &tauri_plugin_updater::Error) -> String {
    use tauri_plugin_updater::Error::*;
    match e {
        Network(_) | Reqwest(_) | Io(_) => "Não consegui baixar a versão nova. Confira a internet e tente de novo.".into(),
        _ => "O arquivo baixado não passou na conferência de segurança, então não foi instalado.".into(),
    }
}

#[cfg(test)]
#[test]
fn porcento_nunca_passa_de_cem() {
    assert_eq!((porcento(50, Some(200)), porcento(300, Some(200)), porcento(5, None), porcento(5, Some(0))), (25, 100, 0, 0));
}
