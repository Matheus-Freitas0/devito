//! O que merece um aviso rapido na ilha: internet, bateria, aparelhos, volume, Caps Lock e os recados do proprio Devito.
//! O Windows chama quando algo muda; quase nada aqui fica perguntando. Nenhuma tecla e vigiada.
use crate::{dados, ilha::{pedir, Pedido}, janelas};
use serde_json::{json, Value};
use std::{collections::HashMap, sync::{atomic::{AtomicU32, Ordering::Relaxed}, mpsc::{channel, RecvTimeoutError, Sender}, OnceLock}, thread, time::{Duration, Instant}};
use tauri::AppHandle;
use windows::{core::{implement, Ref, Result, GUID, HSTRING, PCWSTR, PWSTR}, Devices::{Bluetooth::*, Enumeration::*}, Foundation::TypedEventHandler, Networking::Connectivity::*, Win32::{
    Foundation::{HANDLE, PROPERTYKEY}, Media::Audio::{Endpoints::*, *}, System::{Com::{StructuredStorage::{PropVariantClear, PropVariantToStringAlloc}, *}, Power::*, SystemServices::{GUID_ACDC_POWER_SOURCE, GUID_BATTERY_PERCENTAGE_REMAINING}}, UI::WindowsAndMessaging::{DEVICE_NOTIFY_CALLBACK, REGISTER_NOTIFICATION_FLAGS},
}};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tipo { Internet, Energia, Aparelho, Volume, Caps, Lembrete, Versao, Gravacao }
use Tipo::*;
/// O nome de cada tipo nos dados e na aba Avisos.
const TIPOS: [(Tipo, &str); 8] = [(Internet, "internet"), (Energia, "energia"), (Aparelho, "aparelho"), (Volume, "volume"), (Caps, "caps"), (Lembrete, "lembrete"), (Versao, "versao"), (Gravacao, "gravacao")];
impl Tipo {
    /// Nao pode se perder: sem lugar na ilha, vira uma notificacao do Windows.
    pub fn importa(self) -> bool { matches!(self, Lembrete | Versao | Gravacao) }
    /// So vale no instante em que acontece.
    pub fn rapido(self) -> bool { matches!(self, Volume | Caps) }
    fn bit(self) -> u32 { 1 << self as u32 }
}

#[derive(Clone, PartialEq, Debug)]
pub struct Aviso {
    pub tipo: Tipo, pub icone: &'static str, pub titulo: String, pub texto: String,
    /// De 0 a 1: desenha uma barra no lugar do texto.
    pub nivel: Option<f32>, pub alerta: bool,
    /// O que abrir com um clique: evento e valor da pagina.
    pub abre: Option<(&'static str, &'static str)>,
    /// Dois avisos com a mesma chave sao o mesmo assunto: o novo toma o lugar do antigo.
    pub chave: String, pub nasceu: Instant,
}
impl Aviso {
    fn novo(tipo: Tipo, icone: &'static str, titulo: impl Into<String>, texto: impl Into<String>) -> Self {
        Self { tipo, icone, titulo: titulo.into(), texto: texto.into(), nivel: None, alerta: false, abre: None, chave: format!("{tipo:?}"), nasceu: Instant::now() }
    }
    pub fn lembrete(t: &str) -> Self { Self { abre: Some(("aba", "rotina")), chave: format!("lembrete {t}"), ..Self::novo(Lembrete, "rotina", "Lembrete", t) } }
    pub fn versao(v: &str) -> Self { Self { abre: Some(("aba", "mais")), ..Self::novo(Versao, "baixar", format!("Devito {v} disponível"), "Clique para ver e atualizar.") } }
    pub fn gravacao(arq: &str) -> Self { Self { abre: Some(("aba", "gravar")), ..Self::novo(Gravacao, "gravar", "Gravação salva", arq) } }
    /// Quanto tempo fica na ilha.
    pub fn dura(&self) -> Duration { Duration::from_millis(match self.tipo { Volume => 1500, Caps => 1300, Lembrete | Versao => 10_000, Gravacao => 5000, _ if self.alerta => 5000, _ => 3000 }) }
}

