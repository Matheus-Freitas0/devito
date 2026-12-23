//! Janela desenhada sem navegador. O Direct2D pinta numa imagem na memoria, sem placa de video, e o Windows recebe o resultado pronto.
use std::collections::HashMap;
use windows::{core::{w, Interface, Result, HSTRING, PCWSTR}, Win32::{
    Foundation::{COLORREF, HWND, POINT, RECT, SIZE},
    Graphics::{Direct2D::{Common::*, *}, DirectWrite::*, Dxgi::Common::DXGI_FORMAT_B8G8R8A8_UNORM, Gdi::*, Imaging::*},
    System::Com::{CoCreateInstance, CLSCTX_INPROC_SERVER}, UI::WindowsAndMessaging::*,
}};
use windows_numerics::{Matrix3x2, Vector2};

pub type Cor = [f32; 4];
/// As mesmas cores de base.css.
pub const FUNDO: Cor = rgb(0x0e0f12);
pub const CX: Cor = rgb(0x16171b);
pub const CX2: Cor = rgb(0x1f2126);
pub const LN: Cor = rgb(0x2a2c33);
pub const TX: Cor = rgb(0xf2f3f5);
pub const FR: Cor = rgb(0x9a9da7);
pub const AL: Cor = rgb(0xff7a6b);
pub const fn rgb(c: u32) -> Cor { [((c >> 16) & 255) as f32 / 255.0, ((c >> 8) & 255) as f32 / 255.0, (c & 255) as f32 / 255.0, 1.0] }
pub fn com(c: Cor, a: f32) -> Cor { [c[0], c[1], c[2], c[3] * a] }
pub fn mistura(a: Cor, b: Cor, t: f32) -> Cor { std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t) }
pub fn cor_de(t: &str) -> Option<Cor> { t.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok()).map(rgb) }
/// Texto escuro ou claro, o que se ler melhor sobre a cor. A mesma conta de comum.js.
pub fn sobre(c: Cor) -> Cor {
    let l = |v: f32| if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) };
    if 0.2126 * l(c[0]) + 0.7152 * l(c[1]) + 0.0722 * l(c[2]) > 0.3 { rgb(0x0c1a1c) } else { rgb(0xffffff) }
}

/// cubic-bezier, igual ao do CSS.
pub fn curva(t: f32, a: [f32; 4]) -> f32 {
    let f = |p: f32, q: f32, u: f32| 3.0 * (1.0 - u) * (1.0 - u) * u * p + 3.0 * (1.0 - u) * u * u * q + u * u * u;
    if t <= 0.0 { return 0.0; }
    if t >= 1.0 { return 1.0; }
    let (mut i, mut s) = (0.0f32, 1.0f32);
    for _ in 0..18 { let m = (i + s) / 2.0; if f(a[0], a[2], m) < t { i = m } else { s = m } }
    f(a[1], a[3], (i + s) / 2.0)
}
pub const SUAVE: [f32; 4] = [0.32, 0.72, 0.0, 1.0];

#[derive(Clone, Copy, PartialEq)]
pub enum Al { Esq, Meio }
/// Como um texto aparece: tamanho, peso, alinhamento e quantas linhas cabem.
#[derive(Clone, Copy)]
pub struct Letra { pub t: f32, pub p: i32, pub al: Al, pub linhas: u32 }
pub const fn letra(t: f32, p: i32) -> Letra { Letra { t, p, al: Al::Esq, linhas: 1 } }
impl Letra { pub const fn meio(self) -> Self { Letra { al: Al::Meio, ..self } } pub const fn linhas(self, linhas: u32) -> Self { Letra { linhas, ..self } } }

pub struct Tela {
    pub h: HWND, dc: HDC, bmp: HBITMAP, px: *mut u32, w: i32, a: i32, velho: HGDIOBJ,
    /// Onde se pinta: `tela`, ou uma imagem a parte enquanto `guardada` trabalha.
    pub rt: ID2D1RenderTarget, tela: ID2D1DCRenderTarget, fab: ID2D1Factory, dw: IDWriteFactory, wic: IWICImagingFactory,
    traco: ID2D1StrokeStyle, letras: HashMap<(u32, i32, bool, bool), IDWriteTextFormat>, icones: HashMap<String, Vec<ID2D1Geometry>>, imagens: HashMap<String, ID2D1Bitmap>, textos: HashMap<(String, [u32; 5]), (IDWriteTextLayout, f32, f32)>, fonte: PCWSTR,
    /// O ultimo desenho pronto e onde ele esta, para a luz da borda nao refazer tudo.
    pronto: Vec<u32>, pub onde: (POINT, i32, i32),
    /// Linha onde comeca a faixa que esta sendo pintada.
    topo: f32,
}

