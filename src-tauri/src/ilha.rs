//! A ilha do topo em Rust puro: a capsula, o cartao que abre com o mouse em cima e a caixa que cresce ate virar o painel.
//! O painel em si e uma pagina, que so existe enquanto e usada (janelas.rs). Esta parte fica sempre ligada, por isso e leve.
use crate::{desenho::{self as d, com, curva, letra, sobre, Cor, Tela, AL, CX, CX2, FR, FUNDO, LN, SUAVE, TX}, janelas, roda::{self, Roda}};
use serde_json::Value;
use std::{cell::RefCell, collections::{HashMap, VecDeque}, sync::{atomic::{AtomicBool, Ordering::Relaxed}, mpsc::{channel, Receiver, Sender}, Mutex, OnceLock}, thread, time::{Duration, Instant}};
use tauri::{AppHandle, Listener, Manager};
use windows::{core::w, Win32::{Foundation::*, Graphics::{Dwm::DwmFlush, Gdi::*}, System::{Com::*, SystemInformation::GetLocalTime, Threading::{GetCurrentThread, GetCurrentThreadId, SetThreadPriority, THREAD_PRIORITY_HIGHEST}}, UI::{HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI}, Input::KeyboardAndMouse::{ReleaseCapture, SetCapture}, WindowsAndMessaging::*}}};

const ICONES: &str = include_str!("../../ui/icones.js");
pub const ROSTO: &[u8] = include_bytes!("../arte/rosto.png");
const MOLETOM: &[u8] = include_bytes!("../arte/moletom.png");

pub enum Pedido {
    Abrir, Fechar, Visivel, Tema(Value), Coberta, Grava(bool), Pc(f32, f32), Clima(String, String),
    RodaAbre(Box<roda::Abrir>), RodaSolta(bool), Icones(HashMap<String, Vec<u8>>), Volume(Option<u32>),
}
static CANAL: OnceLock<(Mutex<Sender<Pedido>>, u32)> = OnceLock::new();
/// Chama a parte desenhada em Rust, de qualquer thread.
pub fn pedir(p: Pedido) {
    if let Some((c, t)) = CANAL.get() { let _ = c.lock().unwrap().send(p); unsafe { let _ = PostThreadMessageW(*t, WM_APP, WPARAM(0), LPARAM(0)); } }
}
/// A capsula esta na tela? Sem ninguem olhando, o uso do PC nao precisa ser medido.
pub static NA_TELA: AtomicBool = AtomicBool::new(true);

thread_local! { static FILA: RefCell<VecDeque<(isize, u32, usize, isize)>> = const { RefCell::new(VecDeque::new()) }; }
/// So anota o que chegou; o laco cuida depois, sem uma mensagem atropelar a outra.
unsafe extern "system" fn recebe(h: HWND, m: u32, wp: WPARAM, l: LPARAM) -> LRESULT {
    let tecla = matches!(m, WM_KEYDOWN | WM_SYSKEYDOWN);
    if tecla || matches!(m, WM_MOUSEMOVE | WM_LBUTTONDOWN | WM_LBUTTONUP | WM_RBUTTONUP | WM_MOUSEWHEEL | WM_ACTIVATE | WM_DISPLAYCHANGE) { FILA.with(|f| f.borrow_mut().push_back((h.0 as isize, m, wp.0, l.0))); }
    match m {
        WM_MOUSEACTIVATE => LRESULT(MA_NOACTIVATE as isize),
        // Alt com outra tecla nao pode abrir menu nem tocar o som de erro.
        WM_KEYDOWN | WM_SYSKEYDOWN | WM_SYSCHAR | WM_SYSCOMMAND | WM_CLOSE => LRESULT(0),
        _ => DefWindowProcW(h, m, wp, l),
    }
}

/// Um valor que vai de 0 a 1 com o tempo.
#[derive(Clone, Copy)]
pub struct Anda { ini: Instant, espera: f32, dura: f32, de: f32, para: f32 }
impl Anda {
    pub fn parado(v: f32) -> Self { Self { ini: Instant::now(), espera: 0.0, dura: 0.0, de: v, para: v } }
    pub fn vai(&mut self, para: f32, dura: f32, espera: f32) { let de = self.v(); *self = Self { ini: Instant::now(), espera, dura: if calmo() { 0.0 } else { dura }, de, para }; }
    fn t(&self) -> f32 { let t = self.ini.elapsed().as_secs_f32() - self.espera; if self.dura <= 0.0 { if t < 0.0 { 0.0 } else { 1.0 } } else { (t / self.dura).clamp(0.0, 1.0) } }
    pub fn v(&self) -> f32 { self.de + (self.para - self.de) * curva(self.t(), [0.0, 0.0, 0.58, 1.0]) }
    pub fn anda(&self) -> bool { self.de != self.para && self.t() < 1.0 }
}
/// A pessoa pediu ao Windows para nao animar.
fn calmo() -> bool {
    static C: OnceLock<bool> = OnceLock::new();
    *C.get_or_init(|| { let mut b = BOOL(1); unsafe { let _ = SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, Some(&mut b as *mut _ as _), Default::default()); } !b.as_bool() })
}
use windows::core::BOOL;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Modo { Capsula, Cartao, Painel }
const TAM: fn(Modo, f32) -> [f32; 3] = |m, cap| match m { Modo::Capsula => [cap, 38.0, 19.0], Modo::Cartao => [760.0, 236.0, 26.0], Modo::Painel => [1184.0, 766.0, 28.0] };
/// Folga em volta da caixa, transparente: o Devito nao tem sombra.
const LADO: f32 = 32.0;
const PE: f32 = 36.0;