/// Um bit para cada tipo ligado. Quem nunca mexeu nisso tem todos.
static LIGADOS: AtomicU32 = AtomicU32::new(u32::MAX);
fn mascara(v: &Value) -> u32 { TIPOS.iter().filter(|(_, n)| v[*n].as_bool().unwrap_or(true)).fold(0, |m, (t, _)| m | t.bit()) }
fn ligado(t: Tipo) -> bool { LIGADOS.load(Relaxed) & t.bit() != 0 }

/// Manda para a ilha. Desligado, o que importa continua chegando pelo Windows, como era antes.
pub fn avisar(app: &AppHandle, a: Aviso) { if ligado(a.tipo) { pedir(Pedido::Aviso(Box::new(a))) } else if a.tipo.importa() { pelo_windows(app, &a) } }
pub fn pelo_windows(app: &AppHandle, a: &Aviso) {
    let (app, t, x) = (app.clone(), a.titulo.clone(), a.texto.clone());
    thread::spawn(move || if let Err(e) = janelas::notificar(app, t, x) { eprintln!("aviso: {e}"); });
}

#[tauri::command]
pub fn avisos_ligados() -> Value { TIPOS.iter().map(|(t, n)| (n.to_string(), json!(ligado(*t)))).collect::<serde_json::Map<_, _>>().into() }
#[tauri::command]
pub fn avisos_ligar(app: AppHandle, tipo: String, ligado: bool) -> std::result::Result<(), String> {
    let t = TIPOS.iter().find(|t| t.1 == tipo).ok_or("Não conheço esse aviso.")?.0;
    let mut v = dados::dados_ler(app.clone(), "avisos".into())?;
    if !v.is_object() { v = json!({}); }
    v[&tipo] = json!(ligado);
    dados::dados_salvar(app, "avisos".into(), v)?;
    if ligado { LIGADOS.fetch_or(t.bit(), Relaxed); } else { LIGADOS.fetch_and(!t.bit(), Relaxed); }
    Ok(())
}
/// Mostra como cada tipo aparece, mesmo num PC sem bateria ou Bluetooth.
#[tauri::command]
pub fn aviso_exemplo(tipo: String) {
    let a = match tipo.as_str() {
        "internet" => sem_internet("Casa"), "energia" => fraca(20), "aparelho" => aparelho("Fone de ouvido", true), "volume" => volume(45, false), "caps" => caps(true),
        "lembrete" => Aviso::lembrete("Beber água"), "versao" => Aviso { abre: None, ..Aviso::versao("9.9.9") }, _ => Aviso::gravacao("Exemplo.mp4"),
    };
    pedir(Pedido::Aviso(Box::new(a)));
}

// --- O que dizer em cada caso. Sem falar com o Windows, para poder ser testado. ---
fn volume(p: u32, mudo: bool) -> Aviso {
    if mudo { Aviso::novo(Volume, "mudo", "Som desligado", "Aumente o volume ou tire do mudo.") } else { Aviso { nivel: Some(p as f32 / 100.0), ..Aviso::novo(Volume, if p == 0 { "mudo" } else { "som" }, "Volume", format!("{p}%")) } }
}
pub fn caps(on: bool) -> Aviso { Aviso::novo(Caps, "caps", if on { "Caps Lock ligado" } else { "Caps Lock desligado" }, if on { "As letras saem MAIÚSCULAS." } else { "As letras saem normais." }) }
fn aparelho(n: &str, on: bool) -> Aviso { Aviso { chave: format!("aparelho {n}"), ..Aviso::novo(Aparelho, "bluetooth", n, if on { "Conectado" } else { "Desconectado" }) } }
fn sem_internet(rede: &str) -> Aviso { Aviso { alerta: true, ..Aviso::novo(Internet, "semrede", "Sem internet", if rede.is_empty() { "Nenhuma rede conectada.".into() } else { format!("{rede} está sem acesso.") }) } }