impl Tela {
    /// A janela ja existe e tem WS_EX_LAYERED. Esta thread precisa ter o COM iniciado.
    pub fn nova(h: HWND) -> Result<Self> {
        unsafe {
            let fab: ID2D1Factory = D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None)?;
            let tela = fab.CreateDCRenderTarget(&D2D1_RENDER_TARGET_PROPERTIES {
                r#type: D2D1_RENDER_TARGET_TYPE_SOFTWARE, dpiX: 96.0, dpiY: 96.0,
                pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, ..Default::default()
            })?;
            tela.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let dw: IDWriteFactory = DWriteCreateFactory(DWRITE_FACTORY_TYPE_SHARED)?;
            let traco = fab.CreateStrokeStyle(&D2D1_STROKE_STYLE_PROPERTIES { startCap: D2D1_CAP_STYLE_ROUND, endCap: D2D1_CAP_STYLE_ROUND, dashCap: D2D1_CAP_STYLE_ROUND, lineJoin: D2D1_LINE_JOIN_ROUND, miterLimit: 10.0, ..Default::default() }, None)?;
            let mut f = None;
            dw.GetSystemFontCollection(&mut f, false)?;
            let (mut i, mut tem) = (0, false.into());
            if let Some(f) = &f { let _ = f.FindFamilyName(w!("Segoe UI Variable Text"), &mut i, &mut tem); }
            Ok(Self {
                h, dc: CreateCompatibleDC(None), bmp: HBITMAP::default(), px: std::ptr::null_mut(), w: 0, a: 0, velho: HGDIOBJ::default(), rt: tela.cast()?, tela, fab, dw, traco,
                wic: CoCreateInstance(&CLSID_WICImagingFactory, None, CLSCTX_INPROC_SERVER)?,
                letras: HashMap::new(), icones: HashMap::new(), imagens: HashMap::new(), textos: HashMap::new(), pronto: vec![], onde: Default::default(), topo: 0.0, fonte: if tem.as_bool() { w!("Segoe UI Variable Text") } else { w!("Segoe UI") },
            })
        }
    }
    /// A imagem cresce quando precisa e volta a ser pequena depois: parada, a ilha quase nao ocupa memoria.
    fn cabe(&mut self, w: i32, a: i32) -> Result<()> {
        if w <= self.w && a <= self.a && (self.w * self.a <= 400_000 || w * a * 3 > self.w * self.a) { return Ok(()); }
        unsafe {
            self.solta();
            let i = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: 40, biWidth: w, biHeight: -a, biPlanes: 1, biBitCount: 32, ..Default::default() }, ..Default::default() };
            let mut p = std::ptr::null_mut();
            self.bmp = CreateDIBSection(Some(self.dc), &i, DIB_RGB_COLORS, &mut p, None, 0)?;
            self.velho = SelectObject(self.dc, self.bmp.into());
            (self.px, self.w, self.a) = (p as *mut u32, w, a);
        }
        Ok(())
    }
    pub fn solta(&mut self) {
        if self.bmp.is_invalid() { return; }
        self.pronto = vec![];
        unsafe { SelectObject(self.dc, self.velho); let _ = DeleteObject(self.bmp.into()); }
        (self.bmp, self.px, self.w, self.a) = (HBITMAP::default(), std::ptr::null_mut(), 0, 0);
    }
    /// Pinta `w` x `a` pixels reais e entrega ao Windows na posicao pedida. `sombra` recebe a imagem depois do desenho.
    /// `faixas`: pinta ate a primeira linha, repete a ultima pintada ate a segunda, pinta ate a terceira e o resto e vazio.
    /// Na caixa grande quase tudo e liso, e pintar isso a cada quadro travava a animacao.
    pub fn pinta(&mut self, pos: POINT, w: i32, a: i32, alfa: f32, [i, f, fim]: [i32; 3], desenha: impl Fn(&mut Self) -> Result<()>, guarda: bool, sombra: impl FnOnce(&mut [u32], usize), luz: impl FnOnce(&mut [u32], usize)) -> Result<()> {
        self.cabe(w, a)?;
        unsafe {
            // Cada faixa e entregue sozinha: o Direct2D copia no fim tudo o que recebeu, pintado ou nao.
            for (i, f) in if i < f { [(0, i), (f, fim)] } else { [(0, fim), (0, 0)] } {
                if f <= i { continue; }
                self.tela.BindDC(self.dc, &RECT { left: 0, top: i, right: w, bottom: f })?;
                self.topo = i as f32;
                self.rt.BeginDraw();
                self.rt.SetTransform(&Matrix3x2::identity());
                self.rt.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
                let r = desenha(self);
                self.rt.EndDraw(None, None)?;
                r?;
            }
            self.topo = 0.0;
            let _ = GdiFlush();
            let px = std::slice::from_raw_parts_mut(self.px, (self.w * a) as usize);
            let p = self.w as usize;
            if i < f { let l = (i as usize - 1) * p; for y in i as usize..f as usize { px.copy_within(l..l + w as usize, y * p); } }
            px[fim as usize * p..].fill(0);
            sombra(px, self.w as usize);
            self.pronto.clear();
            if guarda { self.pronto.extend_from_slice(px); }
            self.onde = (pos, w, a);
            luz(px, self.w as usize);
        }
        self.entrega(alfa)
    }
    /// Volta ao desenho guardado e poe so a luz por cima. Devolve falso se nao ha desenho guardado.
    pub fn ilumina(&mut self, luz: impl FnOnce(&mut [u32], usize)) -> Result<bool> {
        if self.pronto.is_empty() { return Ok(false); }
        let px = unsafe { std::slice::from_raw_parts_mut(self.px, self.pronto.len()) };
        px.copy_from_slice(&self.pronto);
        luz(px, self.w as usize);
        self.entrega(1.0).map(|_| true)
    }
    fn entrega(&self, alfa: f32) -> Result<()> {
        let (pos, w, a) = self.onde;
        unsafe {
            let m = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: (alfa.clamp(0.0, 1.0) * 255.0) as u8, AlphaFormat: AC_SRC_ALPHA as u8 };
            UpdateLayeredWindow(self.h, None, Some(&pos), Some(&SIZE { cx: w, cy: a }), Some(self.dc), Some(&POINT::default()), COLORREF(0), Some(&m), ULW_ALPHA)
        }
    }
    pub fn pincel(&self, c: Cor) -> Result<ID2D1SolidColorBrush> { unsafe { self.rt.CreateSolidColorBrush(&D2D1_COLOR_F { r: c[0], g: c[1], b: c[2], a: c[3] }, None) } }
    pub fn transforma(&self, s: f32, x: f32, y: f32) { unsafe { self.rt.SetTransform(&Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: x, M32: y - self.topo }) } }
    pub fn caixa(&self, r: [f32; 4], raio: f32, c: Cor, borda: Option<Cor>) -> Result<()> {
        let q = D2D1_ROUNDED_RECT { rect: ret(r), radiusX: raio, radiusY: raio };
        unsafe {
            self.rt.FillRoundedRectangle(&q, &self.pincel(c)?);
            if let Some(b) = borda {
                let q = D2D1_ROUNDED_RECT { rect: ret([r[0] + 0.5, r[1] + 0.5, r[2] - 1.0, r[3] - 1.0]), radiusX: raio - 0.5, radiusY: raio - 0.5 };
                self.rt.DrawRoundedRectangle(&q, &self.pincel(b)?, 1.0, None);
            }
        }
        Ok(())
    }
    pub fn disco(&self, x: f32, y: f32, r: f32, c: Cor) -> Result<()> { unsafe { self.rt.FillEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: r, radiusY: r }, &self.pincel(c)?); } Ok(()) }
    pub fn anel(&self, x: f32, y: f32, r: f32, e: f32, c: Cor) -> Result<()> { unsafe { self.rt.DrawEllipse(&D2D1_ELLIPSE { point: Vector2 { X: x, Y: y }, radiusX: r, radiusY: r }, &self.pincel(c)?, e, None); } Ok(()) }

    fn formato(&mut self, l: Letra) -> Result<IDWriteTextFormat> {
        let k = ((l.t * 10.0) as u32, l.p, l.al == Al::Meio, l.linhas > 1);
        if let Some(f) = self.letras.get(&k) { return Ok(f.clone()); }
        unsafe {
            let f = self.dw.CreateTextFormat(self.fonte, None, DWRITE_FONT_WEIGHT(l.p), DWRITE_FONT_STYLE_NORMAL, DWRITE_FONT_STRETCH_NORMAL, l.t, w!("pt-BR"))?;
            f.SetTextAlignment(if l.al == Al::Meio { DWRITE_TEXT_ALIGNMENT_CENTER } else { DWRITE_TEXT_ALIGNMENT_LEADING })?;
            f.SetWordWrapping(if l.linhas > 1 { DWRITE_WORD_WRAPPING_WRAP } else { DWRITE_WORD_WRAPPING_NO_WRAP })?;
            f.SetTrimming(&DWRITE_TRIMMING { granularity: DWRITE_TRIMMING_GRANULARITY_CHARACTER, ..Default::default() }, &self.dw.CreateEllipsisTrimmingSign(&f)?)?;
            self.letras.insert(k, f.clone());
            Ok(f)
        }
    }
    fn arranjo(&mut self, t: &str, l: Letra, larg: f32) -> Result<(IDWriteTextLayout, f32, f32)> {
        // O mesmo texto volta a cada quadro: montar de novo custava mais que todo o resto.
        let k = (t.to_string(), [l.t.to_bits(), l.p as u32, (l.al == Al::Meio) as u32, l.linhas, larg.to_bits()]);
        if let Some(a) = self.textos.get(&k) { return Ok(a.clone()); }
        if self.textos.len() > 80 { self.textos.clear(); }
        let f = self.formato(l)?;
        let u: Vec<u16> = t.encode_utf16().collect();
        unsafe {
            let a = self.dw.CreateTextLayout(&u, &f, larg, 4000.0)?;
            let mut m = DWRITE_TEXT_METRICS::default();
            a.GetMetrics(&mut m)?;
            if l.linhas > 1 && m.lineCount > l.linhas { let h = m.height / m.lineCount as f32 * l.linhas as f32; a.SetMaxHeight(h + 0.5)?; m.height = h; }
            let r = (a, m.widthIncludingTrailingWhitespace, m.height);
            self.textos.insert(k, r.clone());
            Ok(r)
        }
    }
    /// Largura e altura que o texto vai ocupar.
    pub fn mede(&mut self, t: &str, l: Letra, larg: f32) -> Result<(f32, f32)> { self.arranjo(t, l, larg).map(|a| (a.1, a.2)) }
    /// Escreve com o meio da altura em `y`. Devolve a largura usada.
    pub fn texto(&mut self, t: &str, x: f32, y: f32, larg: f32, l: Letra, c: Cor) -> Result<f32> {
        let (a, w, h) = self.arranjo(t, l, larg)?;
        unsafe { self.rt.DrawTextLayout(Vector2 { X: x, Y: y - h / 2.0 }, &a, &self.pincel(c)?, D2D1_DRAW_TEXT_OPTIONS_CLIP); }
        Ok(w)
    }

    /// Icone de linhas de 24 x 24, com o meio em (x, y). `svg` sao as formas do proprio Devito.
    pub fn icone(&mut self, svg: &str, x: f32, y: f32, lado: f32, c: Cor) -> Result<()> {
        if !self.icones.contains_key(svg) { let g = formas(&self.fab, svg)?; self.icones.insert(svg.into(), g); }
        unsafe {
            let mut antes = Matrix3x2::identity();
            self.rt.GetTransform(&mut antes);
            let s = lado / 24.0;
            self.rt.SetTransform(&(Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: x - lado / 2.0, M32: y - lado / 2.0 } * antes));
            let p = self.pincel(c)?;
            for g in &self.icones[svg] { self.rt.DrawGeometry(g, &p, 1.8, &self.traco); }
            self.rt.SetTransform(&antes);
        }
        Ok(())
    }
    /// Um desenho grande que nao muda: pintado uma vez, entra pronto em cada quadro. `w` x `a` sao pixels reais.
    pub fn guardada(&mut self, nome: &str, w: f32, a: f32, desenha: impl FnOnce(&mut Self) -> Result<()>) -> Result<ID2D1Bitmap> {
        if let Some(b) = self.imagens.get(nome) { return Ok(b.clone()); }
        unsafe {
            let alvo = self.rt.CreateCompatibleRenderTarget(Some(&D2D_SIZE_F { width: w.ceil(), height: a.ceil() }), None, None, D2D1_COMPATIBLE_RENDER_TARGET_OPTIONS_NONE)?;
            alvo.SetTextAntialiasMode(D2D1_TEXT_ANTIALIAS_MODE_GRAYSCALE);
            let antes = (std::mem::replace(&mut self.rt, alvo.cast()?), std::mem::replace(&mut self.topo, 0.0));
            alvo.BeginDraw();
            alvo.Clear(Some(&D2D1_COLOR_F { r: 0.0, g: 0.0, b: 0.0, a: 0.0 }));
            let r = desenha(self);
            let f = alvo.EndDraw(None, None);
            (self.rt, self.topo) = antes;
            r?; f?;
            let b = alvo.GetBitmap()?;
            self.imagens.insert(nome.into(), b.clone());
            Ok(b)
        }
    }
    pub fn esquece(&mut self, nome: &str) { self.imagens.remove(nome); }
    /// A imagem guardada dentro de uma caixa de cantos redondos, com o canto dela em `x`, sem mudar de tamanho.
    pub fn caixa_com(&self, r: [f32; 4], raio: f32, b: &ID2D1Bitmap, x: f32, s: f32, alfa: f32) -> Result<()> {
        unsafe {
            let p = self.rt.CreateBitmapBrush(b, Some(&D2D1_BITMAP_BRUSH_PROPERTIES { interpolationMode: D2D1_BITMAP_INTERPOLATION_MODE_NEAREST_NEIGHBOR, ..Default::default() }), None)?;
            p.SetTransform(&Matrix3x2 { M11: 1.0 / s, M12: 0.0, M21: 0.0, M22: 1.0 / s, M31: x, M32: 0.0 });
            p.SetOpacity(alfa);
            self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: ret(r), radiusX: raio, radiusY: raio }, &p);
        }
        Ok(())
    }
    fn paradas(&self, cores: &[(f32, Cor)]) -> Result<ID2D1GradientStopCollection> {
        let v: Vec<_> = cores.iter().map(|(p, c)| D2D1_GRADIENT_STOP { position: *p, color: D2D1_COLOR_F { r: c[0], g: c[1], b: c[2], a: c[3] } }).collect();
        unsafe { self.rt.CreateGradientStopCollection(&v, D2D1_GAMMA_2_2, D2D1_EXTEND_MODE_CLAMP) }
    }
    /// Uma caixa com as cores mudando em linha reta de um ponto a outro.
    pub fn degrade(&self, r: [f32; 4], raio: f32, de: (f32, f32), ate: (f32, f32), cores: &[(f32, Cor)]) -> Result<()> {
        let q = D2D1_LINEAR_GRADIENT_BRUSH_PROPERTIES { startPoint: Vector2 { X: de.0, Y: de.1 }, endPoint: Vector2 { X: ate.0, Y: ate.1 } };
        unsafe { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: ret(r), radiusX: raio, radiusY: raio }, &self.rt.CreateLinearGradientBrush(&q, None, &self.paradas(cores)?)?); }
        Ok(())
    }
    /// Uma claridade oval, mais forte no meio, que so aparece dentro da caixa.
    pub fn clarao(&self, r: [f32; 4], raio: f32, meio: (f32, f32), raios: (f32, f32), c: Cor) -> Result<()> {
        let q = D2D1_RADIAL_GRADIENT_BRUSH_PROPERTIES { center: Vector2 { X: meio.0, Y: meio.1 }, gradientOriginOffset: Vector2 { X: 0.0, Y: 0.0 }, radiusX: raios.0, radiusY: raios.1 };
        unsafe { self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: ret(r), radiusX: raio, radiusY: raio }, &self.rt.CreateRadialGradientBrush(&q, None, &self.paradas(&[(0.0, c), (0.7, com(c, 0.0))])?)?); }
        Ok(())
    }
    /// O mesmo icone de `icone`, mas preenchido e com um contorno por fora.
    pub fn cheio(&mut self, svg: &str, x: f32, y: f32, lado: f32, c: Cor, fora: Cor) -> Result<()> {
        if !self.icones.contains_key(svg) { let g = formas(&self.fab, svg)?; self.icones.insert(svg.into(), g); }
        unsafe {
            let mut antes = Matrix3x2::identity();
            self.rt.GetTransform(&mut antes);
            let s = lado / 24.0;
            self.rt.SetTransform(&(Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: x - lado / 2.0, M32: y - lado / 2.0 } * antes));
            let (p, f) = (self.pincel(c)?, self.pincel(fora)?);
            for g in &self.icones[svg] { self.rt.DrawGeometry(g, &f, 5.0, &self.traco); self.rt.FillGeometry(g, &p, None); }
            self.rt.SetTransform(&antes);
        }
        Ok(())
    }
    /// Um caminho no formato do SVG, preenchido.
    pub fn forma(&self, d: &str) -> Result<ID2D1Geometry> { caminho(&self.fab, d) }

    /// Imagem do Devito, ja no tamanho em que vai aparecer.
    pub fn imagem(&mut self, nome: &str, png: &[u8], lado: u32) -> Result<ID2D1Bitmap> {
        let k = format!("{nome}{lado}");
        if let Some(b) = self.imagens.get(&k) { return Ok(b.clone()); }
        unsafe {
            let f = self.wic.CreateStream()?;
            f.InitializeFromMemory(png)?;
            let q = self.wic.CreateDecoderFromStream(&f, std::ptr::null(), WICDecodeMetadataCacheOnDemand)?.GetFrame(0)?;
            let c = self.wic.CreateFormatConverter()?;
            c.Initialize(&q, &GUID_WICPixelFormat32bppPBGRA, WICBitmapDitherTypeNone, None, 0.0, WICBitmapPaletteTypeCustom)?;
            let z = self.wic.CreateBitmapScaler()?;
            z.Initialize(&c, lado, lado, WICBitmapInterpolationModeFant)?;
            let b = self.rt.CreateBitmapFromWicBitmap(&z, None)?;
            self.imagens.insert(k, b.clone());
            Ok(b)
        }
    }
    /// Pixels BGRA ja multiplicados pela transparencia, como o Windows entrega os icones.
    pub fn imagem_crua(&self, px: &[u8], lado: u32) -> Result<ID2D1Bitmap> {
        unsafe {
            self.rt.CreateBitmap(D2D_SIZE_U { width: lado, height: lado }, Some(px.as_ptr() as _), lado * 4, &D2D1_BITMAP_PROPERTIES { pixelFormat: D2D1_PIXEL_FORMAT { format: DXGI_FORMAT_B8G8R8A8_UNORM, alphaMode: D2D1_ALPHA_MODE_PREMULTIPLIED }, dpiX: 96.0, dpiY: 96.0 })
        }
    }
    /// Poe a imagem num quadrado, com os cantos redondos.
    pub fn foto(&self, b: &ID2D1Bitmap, x: f32, y: f32, lado: f32, raio: f32, alfa: f32) -> Result<()> {
        unsafe {
            let p = self.rt.CreateBitmapBrush(b, None, None)?;
            let s = lado / b.GetSize().width;
            p.SetTransform(&Matrix3x2 { M11: s, M12: 0.0, M21: 0.0, M22: s, M31: x, M32: y });
            p.SetInterpolationMode(D2D1_BITMAP_INTERPOLATION_MODE_LINEAR);
            p.SetOpacity(alfa);
            self.rt.FillRoundedRectangle(&D2D1_ROUNDED_RECT { rect: ret([x, y, lado, lado]), radiusX: raio, radiusY: raio }, &p);
        }
        Ok(())
    }
}
impl Drop for Tela { fn drop(&mut self) { self.solta(); unsafe { let _ = DeleteDC(self.dc); } } }

