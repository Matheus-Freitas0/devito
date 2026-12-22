//! A roda do Alt+Q em Rust puro. "Segurando": Alt+Q apertado, soltar escolhe. "Preso": foi um toque, a roda fica ate um clique.
//! O desenho e o mesmo da tela de personalizar (roda.js); os icones vem de la.
use crate::{desenho::{self as d, com, curva, letra, mistura, sobre, Cor, Tela, CX, CX2, FR, FUNDO, LN, TX}, ilha::{hora, pedir, Anda, Pedido, ROSTO}, janelas, menu, programas};
use std::{collections::HashMap, f32::consts::PI, sync::atomic::{AtomicBool, Ordering::Relaxed}, thread, time::{Duration, Instant}};
use tauri::AppHandle;
use windows::Win32::{Foundation::{HWND, POINT}, Graphics::Direct2D::ID2D1Bitmap, UI::{Input::KeyboardAndMouse::*, WindowsAndMessaging::*}};

const DESENHOS: &str = include_str!("../../ui/roda.js");
const CXR: f32 = 330.0;
const MORTO: f32 = 58.0;
const FORA: f32 = 184.0;
const DENTRO: f32 = 76.0;
const MEIO: f32 = 132.0;
pub static ABERTA: AtomicBool = AtomicBool::new(false);