/// id, nome, icone, e o que a pagina recebe (evento, valor). Sem evento, a acao e feita aqui.
const ATALHOS: &[(&str, &str, &str, &str)] = &[
    ("pc", "PC", "pc", "aba"), ("tradutor", "Tradutor", "tradutor", "aba"), ("gravar", "Gravar", "gravar", "gravar"), ("rotina", "Rotina", "rotina", "aba"),
    ("whatsapp", "WhatsApp", "whatsapp", "social"), ("instagram", "Instagram", "instagram", "social"), ("mapa", "Mapa mental", "mapa", "aba"), ("hoje", "Hoje", "hoje", "aba"),
    ("ajustes", "Ajustes", "ajustes", "aba"), ("temas", "Temas", "temas", "aba"), ("jogo", "Modo jogo", "jogo", ""), ("bloquear", "Bloquear", "bloquear", ""),
    ("desligar", "Desligar", "desligar", "energia"), ("geral", "Visão geral", "geral", "aba"), ("correio", "E-mail", "correio", "aba"),
];
const DICAS: &[&str] = &[
    "Segure Alt+Q, aponte e solte. Com um toque só, o menu fica aberto.", "Selecione um texto e aperte Alt+T para traduzir.",
    "Na aba Rotina você cria lembretes com dia e hora.", "Ctrl+Shift+W abre o WhatsApp aqui na ilha.",
    "Em Ajustes, “Resolver tudo” aplica tudo de uma vez e guarda como estava.", "Alt+Shift+H oculta a ilha e traz ela de volta.",
    "Ctrl+Shift+Espaço abre e fecha o painel.", "Gravou a tela? O vídeo fica em Vídeos\\Devito.",
];

struct Tema { cor: Cor, modelo: String, luz: bool, atalhos: Vec<String>, clima: bool, pc: bool, recado: bool }
impl Tema {
    fn de(v: &Value) -> Self {
        let w = |n: &str| v["widgets"][n].as_bool().unwrap_or(true);
        Self {
            cor: v["cor"].as_str().and_then(d::cor_de).unwrap_or(d::rgb(0x5b8def)), modelo: v["modelo"].as_str().unwrap_or("completa").into(), luz: v["luz"].as_bool().unwrap_or(false),
            atalhos: v["atalhos"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).filter(|x| ATALHOS.iter().any(|t| t.0 == *x)).take(8).map(String::from).collect())
                .unwrap_or_else(|| ["ajustes", "pc", "tradutor", "gravar", "rotina", "whatsapp", "mapa", "desligar"].map(String::from).to_vec()),
            clima: w("clima"), pc: w("pc"), recado: w("recado"),
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Parte { Capsula, Rec, Ocultar, Atalho(usize), Clima, Pc }

pub fn hora() -> String { let t = unsafe { GetLocalTime() }; format!("{:02}:{:02}", t.wHour, t.wMinute) }
fn data() -> String {
    let t = unsafe { GetLocalTime() };
    format!("{}., {} de {}.", ["dom", "seg", "ter", "qua", "qui", "sex", "sáb"][t.wDayOfWeek as usize % 7], t.wDay, ["jan", "fev", "mar", "abr", "mai", "jun", "jul", "ago", "set", "out", "nov", "dez"][(t.wMonth as usize + 11) % 12])
}
/// O mesmo texto de aba-hoje.js.
fn tempo(c: i64) -> &'static str {
    match c { 0 => "Céu limpo", ..=3 => "Nuvens", ..=48 => "Neblina", ..=57 => "Garoa", ..=67 => "Chuva", ..=77 => "Neve", ..=82 => "Pancadas de chuva", ..=86 => "Neve", _ => "Tempestade" }
}

struct Ilha {
    app: AppHandle, tela: Tela, tema: Tema, modo: Modo, capw: f32,
    de: [f32; 3], para: [f32; 3], passo: Anda, dura: f32,
    cap: Anda, cartao: Anda, esqueleto: Anda, fora: Anda, alfa: Anda,
    /// Escala, monitor e se a janela esta aparecendo.
    s: f32, mon: RECT, visivel: bool, cheia: bool, furada: bool, coberta: bool, erguer: bool,
    dentro: bool, espera_sair: bool, entra: Option<Instant>, sai: Option<Instant>, sobre: Option<Parte>, aperto: Option<(i32, Option<Parte>)>, cliques: u32, clique: Option<Instant>,
    grava: Option<Instant>, pc: (f32, f32), clima: (String, String), clima_em: Option<Instant>, desde: Instant, sujo: bool, texto: String, nasceu: Instant,
}

impl Ilha {
    fn nova(app: AppHandle, tela: Tela, tema: Tema) -> Self {
        let z = Anda::parado(0.0);
        let mut i = Self {
            app, tela, tema, modo: Modo::Capsula, capw: 200.0, de: TAM(Modo::Capsula, 200.0), para: TAM(Modo::Capsula, 200.0), passo: Anda::parado(1.0), dura: 0.34,
            cap: Anda::parado(1.0), cartao: z, esqueleto: z, fora: z, alfa: Anda::parado(1.0), s: 1.0, mon: RECT::default(), visivel: false, cheia: false, furada: true, coberta: false, erguer: false,
            dentro: false, espera_sair: false, entra: None, sai: None, sobre: None, aperto: None, cliques: 0, clique: None, grava: None, pc: (0.0, 0.0), clima: ("–".into(), "Escolha a cidade em Hoje".into()), clima_em: None,
            desde: Instant::now(), sujo: true, texto: String::new(), nasceu: Instant::now(),
        };
        i.monitor();
        i
    }
    fn monitor(&mut self) {
        unsafe {
            let m = MonitorFromPoint(POINT::default(), MONITOR_DEFAULTTOPRIMARY);
            let mut i = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
            let (mut x, mut y) = (96, 96);
            let _ = GetDpiForMonitor(m, MDT_EFFECTIVE_DPI, &mut x, &mut y);
            if GetMonitorInfoW(m, &mut i).as_bool() && (i.rcMonitor != self.mon || x as f32 / 96.0 != self.s) { (self.mon, self.s, self.sujo) = (i.rcMonitor, x as f32 / 96.0, true); }
        }
    }
    /// Largura, altura e raio da caixa neste instante.
    fn caixa(&self) -> [f32; 3] { let t = curva(self.passo.t(), SUAVE); std::array::from_fn(|i| self.de[i] + (self.para[i] - self.de[i]) * t) }
    fn cresce(&mut self, para: [f32; 3], dura: f32, espera: f32) { self.de = self.caixa(); self.para = para; self.dura = dura; self.passo = Anda::parado(0.0); self.passo.vai(1.0, dura, espera); }
    fn anima(&self) -> bool { self.visivel && [&self.passo, &self.cap, &self.cartao, &self.esqueleto, &self.fora, &self.alfa].iter().any(|a| a.anda()) }