pub fn ret(r: [f32; 4]) -> D2D_RECT_F { D2D_RECT_F { left: r[0], top: r[1], right: r[0] + r[2], bottom: r[1] + r[3] } }

/// Sombra de uma caixa, por baixo do que ja foi pintado: a mesma conta do box-shadow. `cx` e a caixa em pixels.
pub fn sombra(px: &mut [u32], passo: usize, w: usize, cx: [f32; 4], raio: f32, borrao: f32, forca: f32) {
    let s = borrao / 2.0;
    // Area de uma curva normal ate `d`, sem depender de outra biblioteca.
    let fi = |d: f32| { let z = d / s; let t = 1.0 / (1.0 + 0.2316419 * z.abs()); let p = 0.398_942_3 * (-z * z / 2.0).exp() * t * (0.319_381_53 + t * (-0.356_563_78 + t * (1.781_477_9 + t * (-1.821_255_9 + t * 1.330_274_4)))); if z > 0.0 { 1.0 - p } else { p } };
    let faixa = |p: usize, i: f32, t: f32| fi(p as f32 + 0.5 - i) - fi(p as f32 + 0.5 - i - t);
    let col: Vec<f32> = (0..w).map(|x| faixa(x, cx[0], cx[2])).collect();
    for (y, l) in px.chunks_mut(passo).enumerate() {
        let f = faixa(y, cx[1], cx[3]) * forca;
        if f < 0.002 { continue; }
        // O miolo e todo opaco: so as beiradas precisam da conta.
        let (a, b) = if (y as f32) < cx[1] + cx[3] - raio - 10.0 { ((cx[0] + 2.0).max(0.0) as usize, ((cx[0] + cx[2] - 2.0) as usize).min(w)) } else { (w, w) };
        for x in (0..a).chain(b..w) { l[x] = por_baixo(l[x], col[x] * f); }
    }
}
/// Um ponto de luz na beirada de uma caixa de cantos redondos presa ao topo. Tudo em pixels; `e` e a grossura.
pub fn borda_de_luz(px: &mut [u32], passo: usize, cx: [f32; 3], raio: f32, e: f32, ponto: (f32, f32), alcance: f32, c: Cor) {
    let (x0, w, a) = (cx[0], cx[1], cx[2]);
    let (de, ate) = (((ponto.1 - alcance).max(0.0)) as usize, ((ponto.1 + alcance).min(a) as usize + 1).min(px.len() / passo));
    for y in de..ate {
        let l = &mut px[y * passo..(y + 1) * passo];
        let (fy, reto) = (y as f32 + 0.5, (y as f32) < a - raio - 1.0);
        let faixa = |i: f32, f: f32| (i.max(ponto.0 - alcance).max(0.0) as usize)..((f.min(ponto.0 + alcance).max(0.0) as usize + 1).min(passo));
        let lados = if reto { [faixa(x0 - 1.0, x0 + e + 1.0), faixa(x0 + w - e - 2.0, x0 + w + 1.0)] } else { [faixa(x0 - 1.0, x0 + w + 1.0), 0..0] };
        for x in lados.into_iter().flatten() {
            let fx = x as f32 + 0.5;
            // Distancia ate a beirada: negativa dentro da caixa.
            let (qx, qy) = ((fx - x0 - w / 2.0).abs() - w / 2.0 + raio, fy - a + raio);
            let q = qx.max(0.0).hypot(qy.max(0.0)) + qx.max(qy).min(0.0) - raio;
            let cobre = (0.5 - q).clamp(0.0, 1.0) * (q + e + 0.5).clamp(0.0, 1.0);
            let f = 1.0 - (fx - ponto.0).hypot(fy - ponto.1) / alcance;
            if cobre <= 0.0 || f <= 0.0 { continue; }
            let f = f * f * (3.0 - 2.0 * f) * cobre * c[3];
            let v = l[x];
            let m = |d: u32, k: f32| ((((v >> d) & 255) as f32 * (1.0 - f) + k * 255.0 * f) as u32).min(255) << d;
            l[x] = m(24, 1.0) | m(16, c[0]) | m(8, c[1]) | m(0, c[2]);
        }
    }
}
/// Junta um preto transparente por baixo de um pixel.
pub fn por_baixo(p: u32, a: f32) -> u32 {
    let tem = p >> 24;
    if tem == 255 { return p; }
    let n = tem + ((255 - tem) as f32 * a + 0.5) as u32;
    (p & 0x00ff_ffff) | (n.min(255) << 24)
}