pub struct Abrir { pub lugar: &'static str, pub lados: [Vec<menu::Item>; 2], pub abertas: Vec<programas::Aberta>, pub acima: bool, /** Canto da janela, em pixels reais, e escala do monitor. */ pub pos: POINT, pub s: f32, /** Bordas da tela, em pixels da roda. */ pub limites: [f32; 2] }
#[derive(PartialEq, Clone, Copy)]
enum Estado { Fechado, Segurando, Preso }

pub struct Roda {
    app: AppHandle, tela: Tela, pub cor: Cor, a: Option<Abrir>, estado: Estado, lado: usize, virou: Instant, cartoes: Vec<(String, f32, f32)>, sel: Option<String>, forca: Vec<f32>, quando: Instant,
    volume: Option<u32>, abre: Anda, vira: Anda, some: Anda, escolha: Option<Option<String>>, imagens: HashMap<String, ID2D1Bitmap>, hora: String, sujo: bool,
}
/// Poe a roda na frente. Num toque muito rapido o Windows recusa, porque a ultima tecla ja foi para outro programa;
/// uma entrada vazia, que nao mexe em nada, devolve a vez ao Devito.
fn frente(h: HWND) {
    unsafe {
        if SetForegroundWindow(h).as_bool() && GetForegroundWindow() == h { return; }
        SendInput(&[INPUT { r#type: INPUT_MOUSE, ..Default::default() }], size_of::<INPUT>() as i32);
        let _ = SetForegroundWindow(h);
    }
}
fn angulo(k: usize, n: usize) -> f32 { -PI / 2.0 + k as f32 * 2.0 * PI / n as f32 }
fn na_direcao(x: f32, y: f32, n: usize) -> usize { ((y.atan2(x) + PI / 2.0 + 2.0 * PI) / (2.0 * PI / n as f32)).round() as usize % n }
/// A fatia `k` de `n`, em volta do ponto (0, 0).
fn fatia(k: usize, n: usize) -> String {
    let (m, a) = ((PI / n as f32).min(PI * 0.999), angulo(k, n));
    let (f, i, l) = if n > 1 { (2.5 / FORA, 2.5 / DENTRO, (m * 2.0 > PI) as u8) } else { (0.0, 0.0, 1) };
    let p = |r: f32, g: f32| format!("{:.2} {:.2}", g.cos() * r, g.sin() * r);
    format!("M{}A{FORA} {FORA} 0 {l} 1 {}L{}A{DENTRO} {DENTRO} 0 {l} 0 {}Z", p(FORA, a - m + f), p(FORA, a + m - f), p(DENTRO, a + m - i), p(DENTRO, a - m + i))
}

impl Roda {
    pub fn nova(app: AppHandle, tela: Tela, cor: Cor) -> Self {
        let z = Anda::parado(1.0);
        Self { app, tela, cor, a: None, estado: Estado::Fechado, lado: 0, virou: Instant::now(), cartoes: vec![], sel: None, forca: vec![], quando: Instant::now(), volume: None, abre: z, vira: z, some: Anda::parado(0.0), escolha: None, imagens: HashMap::new(), hora: String::new(), sujo: false }
    }
    fn cy(&self) -> f32 { if self.a.as_ref().is_some_and(|a| a.acima) { 400.0 } else { 200.0 } }
    fn itens(&self) -> &[menu::Item] { self.a.as_ref().map_or(&[], |a| &a.lados[self.lado]) }
    pub fn anima(&self) -> bool { self.a.is_some() && ([&self.abre, &self.vira, &self.some].iter().any(|a| a.anda()) || self.forca.iter().enumerate().any(|(k, f)| (f - self.alvo(k)).abs() > 0.01)) }
    fn alvo(&self, k: usize) -> f32 { (self.sel.is_some() && self.itens().get(k).map(|i| &i.id) == self.sel.as_ref()) as u8 as f32 }

    pub fn abrir(&mut self, a: Abrir) {
        // So as janelas que cabem na parte visivel da tela.
        let (e, f) = ((a.limites[0] + 8.0).max(10.0), (a.limites[1] - 8.0).min(650.0));
        let n = a.abertas.len().min((((f - e + 8.0) / 156.0).floor()).max(0.0) as usize);
        let larg = n as f32 * 156.0 - 8.0;
        let (x0, y0) = ((CXR - larg / 2.0).min(f - larg).max(e), if a.acima { 58.0 } else { 412.0 });
        self.cartoes = a.abertas[..n].iter().enumerate().map(|(k, j)| (format!("janela:{}", j.id), (x0 + k as f32 * 156.0).round(), y0)).collect();
        (self.estado, self.lado, self.sel, self.volume, self.escolha, self.hora, self.sujo) = (Estado::Segurando, 0, None, None, None, hora(), true);
        self.forca = vec![0.0; a.lados[0].len()];
        self.imagens.clear();
        self.abre = Anda::parado(0.0); self.abre.vai(1.0, 0.13, 0.0);
        (self.vira, self.some, self.quando) = (Anda::parado(1.0), Anda::parado(0.0), Instant::now());
        let ids: Vec<String> = self.cartoes.iter().map(|c| c.0.clone()).chain(a.lados.iter().flatten().map(|i| i.id.clone()).filter(|i| i.starts_with("prog:"))).collect();
        let previas: Vec<(isize, [i32; 4])> = a.abertas[..n].iter().zip(&self.cartoes).filter(|(j, _)| !j.minimizada).map(|(j, c)| (j.id, [c.1 + 8.0, c.2 + 29.0, 132.0, 91.0].map(|v| (v * a.s).round() as i32))).collect();
        self.a = Some(a);
        ABERTA.store(true, Relaxed);
        let h = self.tela.h;
        if let Err(e) = self.pintar() { eprintln!("roda: {e}"); }
        unsafe { let _ = ShowWindow(h, SW_SHOWNOACTIVATE); let _ = SetWindowPos(h, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE); }
        frente(h);
        programas::previas(h, &previas);
        // O que demora vem depois, para a roda abrir na hora.
        let app = self.app.clone();
        thread::spawn(move || { pedir(Pedido::Volume(programas::volume(0).ok())); if !ids.is_empty() { pedir(Pedido::Icones(menu::icones(app, ids))); } });
    }
    pub fn icones(&mut self, m: HashMap<String, Vec<u8>>) { if self.a.is_none() { return; } for (k, v) in m { if let Ok(b) = self.tela.imagem_crua(&v, 48) { self.imagens.insert(k, b); } } self.sujo = true; }
    pub fn volume(&mut self, v: Option<u32>) { self.volume = v; self.sujo = true; }

    /// Segurando, a direcao vale a qualquer distancia; preso, so em cima da roda, para um clique fora fechar.
    fn em(&self, x: f32, y: f32) -> Option<String> {
        if let Some(c) = self.cartoes.iter().find(|c| x >= c.1 && x <= c.1 + 148.0 && y >= c.2 && y <= c.2 + 128.0) { return Some(c.0.clone()); }
        let (dx, dy, n) = (x - CXR, y - self.cy(), self.itens().len());
        let q = dx.hypot(dy);
        if q < MORTO || n == 0 || (self.estado == Estado::Preso && q > FORA + 14.0) { return None; }
        Some(self.itens()[na_direcao(dx, dy, n)].id.clone())
    }
    fn mouse(&self) -> (f32, f32) { let (c, a) = (janelas::cursor(), self.a.as_ref().unwrap()); ((c.x - a.pos.x) as f32 / a.s, (c.y - a.pos.y) as f32 / a.s) }
    fn marcar(&mut self, id: Option<String>) { if id != self.sel { self.sel = id; self.sujo = true; } }
    fn virar(&mut self) {
        if self.a.as_ref().is_none_or(|a| a.lados[1].is_empty()) || self.virou.elapsed() < Duration::from_millis(220) { return; }
        (self.virou, self.lado, self.sel) = (Instant::now(), 1 - self.lado, None);
        self.forca = vec![0.0; self.itens().len()];
        self.vira = Anda::parado(0.0); self.vira.vai(1.0, 0.2, 0.0);
        let (x, y) = self.mouse(); let s = self.em(x, y); self.marcar(s); self.sujo = true;
    }
    pub fn soltar(&mut self, rapido: bool) {
        if self.estado != Estado::Segurando { return; }
        let (x, y) = self.mouse(); let s = self.em(x, y); self.marcar(s);
        if self.sel.is_none() && rapido { self.estado = Estado::Preso; self.sujo = true; return; }
        self.termina(self.sel.clone());
    }
    pub fn termina(&mut self, id: Option<String>) {
        if self.estado == Estado::Fechado { return; }
        self.estado = Estado::Fechado; self.escolha = Some(id); self.sujo = true;
        self.some.vai(1.0, 0.07, 0.0);
        programas::limpar_previas();
    }
    fn acabou(&mut self) {
        let Some(id) = self.escolha.take() else { return };
        let na_frente = unsafe { GetForegroundWindow() } == self.tela.h;
        unsafe { let _ = ShowWindow(self.tela.h, SW_HIDE); }
        self.a = None; self.imagens.clear(); self.cartoes.clear(); self.tela.solta();
        ABERTA.store(false, Relaxed);
        let app = self.app.clone();
        thread::spawn(move || menu::executar(app, id, na_frente));
    }
    pub fn mensagem(&mut self, m: u32, wp: usize, l: isize) {
        if self.estado == Estado::Fechado { return; }
        let (x, y) = self.mouse();
        match m {
            WM_MOUSEMOVE => { let s = self.em(x, y); self.marcar(s) }
            WM_LBUTTONUP => { let s = self.em(x, y); self.termina(s) }
            WM_RBUTTONUP => self.termina(None),
            // Rodinha: no centro muda o volume, sobre as opcoes vira a roda.
            WM_MOUSEWHEEL => if (x - CXR).hypot(y - self.cy()) >= MORTO { self.virar() } else {
                let passo = if (wp >> 16) as i16 > 0 { 4 } else { -4 };
                thread::spawn(move || pedir(Pedido::Volume(programas::volume(passo).ok())));
            },
            WM_ACTIVATE => if wp & 0xffff == WA_INACTIVE as usize && self.abre.v() > 0.0 { self.termina(None) },
            WM_KEYDOWN | WM_SYSKEYDOWN => {
                let ids: Vec<String> = self.itens().iter().map(|i| i.id.clone()).collect();
                let k = ids.iter().position(|i| Some(i) == self.sel.as_ref());
                match VIRTUAL_KEY(wp as u16) {
                    VK_ESCAPE => self.termina(None),
                    VK_TAB if m == WM_KEYDOWN => self.virar(),
                    VK_RETURN if self.sel.is_some() => self.termina(self.sel.clone()),
                    VK_RIGHT if !ids.is_empty() => self.marcar(Some(ids[k.map_or(0, |k| (k + 1) % ids.len())].clone())),
                    VK_LEFT if !ids.is_empty() => self.marcar(Some(ids[k.map_or(ids.len(), |k| if k == 0 { ids.len() } else { k }) - 1].clone())),
                    t if (0x31..=0x39).contains(&t.0) && l & (1 << 30) == 0 => if let Some(i) = ids.get(t.0 as usize - 0x31) { self.termina(Some(i.clone())) },
                    _ => {}
                }
            }
            _ => {}
        }
    }
    pub fn quadro(&mut self) {
        if self.a.is_none() { return; }
        if self.escolha.is_some() && !self.some.anda() { return self.acabou(); }
        let h = hora(); if h != self.hora { self.hora = h; self.sujo = true; }
        let (anda, dt) = (self.anima(), self.quando.elapsed().as_secs_f32().min(0.05));
        self.quando = Instant::now();
        if !(anda || self.sujo) { return; }
        for k in 0..self.forca.len() { let a = self.alvo(k); let f = &mut self.forca[k]; *f += (a - *f) * (1.0 - (-dt / 0.035).exp()); if (a - *f).abs() <= 0.01 { *f = a; } }
        self.sujo = anda;
        if let Err(e) = self.pintar() { eprintln!("roda: {e}"); }
    }

    fn pintar(&mut self) -> windows::core::Result<()> {
        let cy = self.cy();
        let Self { tela, a: Some(a), cor, lado, cartoes, sel, forca, volume, abre, vira, some, imagens, hora, estado, .. } = self else { return Ok(()) };
        let (s, ac, volume, itens, n) = (a.s, *cor, *volume, &a.lados[*lado], a.lados[*lado].len());
        let ab = curva(abre.v(), [0.2, 0.9, 0.3, 1.0]);
        let (z, giro) = (0.8 + 0.2 * ab, vira.v());
        let (alfa, larg) = (ab.min(1.0) * (0.3 + 0.7 * giro), (0.17 + 0.83 * giro) * z);
        let (w, h) = ((menu::TAMANHO.0 as f32 * s) as i32, (menu::TAMANHO.1 as f32 * s) as i32);
        let caixas: Vec<(f32, f32)> = cartoes.iter().map(|c| (c.1, c.2)).collect();
        tela.pinta(a.pos, w, h, 1.0 - some.v(), [0, 0, h], |t| {
            // A roda e desenhada em volta de (0, 0), para crescer e virar a partir do meio.
            unsafe { t.rt.SetTransform(&windows_numerics::Matrix3x2 { M11: s * larg, M12: 0.0, M21: 0.0, M22: s * z, M31: CXR * s, M32: cy * s }); }
            let c = |k: Cor| com(k, alfa);
            for k in 0..n {
                let (f, g) = (forca[k], angulo(k, n));
                let (dx, dy) = (g.cos() * 8.0 * f, g.sin() * 8.0 * f);
                let m = unsafe { let mut m = windows_numerics::Matrix3x2::identity(); t.rt.GetTransform(&mut m); m };
                unsafe { t.rt.SetTransform(&(windows_numerics::Matrix3x2::translation(dx, dy) * m)); }
                let p = t.forma(&fatia(k, n))?;
                unsafe { t.rt.FillGeometry(&p, &t.pincel(c(mistura(CX, ac, f)))?, None); t.rt.DrawGeometry(&p, &t.pincel(c(mistura(LN, ac, f)))?, 1.0, None); }
                let (x, y, tx) = (g.cos() * MEIO, g.sin() * MEIO, c(mistura(TX, sobre(ac), f)));
                let l = letra(11.5, if f > 0.5 { 600 } else { 400 }).meio().linhas(2);
                let th = t.mede(&itens[k].nome, l, 88.0)?.1;
                let topo = y - (29.0 + th) / 2.0;
                figura(t, &itens[k].id, &itens[k].nome, imagens, x, topo + 12.0, 24.0, tx, alfa)?;
                t.texto(&itens[k].nome, x - 44.0, topo + 29.0 + th / 2.0, 88.0, l, tx)?;
                unsafe { t.rt.SetTransform(&m); }
            }
            t.disco(0.0, 0.0, 64.0, c(FUNDO))?;
            t.anel(0.0, 0.0, 60.5, 3.0, c(LN))?;
            if let Some(v) = volume.filter(|v| *v > 0) {
                if v >= 100 { t.anel(0.0, 0.0, 60.5, 3.0, c(ac))?; } else {
                    let g = -PI / 2.0 + v as f32 / 100.0 * 2.0 * PI;
                    let p = t.forma(&format!("M0 -60.5A60.5 60.5 0 {} 1 {:.2} {:.2}", (v > 50) as u8, g.cos() * 60.5, g.sin() * 60.5))?;
                    unsafe { t.rt.DrawGeometry(&p, &t.pincel(c(ac))?, 3.0, None); }
                }
            }
            if let Some(id) = sel.as_ref() {
                let nome = itens.iter().find(|i| i.id == *id).map_or("Ir para a janela", |i| i.nome.as_str());
                t.texto(nome, -48.0, 0.0, 96.0, letra(14.0, 700).meio().linhas(3), c(TX))?;
            } else {
                let dois = !a.lados[1].is_empty();
                let sub = if *estado == Estado::Preso { "Clique para escolher" } else { match a.lugar { "pasta" => "Pasta", "navegador" => "Navegador", "mesa" => "Área de trabalho", _ => "Aplicativo" } };
                let y = if dois { -20.0 } else { -14.0 };
                t.texto(hora, -48.0, y, 96.0, letra(21.0, 700).meio(), c(TX))?;
                let th = t.mede(sub, letra(11.5, 400).meio().linhas(2), 84.0)?.1;
                t.texto(sub, -42.0, y + 15.0 + th / 2.0, 84.0, letra(11.5, 400).meio().linhas(2), c(FR))?;
                if let Some(v) = volume { t.texto(&format!("Volume {v}"), -48.0, y + 24.0 + th, 96.0, letra(11.0, 400).meio(), c(FR))?; }
                if dois { for k in 0..2 { t.disco(-5.5 + 11.0 * k as f32, y + 38.0 + th, 3.0, c(if k == *lado { ac } else { com(FR, 0.45) }))?; } }
            }
            t.transforma(s, 0.0, 0.0);
            let c = |k: Cor| com(k, ab.min(1.0));
            for ((id, x, y), j) in cartoes.iter().zip(&a.abertas) {
                let on = sel.as_ref() == Some(id);
                t.caixa([*x, *y, 148.0, 128.0], 14.0, c(if on { CX2 } else { CX }), Some(c(if on { ac } else { LN })))?;
                figura(t, id, &j.titulo, imagens, x + 18.0, y + 17.0, 16.0, c(TX), ab.min(1.0))?;
                t.texto(&j.titulo, x + 32.0, y + 17.0, 106.0, letra(11.5, 400), c(TX))?;
                if j.minimizada { figura(t, id, &j.titulo, imagens, x + 74.0, y + 63.0, 32.0, c(TX), ab.min(1.0))?; t.texto("Minimizada", x + 8.0, y + 94.0, 132.0, letra(11.5, 400).meio(), c(FR))?; }
            }
            Ok(())
        }, false, |px, passo| {
            // Sombra da roda: um disco borrado, 8 pixels abaixo. Fora dele nao ha conta a fazer.
            let (x0, y0, r) = (CXR * s, (cy + 8.0) * s, FORA * z * s);
            let lim = r + 18.0 * s;
            for y in ((y0 - lim).max(0.0) as usize)..(((y0 + lim) as usize).min(px.len() / passo)) {
                let dy = y as f32 - y0;
                let meia = (lim * lim - dy * dy).max(0.0).sqrt();
                for x in ((x0 - meia).max(0.0) as usize)..(((x0 + meia) as usize).min(w as usize)) {
                    let p = &mut px[y * passo + x];
                    if *p >> 24 == 255 { continue; }
                    let q = ((r - (x as f32 - x0).hypot(dy)) / (14.0 * s) + 0.5).clamp(0.0, 1.0);
                    *p = d::por_baixo(*p, q * q * (3.0 - 2.0 * q) * 0.38 * alfa);
                }
            }
            for (x, y) in &caixas { d::sombra(px, passo, w as usize, [x * s, (y + 8.0) * s, 148.0 * s, 128.0 * s], 14.0 * s, 16.0 * s, 0.34 * ab); }
        }, |_, _| {})
    }
}
/// O desenho do Devito, a imagem do proprio programa ou a primeira letra do nome.
fn figura(t: &mut Tela, id: &str, nome: &str, imagens: &HashMap<String, ID2D1Bitmap>, x: f32, y: f32, lado: f32, c: Cor, alfa: f32) -> windows::core::Result<()> {
    if id == "painel" { let b = t.imagem("rosto", ROSTO, 56)?; t.disco(x, y, 14.0, com(d::rgb(0xe9e3da), alfa))?; return t.foto(&b, x - 14.0, y - 14.0, 28.0, 14.0, alfa); }
    if let Some(b) = imagens.get(id) { return t.foto(b, x - lado / 2.0, y - lado / 2.0, lado, 0.0, alfa); }
    if let Some(svg) = d::achar_icone(DESENHOS, id) { return t.icone(svg, x, y, lado, c); }
    t.caixa([x - lado / 2.0, y - lado / 2.0, lado, lado], lado / 3.0, com(LN, alfa), None)?;
    let l = nome.trim().chars().next().unwrap_or('?').to_uppercase().to_string();
    t.texto(&l, x - lado / 2.0, y, lado, letra(lado * 0.54, 700).meio(), com(TX, alfa)).map(|_| ())
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn a_direcao_acha_a_fatia() {
        for n in 1..=8 { for k in 0..n { let a = angulo(k, n); assert_eq!(na_direcao(a.cos() * 100.0, a.sin() * 100.0, n), k, "{k} de {n}"); } }
    }
}
