//! Guarda o que esta na area de transferencia e devolve depois: texto, imagem ou arquivos copiados.
use std::{thread, time::Duration};
use windows::{core::w, Win32::{Foundation::{GlobalFree, HANDLE, HGLOBAL}, System::{DataExchange::*, Memory::*}}};

const DIB: u32 = 8;
const TEXTO: u32 = 13;
const ARQUIVOS: u32 = 15;
const DIBV5: u32 = 17;

/// Cada formato guardado, com os bytes dele.
pub type Copia = Vec<(u32, Vec<u8>)>;

/// Enquanto existe, a area de transferencia esta aberta so para o Devito.
struct Aberta;
impl Aberta {
    /// Outro programa pode estar com ela por um instante.
    fn nova() -> Result<Self, String> {
        for _ in 0..20 {
            if unsafe { OpenClipboard(None) }.is_ok() { return Ok(Self); }
            thread::sleep(Duration::from_millis(10));
        }
        Err("Outro programa está usando a área de transferência. Tente de novo.".into())
    }
}
impl Drop for Aberta { fn drop(&mut self) { unsafe { let _ = CloseClipboard(); } } }

/// So formatos que continuam valendo sem o programa de origem. Os internos de cada programa apontam para dentro dele.
fn conhecidos() -> Vec<u32> {
    let mut v = vec![TEXTO, DIB, DIBV5, ARQUIVOS];
    // O "DropEffect" diz se os arquivos foram copiados ou recortados.
    v.extend([w!("HTML Format"), w!("Rich Text Format"), w!("PNG"), w!("Preferred DropEffect")].map(|n| unsafe { RegisterClipboardFormatW(n) }).into_iter().filter(|f| *f != 0));
    v
}

pub fn guardar() -> Result<Copia, String> {
    let bons = conhecidos();
    let _a = Aberta::nova()?;
    let (mut v, mut f): (Copia, u32) = (vec![], 0);
    loop {
        f = unsafe { EnumClipboardFormats(f) };
        if f == 0 { return Ok(v); }
        // O Windows oferece a mesma imagem nos dois formatos: vale o primeiro, que e o original.
        if !bons.contains(&f) || ([DIB, DIBV5].contains(&f) && v.iter().any(|x| [DIB, DIBV5].contains(&x.0))) { continue; }
        if let Some(b) = ler(f) { v.push((f, b)); }
    }
}
/// So um formato.
pub fn um(f: u32) -> Option<Vec<u8>> { let _a = Aberta::nova().ok()?; ler(f) }
fn ler(f: u32) -> Option<Vec<u8>> {
    unsafe {
        let h = HGLOBAL(GetClipboardData(f).ok()?.0);
        let p = GlobalLock(h) as *const u8;
        if p.is_null() { return None; }
        let b = std::slice::from_raw_parts(p, GlobalSize(h)).to_vec();
        let _ = GlobalUnlock(h);
        Some(b)
    }
}

pub fn devolver(c: &Copia) -> Result<(), String> {
    let _a = Aberta::nova()?;
    unsafe { EmptyClipboard() }.map_err(|e| e.message())?;
    for (f, b) in c { gravar(*f, b).map_err(|e| e.message())?; }
    Ok(())
}
fn gravar(f: u32, b: &[u8]) -> windows::core::Result<()> {
    unsafe {
        let h = GlobalAlloc(GMEM_MOVEABLE, b.len())?;
        let p = GlobalLock(h) as *mut u8;
        if p.is_null() { let e = windows::core::Error::from_win32(); let _ = GlobalFree(Some(h)); return Err(e); }
        std::ptr::copy_nonoverlapping(b.as_ptr(), p, b.len());
        let _ = GlobalUnlock(h);
        // Aceito, o bloco passa a ser do Windows.
        if let Err(e) = SetClipboardData(f, Some(HANDLE(h.0))) { let _ = GlobalFree(Some(h)); return Err(e); }
        Ok(())
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    use windows::{core::PCWSTR, Win32::System::StationsAndDesktops::*};

    /// Roda numa estacao de janelas propria, que tem outra area de transferencia: a da pessoa nao e tocada.
    /// Isso vale para o processo inteiro, entao este teste roda sozinho: cargo test area -- --ignored
    #[test]
    #[ignore = "troca a estacao de janelas do processo"]
    fn devolve_imagem_arquivos_e_texto() {
        unsafe {
            const TUDO: u32 = 0x000f_037f;
            let e = CreateWindowStationW(PCWSTR::null(), 0, TUDO, None).unwrap();
            SetProcessWindowStation(e).unwrap();
        }
        // Uma imagem de 1 x 1: cabecalho de 40 bytes e um ponto.
        let mut img = vec![0u8; 44];
        (img[0], img[4], img[8], img[12], img[14]) = (40, 1, 1, 1, 32);
        img[40..].copy_from_slice(&[1, 2, 3, 255]);
        let utf = |t: &str| t.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect::<Vec<u8>>();
        // Uma lista de arquivos: cabecalho de 20 bytes, os caminhos e um zero no fim.
        let mut arq = vec![0u8; 20];
        (arq[0], arq[16]) = (20, 1);
        arq.extend(utf(r"C:\a.txt")); arq.extend([0, 0]);
        let efeito = unsafe { RegisterClipboardFormatW(w!("Preferred DropEffect")) };
        for c in [vec![(DIB, img)], vec![(ARQUIVOS, arq), (efeito, vec![2, 0, 0, 0])], vec![(TEXTO, utf("ação"))]] {
            devolver(&c).unwrap();
            let g = guardar().unwrap();
            devolver(&vec![(TEXTO, utf("outro"))]).unwrap();
            assert_eq!(guardar().unwrap().len(), 1);
            devolver(&g).unwrap();
            let fim = guardar().unwrap();
            for (f, b) in &c { assert!(fim.iter().any(|x| x.0 == *f && x.1.starts_with(b)), "formato {f}"); }
        }
        devolver(&vec![]).unwrap();
        assert!(guardar().unwrap().is_empty());
    }
}