// --- Formas do SVG: so o que os icones do Devito usam ---
/// Le a tabela de icones de um dos arquivos da interface: ha um lugar so para cada desenho.
pub fn achar_icone(tabela: &'static str, nome: &str) -> Option<&'static str> {
    [format!("\n  {nome}: '"), format!("\n  \"{nome}\": '")].iter().find_map(|k| tabela.find(k.as_str()).map(|i| i + k.len())).and_then(|i| tabela[i..].split('\'').next())
}
fn formas(fab: &ID2D1Factory, svg: &str) -> Result<Vec<ID2D1Geometry>> {
    let mut v = vec![];
    for t in svg.split('<').skip(1) {
        let at = |n: &str| t.split(&format!(" {n}=\"")).nth(1).and_then(|r| r.split('"').next());
        let n = |k: &str| at(k).and_then(|x| x.parse::<f32>().ok()).unwrap_or(0.0);
        unsafe {
            if t.starts_with("path") { v.push(caminho(fab, at("d").unwrap_or(""))?); }
            else if t.starts_with("circle") { v.push(fab.CreateEllipseGeometry(&D2D1_ELLIPSE { point: Vector2 { X: n("cx"), Y: n("cy") }, radiusX: n("r"), radiusY: n("r") })?.cast()?); }
            else if t.starts_with("rect") { v.push(fab.CreateRoundedRectangleGeometry(&D2D1_ROUNDED_RECT { rect: ret([n("x"), n("y"), n("width"), n("height")]), radiusX: n("rx"), radiusY: n("rx") })?.cast()?); }
        }
    }
    Ok(v)
}
/// Separa letras e numeros: "M9.5 13.5h.01-2" vira M, 9.5, 13.5, h, .01, -2.
fn partes(d: &str) -> Vec<std::result::Result<f32, char>> {
    let (mut v, mut n) = (vec![], String::new());
    let fecha = |n: &mut String, v: &mut Vec<_>| if !n.is_empty() { v.push(Ok(n.parse().unwrap_or(0.0))); n.clear(); };
    for c in d.chars() {
        match c {
            '0'..='9' => n.push(c),
            '.' => { if n.contains('.') { fecha(&mut n, &mut v); } n.push(c) }
            '-' => { fecha(&mut n, &mut v); n.push(c) }
            c if c.is_ascii_alphabetic() => { fecha(&mut n, &mut v); v.push(Err(c)) }
            _ => fecha(&mut n, &mut v),
        }
    }
    fecha(&mut n, &mut v);
    v
}
fn caminho(fab: &ID2D1Factory, d: &str) -> Result<ID2D1Geometry> {
    let p = partes(d);
    unsafe {
        let g = fab.CreatePathGeometry()?;
        let s = g.Open()?;
        s.SetFillMode(D2D1_FILL_MODE_WINDING);
        let (mut i, mut cmd, mut aberto) = (0, 'M', false);
        let (mut x, mut y, mut x0, mut y0, mut cx, mut cy) = (0f32, 0f32, 0f32, 0f32, 0f32, 0f32);
        let pt = |x, y| Vector2 { X: x, Y: y };
        while i < p.len() {
            let mut novo = false;
            if let Err(c) = p[i] { cmd = c; i += 1; novo = true; }
            let rel = cmd.is_ascii_lowercase();
            let mut n = || { let r = p.get(i).and_then(|v| v.ok()).unwrap_or(0.0); i += 1; r };
            let (bx, by) = if rel { (x, y) } else { (0.0, 0.0) };
            let c = cmd.to_ascii_uppercase();
            if c == 'Z' { if aberto { s.EndFigure(D2D1_FIGURE_END_CLOSED); aberto = false; } (x, y) = (x0, y0); if !novo { i += 1; } continue; }
            if c != 'M' && !aberto { s.BeginFigure(pt(x, y), D2D1_FIGURE_BEGIN_FILLED); aberto = true; }
            match c {
                'M' => { if aberto { s.EndFigure(D2D1_FIGURE_END_OPEN); } (x, y) = (bx + n(), by + n()); (x0, y0) = (x, y); s.BeginFigure(pt(x, y), D2D1_FIGURE_BEGIN_FILLED); aberto = true; cmd = if rel { 'l' } else { 'L' }; }
                'L' => { (x, y) = (bx + n(), by + n()); s.AddLine(pt(x, y)); }
                'H' => { x = bx + n(); s.AddLine(pt(x, y)); }
                'V' => { y = by + n(); s.AddLine(pt(x, y)); }
                'C' | 'S' => {
                    let a = if c == 'C' { pt(bx + n(), by + n()) } else { pt(2.0 * x - cx, 2.0 * y - cy) };
                    (cx, cy) = (bx + n(), by + n());
                    (x, y) = (bx + n(), by + n());
                    s.AddBezier(&D2D1_BEZIER_SEGMENT { point1: a, point2: pt(cx, cy), point3: pt(x, y) });
                }
                'A' => {
                    let (rx, ry, g, l, v) = (n(), n(), n(), n(), n());
                    (x, y) = (bx + n(), by + n());
                    s.AddArc(&D2D1_ARC_SEGMENT { point: pt(x, y), size: D2D_SIZE_F { width: rx, height: ry }, rotationAngle: g, sweepDirection: if v != 0.0 { D2D1_SWEEP_DIRECTION_CLOCKWISE } else { D2D1_SWEEP_DIRECTION_COUNTER_CLOCKWISE }, arcSize: if l != 0.0 { D2D1_ARC_SIZE_LARGE } else { D2D1_ARC_SIZE_SMALL } });
                }
                _ => { i += 1; }
            }
            if !matches!(c, 'C' | 'S') { (cx, cy) = (x, y); }
        }
        if aberto { s.EndFigure(D2D1_FIGURE_END_OPEN); }
        s.Close()?;
        g.cast()
    }
}

/// Cria uma janela sem moldura, fora da barra de tarefas e do Alt+Tab, sempre por cima.
pub fn janela(classe: PCWSTR, titulo: &str, proc: WNDPROC, extra: WINDOW_EX_STYLE) -> Result<HWND> {
    unsafe {
        let i = windows::Win32::System::LibraryLoader::GetModuleHandleW(None)?.into();
        RegisterClassW(&WNDCLASSW { lpfnWndProc: proc, hInstance: i, lpszClassName: classe, hCursor: LoadCursorW(None, IDC_ARROW)?, ..Default::default() });
        CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_TOPMOST | extra, classe, &HSTRING::from(titulo), WS_POPUP, 0, 0, 1, 1, None, None, Some(i), None)
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn numeros_colados_do_svg() {
        let v: Vec<_> = partes("m9.5.5h-.01A2 2 0 0 1 3-4z").into_iter().map(|p| p.map_or_else(|c| c.to_string(), |n| n.to_string())).collect();
        assert_eq!(v, ["m", "9.5", "0.5", "h", "-0.01", "A", "2", "2", "0", "0", "1", "3", "-4", "z"]);
    }
    /// Todo icone vira uma forma do tamanho certo: um erro de leitura jogaria pontos para fora do quadro de 24.
    #[test]
    fn todos_os_icones_cabem_no_quadro() {
        let fab: ID2D1Factory = unsafe { D2D1CreateFactory(D2D1_FACTORY_TYPE_SINGLE_THREADED, None).unwrap() };
        let mut n = 0;
        for t in [include_str!("../../ui/icones.js"), include_str!("../../ui/roda.js")] {
            for l in t.lines().filter(|l| l.contains(": '<")) {
                let nome = l.trim().split(':').next().unwrap().trim_matches('"');
                let svg = achar_icone(t, nome).unwrap();
                let f = formas(&fab, svg).unwrap();
                assert_eq!(f.len(), svg.matches('<').count(), "{nome}");
                for g in f { let b = unsafe { g.GetBounds(None).unwrap() }; assert!(b.left >= 0.0 && b.top >= 0.0 && b.right <= 24.0 && b.bottom <= 24.0 && b.right - b.left + b.bottom - b.top > 0.0, "{nome}: {b:?}"); }
                n += 1;
            }
        }
        assert!(n > 60, "{n}");
    }
    #[test]
    fn curva_e_sombra() {
        assert_eq!((curva(0.0, SUAVE), curva(1.0, SUAVE)), (0.0, 1.0));
        assert!(curva(0.5, SUAVE) > 0.85);
        assert_eq!(por_baixo(0xff112233, 0.5), 0xff112233);
        assert_eq!(por_baixo(0, 0.5), 0x80000000);
        let mut px = vec![0u32; 100 * 100];
        sombra(&mut px, 100, 100, [30.0, 30.0, 40.0, 40.0], 0.0, 10.0, 1.0);
        assert!(px[0] >> 24 < 3 && px[50 * 100 + 25] >> 24 > 20 && px[50 * 100 + 25] >> 24 < 120);
    }
}