    fn ir(&mut self, m: Modo, espera: f32) {
        if m == self.modo { return; }
        let antes = self.modo;
        (self.modo, self.entra, self.sai, self.desde, self.sujo) = (m, None, None, Instant::now(), true);
        if m == Modo::Capsula { self.monitor(); if antes == Modo::Painel { self.espera_sair = self.dentro; } }
        self.cresce(TAM(m, self.capw), match m { Modo::Capsula => 0.34, Modo::Cartao => 0.4, Modo::Painel => 0.48 }, espera);
        let (s, some) = (|a: &mut Anda, v: f32, t: f32, e: f32| if a.para != v { a.vai(v, t, e) }, espera);
        s(&mut self.cap, if m == Modo::Painel { 0.0 } else { 1.0 }, if m == Modo::Painel { 0.12 } else { 0.2 }, if m == Modo::Painel { 0.0 } else { some + 0.1 });
        s(&mut self.cartao, if m == Modo::Cartao { 1.0 } else { 0.0 }, if m == Modo::Cartao { 0.26 } else { 0.16 }, if m == Modo::Cartao { 0.07 } else { 0.0 });
        s(&mut self.esqueleto, if m == Modo::Painel { 1.0 } else { 0.0 }, 0.18, if m == Modo::Painel { 0.12 } else { some });
        if m == Modo::Cartao { self.ver_clima(); }
    }
    fn abrir(&mut self) {
        if self.modo == Modo::Painel { return; }
        self.ir(Modo::Painel, 0.0);
        self.aparece();
    }
    /// A pagina ja pintou por cima: esta caixa sai de baixo.
    fn cobrir(&mut self) { if self.modo == Modo::Painel && !self.coberta { self.coberta = true; self.alfa.vai(0.0, 0.12, 0.0); } }
    /// A pagina esta sumindo: a caixa volta por baixo dela e encolhe.
    fn fechar(&mut self) {
        self.coberta = false; self.alfa = Anda::parado(1.0);
        if self.modo != Modo::Painel { return; }
        // Um painel que abriu e fechou rapido ainda nao terminou de crescer.
        self.erguer = true;
        self.ir(Modo::Capsula, 0.13);
        self.aparece();
    }
    /// Mostra ou some conforme a escolha da pessoa, a tela cheia e o painel.
    fn aparece(&mut self) {
        let quer = self.modo == Modo::Painel || !janelas::ESCONDIDA.load(Relaxed);
        let alvo = if quer { 0.0 } else { 1.0 };
        if self.fora.para != alvo { if alvo == 0.0 && !self.visivel { self.fora = Anda::parado(1.0); } self.fora.vai(alvo, 0.26, if quer { 0.0 } else if self.passo.anda() { self.dura } else { 0.0 }); }
        if quer && (!self.cheia || self.modo == Modo::Painel) && !self.visivel {
            self.monitor(); self.visivel = true; self.sujo = true;
            unsafe { let _ = ShowWindow(self.tela.h, SW_SHOWNOACTIVATE); }
        }
        if self.visivel {
            // Nunca por cima da pagina do painel, que esta saindo.
            let p = janelas::PAINEL.load(Relaxed);
            let em = if p != 0 && (self.modo != Modo::Capsula || self.passo.anda()) { HWND(p as *mut _) } else { HWND_TOPMOST };
            unsafe { let _ = SetWindowPos(self.tela.h, Some(em), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
        }
        NA_TELA.store(quer, Relaxed);
    }
    fn some(&mut self) { if self.visivel { self.visivel = false; self.dentro = false; unsafe { let _ = ShowWindow(self.tela.h, SW_HIDE); } self.tela.solta(); } }

    fn capsula(&self) -> Vec<(String, i32, Cor, f32)> {
        let mut v = vec![];
        if let Some(t) = self.grava { let s = t.elapsed().as_secs(); v.push(("REC".into(), 600, AL, 14.0 + 14.0)); v.push((format!("{}:{:02}", s / 60, s % 60), 700, AL, 4.0)); }
        v.push((hora(), 600, TX, 14.0));
        if matches!(self.tema.modelo.as_str(), "data" | "larga") { v.push((data(), 400, FR, 14.0)); }
        if !matches!(self.tema.modelo.as_str(), "minima" | "data") {
            for (n, x) in [("CPU", self.pc.0), ("Memória", self.pc.1)] { v.push((n.into(), 400, FR, 14.0)); v.push((format!("{x:.0}%"), 600, TX, 4.0)); }
        }
        v
    }
    /// Onde fica cada atalho e cada cartao, contando do meio da caixa: x, y, largura, altura.
    fn lugares(&self) -> Vec<(Parte, [f32; 4])> {
        let mut v: Vec<_> = (0..self.tema.atalhos.len()).map(|k| (Parte::Atalho(k), [-363.0 + (k % 4) as f32 * 86.0, 42.0 + (k / 4) as f32 * 92.0, 78.0, 84.0])).collect();
        let peq: Vec<_> = [(self.tema.clima, Parte::Clima), (self.tema.pc, Parte::Pc)].into_iter().filter(|p| p.0).map(|p| p.1).collect();
        let a = if !peq.is_empty() && self.tema.recado { 85.0 } else { 178.0 };
        v.extend(peq.into_iter().enumerate().map(|(k, p)| (p, [-11.0 + k as f32 * 191.0, 42.0, 183.0, a])));
        v
    }
    fn em(&self, x: f32, y: f32) -> Option<Parte> {
        let c = self.caixa();
        if y < 0.0 || y >= c[1] || x.abs() > c[0] / 2.0 || self.modo == Modo::Painel { return None; }
        if y < 38.0 {
            if self.modo == Modo::Cartao && x > 380.0 - 14.0 - 70.0 { return Some(Parte::Ocultar); }
            let ini = -self.capw / 2.0;
            return Some(if self.grava.is_some() && x > ini + 38.0 && x < ini + 120.0 { Parte::Rec } else { Parte::Capsula });
        }
        self.lugares().into_iter().find(|(_, r)| x >= r[0] && x < r[0] + r[2] && y >= r[1] && y < r[1] + r[3]).map(|p| p.0)
    }

    fn pintar(&mut self) -> windows::core::Result<()> {
        let itens = self.capsula();
        // A capsula fica do tamanho do que mostra. Mudancas de um numero nao mexem nela.
        let mut larg = 6.0 + 28.0 + 16.0 + 2.0;
        for (t, p, _, vao) in &itens { larg += vao + self.tela.mede(t, letra(13.0, *p), 600.0)?.0; }
        let larg = larg.ceil();
        if (larg - self.capw).abs() > 3.0 { self.capw = larg; if self.modo == Modo::Capsula { if self.nasceu.elapsed() < Duration::from_secs(1) { self.para = TAM(Modo::Capsula, larg); self.de = self.para; } else { self.cresce(TAM(Modo::Capsula, larg), 0.34, 0.0); } } }
        let ([w, a, r], s) = (self.caixa(), self.s);
        // Enquanto a caixa muda, a janela fica do maior tamanho: redimensionar a cada quadro custa caro ao Windows.
        let (jw, ja) = if self.passo.anda() { (w.max(self.de[0]).max(self.para[0]), a.max(self.de[1]).max(self.para[1])) } else { (w, a) };
        let pw = 2 * ((jw / 2.0 + LADO) * s).ceil() as i32;
        let ph = ((ja + PE) * s).ceil() as i32;
        let x = pw as f32 / s / 2.0; // o meio da caixa
        let pos = POINT { x: self.mon.left + (self.mon.right - self.mon.left - pw) / 2, y: self.mon.top - (curva(self.fora.v(), [0.32, 0.72, 0.0, 1.0]) * ph as f32) as i32 };
        let (cap, cartao, esq) = (self.cap.v(), self.cartao.v(), self.esqueleto.v());
        let ac = self.tema.cor;
        let luz = self.tema.luz.then(|| self.luz(w, a));
        let anda = self.anima();
        let lugares = self.lugares();
        let alfa = self.alfa.v();
        // Emprestimos separados: a tela pinta enquanto le o resto da ilha.
        let Self { tela, tema, sobre: em, pc, clima, grava, .. } = self;
        // Abaixo do que esta escrito e acima dos cantos, a caixa e lisa.
        let (alto, pe) = (((if cartao > 0.0 { 232.0 } else { 72.0 }) * s) as i32, ((a - r - 4.0) * s) as i32);
        tela.pinta(pos, pw, ph, alfa, [alto, if pe - alto > 60 { pe } else { 0 }, (((a + PE) * s) as i32).min(ph)], |t| {
            t.transforma(s, 0.0, 0.0);
            let cx = [x - w / 2.0, -r - 2.0, w, a + r + 2.0];
            t.caixa(cx, r, FUNDO, Some(LN))?;
            unsafe { t.rt.PushAxisAlignedClip(&d::ret([cx[0] + 1.0, 0.0, w - 2.0, a - 1.0]), windows::Win32::Graphics::Direct2D::D2D1_ANTIALIAS_MODE_PER_PRIMITIVE); }
            let r = (|| {
                if cap > 0.0 {
                    let mut px = x - larg / 2.0 + 7.0;
                    let rosto = t.imagem("rosto", ROSTO, 56)?;
                    t.disco(px + 14.0, 19.0, 14.0, com(d::rgb(0xe9e3da), cap))?;
                    t.foto(&rosto, px, 5.0, 28.0, 14.0, cap)?;
                    px += 28.0;
                    for (n, (tx, p, c, vao)) in itens.iter().enumerate() {
                        px += vao;
                        if n == 0 && grava.is_some() { t.disco(px - 10.0, 19.0, 4.0, com(AL, cap * if grava.unwrap().elapsed().as_secs() % 2 == 0 { 1.0 } else { 0.35 }))?; }
                        px += t.texto(tx, px, 19.0, 600.0, letra(13.0, *p), com(*c, cap))?;
                    }
                }
                if cartao > 0.0 {
                    let c = |k: Cor| com(k, cartao);
                    let dy = -10.0 * (1.0 - cartao);
                    let on = *em == Some(Parte::Ocultar);
                    t.caixa([x + 296.0, 7.0, 70.0, 26.0], 13.0, c(CX2), Some(c(if on { ac } else { LN })))?;
                    t.texto("Ocultar", x + 296.0, 19.5, 70.0, letra(12.0, 400).meio(), c(TX))?;
                    for (p, [rx, ry, rw, rh]) in &lugares {
                        let (rx, ry, on) = (x + rx, ry + dy, *em == Some(*p));
                        match p {
                            Parte::Atalho(k) => {
                                let (id, nome, ic, _) = ATALHOS.iter().find(|i| i.0 == tema.atalhos[*k]).unwrap();
                                let rec = *id == "gravar" && grava.is_some();
                                t.caixa([rx, ry, *rw, *rh], 18.0, c(if rec { ac } else { CX }), on.then(|| c(ac)))?;
                                if let Some(svg) = d::achar_icone(ICONES, ic) { t.icone(svg, rx + rw / 2.0, ry + 31.0, 22.0, c(if rec { sobre(ac) } else { TX }))?; }
                                t.texto(if rec { "Parar" } else { nome }, rx + 3.0, ry + 58.0, rw - 6.0, letra(11.5, 400).meio(), c(if rec { sobre(ac) } else if on { TX } else { FR }))?;
                            }
                            _ => {
                                t.caixa([rx, ry, *rw, *rh], 18.0, c(CX), on.then(|| c(ac)))?;
                                let (cpu, uso) = (format!("{:.0}%", pc.0), format!("memória {:.0}%", pc.1));
                                let (ti, v, b) = if *p == Parte::Clima { ("Clima", clima.0.as_str(), clima.1.as_str()) } else { ("Processador", cpu.as_str(), uso.as_str()) };
                                t.texto(ti, rx + 14.0, ry + 19.0, rw - 28.0, letra(12.0, 400), c(FR))?;
                                t.texto(v, rx + 14.0, ry + 41.0, rw - 28.0, letra(22.0, 600), c(TX))?;
                                t.texto(b, rx + 14.0, ry + 64.0, rw - 28.0, letra(12.0, 400), c(FR))?;
                            }
                        }
                    }
                    if tema.recado {
                        let (ry, rh) = if tema.clima || tema.pc { (135.0 + dy, 85.0) } else { (42.0 + dy, 178.0) };
                        let (rx, meio) = (x - 11.0, ry + rh / 2.0);
                        t.caixa([rx, ry, 374.0, rh], 18.0, c(CX), None)?;
                        let m = t.imagem("moletom", MOLETOM, 116)?;
                        t.caixa([rx + 12.0, meio - 29.0, 58.0, 58.0], 14.0, c(d::rgb(0xe9e3da)), None)?;
                        t.foto(&m, rx + 12.0, meio - 29.0, 58.0, 14.0, cartao)?;
                        let dica = DICAS[(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |t| t.as_secs()) / 20) as usize % DICAS.len()];
                        let l = letra(13.5, 400).linhas(2);
                        let h = t.mede(dica, l, 278.0)?.1;
                        t.texto("Recado do Devito", rx + 82.0, meio - h / 2.0, 278.0, letra(12.0, 400), c(FR))?;
                        t.texto(dica, rx + 82.0, meio + 9.0, 278.0, l, c(TX))?;
                    }
                }
                if esq > 0.0 {
                    let (e, ex) = (|k: Cor| com(k, esq), x - 591.0);
                    let rosto = t.imagem("rosto", ROSTO, 92)?;
                    t.caixa([ex + 12.0, 14.0, 46.0, 46.0], 16.0, e(ac), None)?;
                    t.caixa([ex + 14.0, 16.0, 42.0, 42.0], 14.0, e(d::rgb(0xe9e3da)), None)?;
                    t.foto(&rosto, ex + 14.0, 16.0, 42.0, 14.0, esq)?;
                    t.caixa([ex + 69.0, 0.0, 1.0, 765.0], 0.0, e(LN), None)?;
                    t.texto("devito", ex + 88.0, 33.0, 150.0, letra(21.0, 700), e(TX))?;
                }
                Ok(())
            })();
            unsafe { t.rt.PopAxisAlignedClip(); }
            r
        }, luz.is_some() && !anda, |_, _| {},
            |px, passo| if let Some(l) = luz { por_luz(px, passo, [x, w, a, r], s, l, ac) })
    }
    /// A luz anda pelo lado esquerdo, por baixo e sobe pelo direito, sempre no mesmo passo.
    fn luz(&self, w: f32, a: f32) -> (f32, f32, f32) {
        let t = (self.nasceu.elapsed().as_secs_f32() / 6.0).fract();
        let p = t * (w + 2.0 * a);
        let f = (t * 8.0).min((1.0 - t) * 8.0).min(1.0);
        if p < a { (-w / 2.0, p, f) } else if p < a + w { (p - a - w / 2.0, a, f) } else { (w / 2.0, a - (p - a - w), f) }
    }

    /// So a luz andou: o resto do desenho e o mesmo.
    fn so_a_luz(&mut self) -> windows::core::Result<()> {
        let ([w, a, r], s, ac) = (self.caixa(), self.s, self.tema.cor);
        let (l, x) = (self.luz(w, a), ((w / 2.0 + LADO) * s).ceil() / s);
        if !self.tela.ilumina(|px, passo| por_luz(px, passo, [x, w, a, r], s, l, ac))? { self.sujo = true; }
        Ok(())
    }

    fn ver_clima(&mut self) {
        if !self.tema.clima || self.clima_em.is_some_and(|t| t.elapsed() < Duration::from_secs(600)) { return; }
        self.clima_em = Some(Instant::now());
        let app = self.app.clone();
        tauri::async_runtime::spawn(async move {
            let c = crate::dados::dados_ler(app.clone(), "cidade".into()).unwrap_or_default();
            let (Some(la), Some(lo)) = (c["lat"].as_f64(), c["lon"].as_f64()) else { return pedir(Pedido::Clima("–".into(), "Escolha a cidade em Hoje".into())) };
            match crate::info::clima(app.state(), la, lo).await {
                Ok(v) => pedir(Pedido::Clima(format!("{:.0}°", v["current"]["temperature_2m"].as_f64().unwrap_or(0.0)), format!("{} · {}", c["nome"].as_str().unwrap_or("").split(',').next().unwrap_or(""), tempo(v["current"]["weather_code"].as_i64().unwrap_or(0))))),
                Err(_) => pedir(Pedido::Clima("–".into(), "Sem clima agora".into())),
            }
        });
    }

    fn fazer(&mut self, p: Parte) {
        let app = self.app.clone();
        match p {
            Parte::Ocultar => janelas::esconder(&app),
            Parte::Rec => janelas::mandar(&app, "gravar", ""),
            Parte::Clima => janelas::abrir(&app, "aba", "hoje"),
            Parte::Pc => janelas::abrir(&app, "aba", "pc"),
            Parte::Atalho(k) => {
                let &(id, _, _, ev) = ATALHOS.iter().find(|i| i.0 == self.tema.atalhos[k]).unwrap();
                match ev {
                    "" => {
                        self.ir(Modo::Capsula, 0.0);
                        thread::spawn(move || {
                            let r = if id == "bloquear" { crate::sistema::pc_bloquear() } else { crate::extras::jogo_ligado(app.clone()).and_then(|l| { crate::extras::jogo(app.clone(), !l)?; janelas::notificar(app.clone(), "Devito".into(), if l { "Modo jogo desligado." } else { "Modo jogo ligado." }.into()) }) };
                            if let Err(e) = r { let _ = janelas::notificar(app, "Devito".into(), e); }
                        });
                    }
                    "gravar" if self.grava.is_some() => janelas::mandar(&app, "gravar", ""),
                    _ => janelas::abrir(&app, ev, id),
                }
            }
            Parte::Capsula => {
                self.cliques += 1;
                if self.cliques >= 3 { self.cliques = 0; self.clique = None; janelas::esconder(&app); } else { self.clique = Some(Instant::now() + Duration::from_millis(240)); }
            }
        }
    }

    fn mensagem(&mut self, m: u32, l: isize) {
        let (px, py) = (l as i16 as f32, (l >> 16) as i16 as f32);
        let p = self.em((px - self.tela.onde.1 as f32 / 2.0) / self.s, py / self.s);
        match m {
            WM_MOUSEMOVE => if p != self.sobre { self.sobre = p; self.sujo |= self.modo == Modo::Cartao; },
            WM_LBUTTONDOWN => {
                self.aperto = Some((janelas::cursor().y, p));
                unsafe { SetCapture(self.tela.h); }
                // A pagina comeca a nascer ja no aperto do botao: quando a caixa termina de crescer, ela esta quase pronta.
                if p.is_some_and(|p| !matches!(p, Parte::Ocultar | Parte::Rec)) { janelas::aquecer(&self.app); }
            }
            WM_LBUTTONUP => {
                unsafe { let _ = ReleaseCapture(); }
                let Some((y, q)) = self.aperto.take() else { return };
                if y - janelas::cursor().y > (8.0 * self.s) as i32 { return janelas::esconder(&self.app); }
                if p == q { if let Some(p) = p { self.fazer(p); } }
            }
            WM_DISPLAYCHANGE => self.monitor(),
            _ => {}
        }
    }
    /// O mouse passa por baixo da ilha, menos em cima da caixa.
    fn mouse(&mut self) {
        let (c, b) = (janelas::cursor(), self.caixa());
        let (x, y) = ((c.x as f32 - (self.mon.left + self.mon.right) as f32 / 2.0) / self.s, (c.y - self.mon.top) as f32 / self.s);
        let dentro = self.visivel && !self.coberta && self.fora.para == 0.0 && y >= 0.0 && y < b[1] + 2.0 && x.abs() < b[0] / 2.0;
        if dentro == self.furada {
            self.furada = !dentro;
            unsafe { let e = GetWindowLongW(self.tela.h, GWL_EXSTYLE); SetWindowLongW(self.tela.h, GWL_EXSTYLE, if self.furada { e | WS_EX_TRANSPARENT.0 as i32 } else { e & !(WS_EX_TRANSPARENT.0 as i32) }); }
        }
        if dentro == self.dentro { return; }
        self.dentro = dentro;
        if dentro { self.sai = None; if self.modo == Modo::Capsula && !self.espera_sair { self.entra = Some(Instant::now() + Duration::from_millis(150)); } }
        else { self.espera_sair = false; self.entra = None; if self.sobre.take().is_some() { self.sujo = true; } if self.modo == Modo::Cartao { self.sai = Some(Instant::now() + Duration::from_millis(400)); } }
    }
    fn relogios(&mut self) {
        let ja = |t: &mut Option<Instant>| if t.is_some_and(|t| Instant::now() >= t) { *t = None; true } else { false };
        if ja(&mut self.entra) && self.modo == Modo::Capsula && self.aperto.is_none() { self.ir(Modo::Cartao, 0.0); }
        if ja(&mut self.sai) && self.modo == Modo::Cartao { self.ir(Modo::Capsula, 0.0); }
        if ja(&mut self.clique) { let um = self.cliques == 1; self.cliques = 0; if um { janelas::abrir(&self.app, "ilha", "painel"); } }
        if self.modo == Modo::Painel && !self.coberta && self.desde.elapsed() > Duration::from_secs(20) { self.fechar(); janelas::falhou(&self.app); }
        // Relogio, segundos da gravacao e dica: so repinta quando o texto muda.
        if self.visivel && self.modo != Modo::Painel { let t: String = self.capsula().into_iter().map(|i| i.0).collect(); if t != self.texto { self.texto = t; self.sujo = true; } }
    }
    fn tela_cheia(&mut self) {
        let agora = janelas::tela_cheia();
        if agora == self.cheia { return; }
        self.cheia = agora;
        if agora && self.modo != Modo::Painel { self.some(); } else { self.aparece(); }
    }
    fn quadro(&mut self) {
        if self.visivel && self.fora.para == 1.0 && !self.fora.anda() { self.some(); }
        if self.visivel && self.coberta && !self.alfa.anda() { self.some(); }
        if !self.visivel { return; }
        let anda = self.anima();
        // Sem o ultimo quadro, a animacao pararia um passo antes do fim.
        if !(anda || self.sujo) { return; }
        self.sujo = anda;
        // Ela encolheu por baixo da pagina; terminada a saida, volta para cima de tudo.
        if !anda && std::mem::take(&mut self.erguer) { self.aparece(); }
        if let Err(e) = self.pintar() { eprintln!("ilha: {e}"); }
    }
}

/// `cx`: meio, largura, altura e raio da caixa. `l`: onde esta a luz e a forca dela.
fn por_luz(px: &mut [u32], passo: usize, cx: [f32; 4], s: f32, l: (f32, f32, f32), c: Cor) {
    d::borda_de_luz(px, passo, [(cx[0] - cx[1] / 2.0) * s, cx[1] * s, cx[2] * s], cx[3] * s, 1.5 * s, ((cx[0] + l.0) * s, l.1 * s), 120.0 * s, com(c, l.2));
}

pub fn iniciar(app: AppHandle) {
    let a = app.clone();
    app.listen_any("tema", move |e| if let Ok(v) = serde_json::from_str(e.payload()) { pedir(Pedido::Tema(v)) });
    let (tx, rx) = channel();
    let (ok, pronto) = channel();
    thread::spawn(move || {
        let _ = CANAL.set((Mutex::new(tx), unsafe { GetCurrentThreadId() }));
        // O navegador nasce enquanto a caixa cresce: a animacao nao pode esperar a vez dela.
        unsafe { let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED); let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST); }
        let r = preparar(&a);
        let _ = ok.send(());
        match r { Ok((i, r)) => laco(i, r, rx), Err(e) => eprintln!("não foi possível desenhar a ilha: {e}") }
    });
    let _ = pronto.recv();
}
fn preparar(app: &AppHandle) -> windows::core::Result<(Ilha, Roda)> {
    let h = d::janela(w!("DevitoIlha"), "Devito", Some(recebe), WS_EX_NOACTIVATE | WS_EX_TRANSPARENT)?;
    let r = d::janela(w!("DevitoRoda"), "Devito - Menu", Some(recebe), WINDOW_EX_STYLE(0))?;
    let tema = Tema::de(&crate::dados::dados_ler(app.clone(), "tema".into()).unwrap_or_default());
    let cor = tema.cor;
    let mut i = Ilha::nova(app.clone(), Tela::nova(h)?, tema);
    i.aparece();
    Ok((i, Roda::nova(app.clone(), Tela::nova(r)?, cor)))
}