#[derive(Clone, PartialEq, Default, Debug)]
struct Rede { internet: bool, nome: String, wifi: bool }
fn mudou_rede(antes: &Rede, r: &Rede) -> Option<Aviso> {
    let ic = if r.wifi { "wifi" } else { "cabo" };
    let como = if r.wifi { format!("Wi‑Fi {}", r.nome) } else { r.nome.clone() };
    match (antes.internet, r.internet) {
        (true, false) => Some(sem_internet(&r.nome)),
        (false, true) => Some(Aviso::novo(Internet, ic, "Internet de volta", como)),
        (true, true) if antes.nome != r.nome || antes.wifi != r.wifi => Some(Aviso::novo(Internet, ic, if r.wifi { "Wi‑Fi conectado" } else { "Rede conectada" }, r.nome.clone())),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Bateria { pub tomada: bool, pub pct: u8 }
fn fraca(p: u8) -> Aviso { com_nivel(p, true, "bateria", if p <= 10 { "Bateria no fim, ligue agora" } else { "Bateria fraca" }) }
fn com_nivel(p: u8, alerta: bool, ic: &'static str, t: &str) -> Aviso { Aviso { nivel: Some(p as f32 / 100.0), alerta, ..Aviso::novo(Energia, ic, t, format!("{p}%")) } }
/// Uma vez ao cruzar 20% e outra ao cruzar 10%. `antes` vazio e o comeco: so interessa se ja estiver fraca.
fn mudou_bateria(antes: Option<Bateria>, b: Bateria) -> Option<Aviso> {
    let cruzou = |m: u8| b.pct <= m && antes.is_none_or(|a| a.pct > m);
    if !b.tomada && (cruzou(10) || cruzou(20)) { return Some(fraca(b.pct)); }
    let a = antes?;
    if b.tomada != a.tomada { return Some(com_nivel(b.pct, false, if b.tomada { "carregador" } else { "bateria" }, if b.tomada { "Carregador conectado" } else { "Carregador desconectado" })); }
    (b.tomada && b.pct == 100 && a.pct < 100).then(|| com_nivel(100, false, "bateria", "Bateria cheia, já pode tirar"))
}

// --- As perguntas ao Windows ---
fn ler_rede() -> Rede {
    // Sem nenhuma rede, o Windows nao devolve um perfil.
    let Ok(p) = NetworkInformation::GetInternetConnectionProfile() else { return Rede::default() };
    Rede { internet: p.GetNetworkConnectivityLevel().is_ok_and(|n| n == NetworkConnectivityLevel::InternetAccess), nome: p.ProfileName().map(|n| n.to_string()).unwrap_or_default(), wifi: p.IsWlanConnectionProfile().unwrap_or(false) }
}
/// Vazio em PC sem bateria, ou quando o Windows ainda nao sabe quanto ela tem.
fn ler_bateria() -> Option<Bateria> {
    // Para ver a bateria da ilha num PC de mesa, nos testes: DEVITO_BATERIA=62, ou 62+ na tomada.
    #[cfg(debug_assertions)]
    if let Ok(v) = std::env::var("DEVITO_BATERIA") { return v.trim_end_matches('+').parse().ok().map(|pct| Bateria { tomada: v.ends_with('+'), pct }); }
    let mut s = SYSTEM_POWER_STATUS::default();
    unsafe { GetSystemPowerStatus(&mut s) }.ok()?;
    (s.BatteryFlag & 128 == 0 && s.BatteryLifePercent <= 100 && s.ACLineStatus <= 1).then_some(Bateria { tomada: s.ACLineStatus == 1, pct: s.BatteryLifePercent })
}

enum Sinal { Rede, Energia, Volume(u32, bool), Saida, Bluetooth(String, bool) }
static FALA: OnceLock<Sender<Sinal>> = OnceLock::new();
fn sinal(s: Sinal) { if let Some(f) = FALA.get() { let _ = f.send(s); } }

/// O volume mudado pela roda do Devito ja aparece nela: este nome diz quem mudou.
pub const DEVITO: GUID = GUID::from_u128(0x6f1b7a52_3c0e_4d7b_9a41_d3f1705c8e26);

#[implement(IAudioEndpointVolumeCallback)]
struct OuveVolume;
impl IAudioEndpointVolumeCallback_Impl for OuveVolume_Impl {
    fn OnNotify(&self, n: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> Result<()> {
        if let Some(n) = unsafe { n.as_ref() } { if n.guidEventContext != DEVITO { sinal(Sinal::Volume((n.fMasterVolume * 100.0).round() as u32, n.bMuted.as_bool())); } }
        Ok(())
    }
}
#[implement(IMMNotificationClient)]
struct OuveSaida;
impl IMMNotificationClient_Impl for OuveSaida_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> Result<()> { Ok(()) }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> Result<()> { Ok(()) }
    fn OnDefaultDeviceChanged(&self, f: EDataFlow, r: ERole, _: &PCWSTR) -> Result<()> { if f == eRender && r == eMultimedia { sinal(Sinal::Saida); } Ok(()) }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, _: &PROPERTYKEY) -> Result<()> { Ok(()) }
}
unsafe fn texto(p: PWSTR) -> String { let t = p.to_string().unwrap_or_default(); CoTaskMemFree(Some(p.0 as _)); t }

/// A saida de som em uso. Enquanto isto existe, o Windows avisa cada mudanca de volume dela.
struct Saida { id: String, nome: String, vol: IAudioEndpointVolume, ouve: IAudioEndpointVolumeCallback, agora: (u32, bool) }
impl Saida {
    fn nova(e: &IMMDeviceEnumerator) -> Result<Self> {
        unsafe {
            let d = e.GetDefaultAudioEndpoint(eRender, eMultimedia)?;
            let id = texto(d.GetId()?);
            // PKEY_Device_FriendlyName: "Fones de ouvido (marca)".
            let nome = (|| { let mut v = d.OpenPropertyStore(STGM_READ)?.GetValue(&PROPERTYKEY { fmtid: GUID::from_u128(0xa45c254e_df1c_4efd_8020_67d146a850e0), pid: 14 })?; let t = PropVariantToStringAlloc(&v).map(|p| texto(p)); let _ = PropVariantClear(&mut v); t })().unwrap_or_default();
            let vol: IAudioEndpointVolume = d.Activate(CLSCTX_ALL, None)?;
            let agora = ((vol.GetMasterVolumeLevelScalar()? * 100.0).round() as u32, vol.GetMute()?.as_bool());
            let ouve: IAudioEndpointVolumeCallback = OuveVolume.into();
            vol.RegisterControlChangeNotify(&ouve)?;
            Ok(Self { id, nome, vol, ouve, agora })
        }
    }
}
impl Drop for Saida { fn drop(&mut self) { unsafe { let _ = self.vol.UnregisterControlChangeNotify(&self.ouve); } } }

/// Avisa quem conecta e quem sai. Os que ja estavam conectados no comeco nao contam.
fn ouvir_bluetooth(filtro: HSTRING) -> Result<DeviceWatcher> {
    #[derive(Default)]
    struct Lista { pronta: bool, nomes: HashMap<String, String> }
    let l = std::sync::Arc::new(std::sync::Mutex::new(Lista::default()));
    let w = DeviceInformation::CreateWatcherAqsFilter(&filtro)?;
    let a = l.clone();
    w.Added(&TypedEventHandler::new(move |_, d: Ref<DeviceInformation>| {
        let d = d.ok()?;
        let (id, nome) = (d.Id()?.to_string(), d.Name()?.to_string());
        let mut l = a.lock().unwrap();
        l.nomes.insert(id, nome.clone());
        if l.pronta { sinal(Sinal::Bluetooth(nome, true)); }
        Ok(())
    }))?;
    let r = l.clone();
    w.Removed(&TypedEventHandler::new(move |_, d: Ref<DeviceInformationUpdate>| {
        let id = d.ok()?.Id()?.to_string();
        if let Some(nome) = r.lock().unwrap().nomes.remove(&id) { sinal(Sinal::Bluetooth(nome, false)); }
        Ok(())
    }))?;
    // Sem ouvir as atualizacoes, o Windows para de mandar as saidas.
    w.Updated(&TypedEventHandler::new(|_, _: Ref<DeviceInformationUpdate>| Ok(())))?;
    w.EnumerationCompleted(&TypedEventHandler::new(move |_, _| { l.lock().unwrap().pronta = true; Ok(()) }))?;
    w.Start()?;
    Ok(w)
}

unsafe extern "system" fn energia_mudou(_: *const core::ffi::c_void, _: u32, _: *const core::ffi::c_void) -> u32 { sinal(Sinal::Energia); 0 }

pub fn vigiar(app: AppHandle) {
    LIGADOS.store(mascara(&dados::dados_ler(app.clone(), "avisos".into()).unwrap_or_default()), Relaxed);
    thread::spawn(move || {
        let (tx, rx) = channel();
        let _ = FALA.set(tx);
        unsafe { let _ = CoInitializeEx(None, COINIT_MULTITHREADED); }
        let diz = |o: &str, e: windows::core::Error| eprintln!("avisos, {o}: {e}");
        // Cada parte cuida de si: um PC sem som ou sem Bluetooth continua com os outros avisos.
        if let Err(e) = NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(|_| { sinal(Sinal::Rede); Ok(()) })) { diz("rede", e); }
        let _bt: Vec<_> = [BluetoothDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected), BluetoothLEDevice::GetDeviceSelectorFromConnectionStatus(BluetoothConnectionStatus::Connected)]
            .into_iter().filter_map(|f| f.and_then(ouvir_bluetooth).map_err(|e| diz("Bluetooth", e)).ok()).collect();
        for g in [GUID_ACDC_POWER_SOURCE, GUID_BATTERY_PERCENTAGE_REMAINING] {
            // O Windows guarda o endereco destes parametros enquanto o programa vive.
            let p = Box::leak(Box::new(DEVICE_NOTIFY_SUBSCRIBE_PARAMETERS { Callback: Some(energia_mudou), Context: std::ptr::null_mut() }));
            let mut h = std::ptr::null_mut();
            let r = unsafe { PowerSettingRegisterNotification(&g, REGISTER_NOTIFICATION_FLAGS(DEVICE_NOTIFY_CALLBACK.0), HANDLE(p as *mut _ as _), &mut h) };
            if r.is_err() { diz("energia", r.to_hresult().into()); }
        }
        let sons: Option<IMMDeviceEnumerator> = unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(|e| diz("som", e)).ok();
        let ouve: IMMNotificationClient = OuveSaida.into();
        if let Some(s) = &sons { if let Err(e) = unsafe { s.RegisterEndpointNotificationCallback(&ouve) } { diz("som", e); } }
        let mut saida = sons.as_ref().and_then(|s| Saida::nova(s).ok());

        let (mut rede, mut bat, comeco) = (ler_rede(), None, Instant::now());
        let (mut ver_rede, mut ver_saida) = (None::<Instant>, None::<Instant>);
        let mut ultimo_bt: Option<(String, bool, Instant)> = None;
        let ve_bateria = |bat: &mut Option<Bateria>| { let b = ler_bateria(); if *bat != b { pedir(Pedido::Bateria(b)); if let Some(a) = b.and_then(|b| mudou_bateria(*bat, b)) { avisar(&app, a); } *bat = b; } };
        ve_bateria(&mut bat);
        loop {
            // Uma olhada por minuto cobre um recado do Windows que nao tenha chegado.
            let ate = [ver_rede, ver_saida].into_iter().flatten().min().map_or(Duration::from_secs(60), |t| t.saturating_duration_since(Instant::now()));
            match rx.recv_timeout(ate) {
                // A rede oscila ao trocar: espera assentar antes de dizer qualquer coisa.
                Ok(Sinal::Rede) => ver_rede = Some(Instant::now() + Duration::from_millis(2500)),
                Ok(Sinal::Energia) => ve_bateria(&mut bat),
                Ok(Sinal::Volume(p, m)) => if let Some(s) = &mut saida { if s.agora != (p, m) { s.agora = (p, m); avisar(&app, volume(p, m)); } },
                Ok(Sinal::Saida) => ver_saida = Some(Instant::now() + Duration::from_millis(1500)),
                Ok(Sinal::Bluetooth(n, on)) => {
                    // Um fone aparece duas vezes, uma em cada tipo de Bluetooth.
                    let repetido = ultimo_bt.as_ref().is_some_and(|(x, o, t)| *x == n && *o == on && t.elapsed() < Duration::from_secs(5));
                    if !n.is_empty() && !repetido { avisar(&app, aparelho(&n, on)); }
                    ultimo_bt = Some((n, on, Instant::now()));
                }
                Err(RecvTimeoutError::Timeout) => { if ver_rede.is_none() && ver_saida.is_none() { ver_rede = Some(Instant::now()); ve_bateria(&mut bat); } }
                Err(RecvTimeoutError::Disconnected) => return,
            }
            if ver_rede.is_some_and(|t| Instant::now() >= t) {
                ver_rede = None;
                let r = ler_rede();
                // Ao ligar o PC, a rede ainda esta entrando: isso nao e novidade.
                if comeco.elapsed() > Duration::from_secs(20) { if let Some(a) = mudou_rede(&rede, &r) { avisar(&app, a); } }
                rede = r;
            }
            if ver_saida.is_some_and(|t| Instant::now() >= t) {
                ver_saida = None;
                let nova = sons.as_ref().and_then(|s| Saida::nova(s).ok());
                let bt = ultimo_bt.as_ref().is_some_and(|b| b.2.elapsed() < Duration::from_secs(6));
                if let Some(n) = &nova { if !bt && !n.nome.is_empty() && saida.as_ref().is_none_or(|s| s.id != n.id) { avisar(&app, Aviso::novo(Aparelho, "fone", "O som agora sai em", n.nome.clone())); } }
                saida = nova;
            }
        }
    });
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn bateria_avisa_uma_vez_por_faixa() {
        let b = |tomada, pct| Bateria { tomada, pct };
        let t = |a: Option<Bateria>, n| mudou_bateria(a, n).map(|a| (a.titulo, a.alerta));
        assert_eq!(t(Some(b(false, 21)), b(false, 20)), Some(("Bateria fraca".into(), true)));
        assert_eq!(t(Some(b(false, 20)), b(false, 19)), None);
        assert_eq!(t(Some(b(false, 11)), b(false, 10)), Some(("Bateria no fim, ligue agora".into(), true)));
        assert_eq!(t(Some(b(false, 10)), b(false, 9)), None);
        assert_eq!(t(Some(b(false, 50)), b(true, 50)), Some(("Carregador conectado".into(), false)));
        assert_eq!(t(Some(b(true, 50)), b(false, 50)), Some(("Carregador desconectado".into(), false)));
        assert_eq!(t(Some(b(true, 99)), b(true, 100)), Some(("Bateria cheia, já pode tirar".into(), false)));
        assert_eq!(t(Some(b(true, 100)), b(true, 100)), None);
        // Ao abrir: com carga, silencio; fraca e fora da tomada, avisa.
        assert_eq!((t(None, b(false, 80)), t(None, b(true, 5))), (None, None));
        assert_eq!(t(None, b(false, 8)), Some(("Bateria no fim, ligue agora".into(), true)));
    }
    #[test]
    fn rede_so_avisa_o_que_mudou() {
        let r = |internet, nome: &str, wifi| Rede { internet, nome: nome.into(), wifi };
        let t = |a: &Rede, b: &Rede| mudou_rede(a, b).map(|a| (a.titulo, a.texto, a.icone));
        let (casa, rua) = (r(true, "Casa", true), r(true, "Celular", true));
        assert_eq!(t(&casa, &casa), None);
        assert_eq!(t(&casa, &Rede::default()), Some(("Sem internet".into(), "Nenhuma rede conectada.".into(), "semrede")));
        assert_eq!(t(&casa, &r(false, "Casa", true)), Some(("Sem internet".into(), "Casa está sem acesso.".into(), "semrede")));
        assert_eq!(t(&Rede::default(), &casa), Some(("Internet de volta".into(), "Wi‑Fi Casa".into(), "wifi")));
        assert_eq!(t(&casa, &rua), Some(("Wi‑Fi conectado".into(), "Celular".into(), "wifi")));
        assert_eq!(t(&casa, &r(true, "Rede", false)), Some(("Rede conectada".into(), "Rede".into(), "cabo")));
        assert_eq!(t(&Rede::default(), &r(false, "Casa", true)), None);
    }
    #[test]
    fn cada_tipo_se_desliga_sozinho() {
        let m = mascara(&json!({ "volume": false, "caps": true }));
        assert!(TIPOS.iter().all(|(t, _)| (m & t.bit() != 0) == (*t != Volume)));
        assert_eq!(mascara(&Value::Null), TIPOS.iter().fold(0, |m, t| m | t.0.bit()));
        // A aba Avisos mostra todos os tipos, e todo aviso tem desenho.
        let js = include_str!("../../ui/aba-avisos.js");
        for (_, n) in TIPOS { assert!(js.contains(&format!("[\"{n}\", ")), "{n}"); }
        for i in ["mudo", "som", "caps", "bluetooth", "semrede", "wifi", "cabo", "bateria", "carregador", "fone", "rotina", "baixar", "gravar"] { assert!(crate::desenho::achar_icone(include_str!("../../ui/icones.js"), i).is_some(), "{i}"); }
    }
}
