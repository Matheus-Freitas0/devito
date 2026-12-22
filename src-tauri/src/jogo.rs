//! Modo jogo: jogos da Steam instalados e fechar programas pesados antes de jogar.
use serde::Serialize;
use std::path::PathBuf;
use winreg::{enums::*, RegKey};

#[derive(Serialize)]
pub struct Jogo { id: u32, nome: String }

/// Valores "chave" "valor" de um arquivo .vdf/.acf da Steam, so os que interessam.
fn valores<'a>(t: &'a str, chave: &str) -> Vec<&'a str> {
    let alvo = format!("\"{chave}\"");
    t.lines().filter_map(|l| { let l = l.trim(); l.strip_prefix(&alvo)?.trim().strip_prefix('"')?.strip_suffix('"') }).collect()
}

/// Le as bibliotecas da Steam e os jogos instalados. So le arquivos locais.
#[tauri::command]
pub fn jogos_steam() -> Vec<Jogo> {
    let Ok(base) = RegKey::predef(HKEY_CURRENT_USER).open_subkey(r"Software\Valve\Steam").and_then(|k| k.get_value::<String, _>("SteamPath")) else { return vec![] };
    let base = PathBuf::from(base.replace('/', "\\"));
    let mut pastas = vec![base.join("steamapps")];
    if let Ok(t) = std::fs::read_to_string(base.join(r"steamapps\libraryfolders.vdf")) {
        pastas.extend(valores(&t, "path").into_iter().map(|p| PathBuf::from(p.replace("\\\\", "\\")).join("steamapps")));
    }
    pastas.dedup();
    let mut v: Vec<Jogo> = pastas.iter().filter_map(|p| std::fs::read_dir(p).ok()).flatten().flatten()
        .filter(|e| e.file_name().to_string_lossy().starts_with("appmanifest_"))
        .filter_map(|e| {
            let t = std::fs::read_to_string(e.path()).ok()?;
            let id = valores(&t, "appid").first()?.parse().ok()?;
            let nome = valores(&t, "name").first()?.to_string();
            // Ferramentas da propria Steam nao sao jogos.
            (id != 228980 && !nome.starts_with("Steamworks") && !nome.starts_with("Proton")).then_some(Jogo { id, nome })
        }).collect();
    v.sort_by(|a, b| a.nome.to_lowercase().cmp(&b.nome.to_lowercase()));
    v.dedup_by_key(|j| j.id);
    v
}

#[tauri::command]
pub fn jogo_abrir(id: u32) -> Result<(), String> {
    std::process::Command::new("explorer").arg(format!("steam://rungameid/{id}")).spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    #[test]
    fn le_vdf() {
        let t = "\"AppState\"\n{\n\t\"appid\"\t\t\"570\"\n\t\"name\"\t\t\"Dota 2\"\n}\n\t\t\"path\"\t\t\"D:\\\\SteamLibrary\"";
        assert_eq!(super::valores(t, "appid"), ["570"]);
        assert_eq!(super::valores(t, "name"), ["Dota 2"]);
        assert_eq!(super::valores(t, "path")[0].replace("\\\\", "\\"), "D:\\SteamLibrary");
    }
}