fn laco(mut i: Ilha, mut r: Roda, rx: Receiver<Pedido>) {
    let (mut mouse, mut cheia, mut luz) = (Instant::now(), Instant::now(), Instant::now());
    #[cfg(debug_assertions)]
    let (mut ult, mut n, mut soma, mut pior, mut pinta) = (Instant::now(), 0u32, 0.0f32, 0.0f32, 0.0f32);
    loop {
        let anda = i.anima() || r.anima();
        let brilha = i.tema.luz && i.visivel && !i.coberta;
        // Parada, acorda 10 vezes por segundo so para olhar o mouse; perto do topo, 20.
        let espera = if anda { 0 } else if brilha { 40 } else if i.modo == Modo::Cartao || janelas::cursor().y < i.mon.top + 300 { 50 } else { 100 };
        unsafe {
            MsgWaitForMultipleObjectsEx(None, espera, QS_ALLINPUT, MWMO_INPUTAVAILABLE);
            let mut m = MSG::default();
            while PeekMessageW(&mut m, None, 0, 0, PM_REMOVE).as_bool() { let _ = TranslateMessage(&m); DispatchMessageW(&m); }
        }
        while let Some((h, m, wp, l)) = FILA.with(|f| f.borrow_mut().pop_front()) { if h == i.tela.h.0 as isize { i.mensagem(m, l) } else { r.mensagem(m, wp, l) } }
        while let Ok(p) = rx.try_recv() {
            match p {
                Pedido::Abrir => i.abrir(), Pedido::Fechar => i.fechar(), Pedido::Coberta => i.cobrir(), Pedido::Visivel => { if i.modo == Modo::Cartao { i.ir(Modo::Capsula, 0.0); } i.aparece() }
                Pedido::Tema(v) => { i.tema = Tema::de(&v); r.cor = i.tema.cor; i.sujo = true; }
                Pedido::Grava(s) => { i.grava = s.then(Instant::now); i.sujo = true; }
                Pedido::Pc(c, m) => i.pc = (c, m),
                Pedido::Clima(a, b) => { if a == "–" { i.clima_em = None; } i.clima = (a, b); i.sujo = true; }
                Pedido::RodaAbre(a) => r.abrir(*a), Pedido::RodaSolta(q) => r.soltar(q), Pedido::Icones(m) => r.icones(m), Pedido::Volume(v) => r.volume(v),
            }
        }
        if mouse.elapsed() >= Duration::from_millis(45) { mouse = Instant::now(); i.mouse(); }
        if cheia.elapsed() >= Duration::from_millis(500) { cheia = Instant::now(); i.tela_cheia(); }
        i.relogios();
        if brilha && luz.elapsed() >= Duration::from_millis(40) { luz = Instant::now(); if !i.sujo && !i.anima() { if let Err(e) = i.so_a_luz() { eprintln!("luz: {e}"); } } }
        #[cfg(debug_assertions)]
        let q0 = Instant::now();
        i.quadro();
        r.quadro();
        #[cfg(debug_assertions)]
        if anda { pinta += q0.elapsed().as_secs_f32() * 1000.0; }
        if anda { unsafe { let _ = DwmFlush(); } }
        // Nos testes, conta os quadros de cada animacao e o maior intervalo entre dois.
        #[cfg(debug_assertions)]
        if anda { let q = ult.elapsed().as_secs_f32() * 1000.0; if q < 60.0 { n += 1; soma += q; pior = pior.max(q); } ult = Instant::now(); }
        else if n > 0 { eprintln!("animacao: {n} quadros, media {:.1} ms, pior {pior:.1} ms, desenho {:.1} ms", soma / n as f32, pinta / n as f32); (n, soma, pior, pinta) = (0, 0.0, 0.0, 0.0); }
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// A pagina e a ilha usam a mesma lista de atalhos; cada um precisa de desenho e de quem o receba.
    #[test]
    fn atalhos_iguais_aos_da_pagina() {
        let js = include_str!("../../ui/ilha.js");
        for (id, nome, ic, ev) in ATALHOS {
            assert!(js.contains(&format!("{id}: [\"{nome}\", \"{ic}\"")), "{id}");
            assert!(d::achar_icone(ICONES, ic).is_some(), "{ic}");
            // Escutar o mesmo recado em dois lugares faria tudo duas vezes: parar uma gravacao ja comecava outra.
            let n: usize = std::fs::read_dir("../ui").unwrap().map(|f| std::fs::read_to_string(f.unwrap().path()).unwrap_or_default().matches(&format!("listen(\"{ev}\"")).count()).sum();
            assert!(ev.is_empty() || n == 1, "{ev}: {n}");
        }
        let lista = js.split_once("const ATALHOS = {").unwrap().1.split_once("};").unwrap().0;
        assert_eq!(lista.matches(": [").count(), ATALHOS.len());
        for t in DICAS { assert!(js.contains(&t.replace('\\', "\\\\")), "{t}"); }
    }
    #[test]
    fn tema_da_pessoa_vale() {
        let t = Tema::de(&serde_json::json!({ "cor": "#ff0000", "atalhos": ["pc", "sumiu", "assistente", "hoje"], "widgets": { "pc": false } }));
        assert_eq!((t.cor, t.atalhos, t.clima, t.pc, t.luz), ([1.0, 0.0, 0.0, 1.0], vec!["pc".to_string(), "hoje".into()], true, false, false));
        assert_eq!(Tema::de(&Value::Null).atalhos.len(), 8);
        assert_eq!((tempo(0), tempo(3), tempo(61), tempo(85), tempo(95)), ("Céu limpo", "Nuvens", "Chuva", "Neve", "Tempestade"));
    }
}
