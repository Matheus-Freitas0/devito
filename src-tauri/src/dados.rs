//! Guarda as informacoes do usuario em arquivos JSON na pasta do app, so neste PC.
use serde_json::Value;
use std::{fs, io::{ErrorKind, Write}, path::{Path, PathBuf}, time::{SystemTime, UNIX_EPOCH}};
use tauri::Manager;

/// Pasta do app. Numa versao de teste, DEVITO_PASTA aponta outra, para o teste nunca mexer no que e do usuario.
pub fn pasta(app: &tauri::AppHandle) -> Result<PathBuf, String> {
    #[cfg(debug_assertions)]
    if let Some(p) = std::env::var_os("DEVITO_PASTA") { return Ok(p.into()); }
    app.path().app_data_dir().map_err(|e| e.to_string())
}

fn caminho(app: &tauri::AppHandle, nome: &str) -> Result<PathBuf, String> {
    if nome.is_empty() || !nome.bytes().all(|b| b.is_ascii_lowercase() || b == b'-') {
        return Err("nome de dados inválido".into());
    }
    let d = pasta(app)?.join("dados");
    fs::create_dir_all(&d).map_err(|e| e.to_string())?;
    Ok(d.join(format!("{nome}.json")))
}

enum Falha { Ilegivel(String), Disco(String) }
fn abrir(p: &Path) -> Result<Value, Falha> {
    match fs::read_to_string(p) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| Falha::Ilegivel(e.to_string())),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(Value::Null),
        Err(e) if e.kind() == ErrorKind::InvalidData => Err(Falha::Ilegivel(e.to_string())),
        Err(e) => Err(Falha::Disco(e.to_string())),
    }
}

#[tauri::command]
pub fn dados_ler(app: tauri::AppHandle, nome: String) -> Result<Value, String> {
    abrir(&caminho(&app, &nome)?).map_err(|f| match f { Falha::Ilegivel(e) => format!("{nome}: arquivo ilegível ({e})"), Falha::Disco(e) => format!("{nome}: {e}") })
}

#[tauri::command]
pub fn dados_salvar(app: tauri::AppHandle, nome: String, valor: Value) -> Result<(), String> { gravar(&caminho(&app, &nome)?, &valor) }

/// Escreve primeiro num arquivo temporario e espera ele chegar ao disco: uma queda de energia nao apaga o que ja existia.
/// Um arquivo ilegivel nunca e apagado: fica ao lado, com outro nome, porque ainda pode dar para recuperar.
fn gravar(p: &Path, valor: &Value) -> Result<(), String> {
    let ilegivel = match abrir(p) {
        Ok(_) => false,
        Err(Falha::Ilegivel(_)) => true,
        Err(Falha::Disco(e)) => return Err(format!("Não consegui abrir o que já estava guardado, então não gravei nada por cima ({e}).")),
    };
    let t = p.with_extension("tmp");
    let mut f = fs::File::create(&t).map_err(|e| e.to_string())?;
    f.write_all(&serde_json::to_vec_pretty(valor).unwrap()).and_then(|_| f.sync_all()).map_err(|e| e.to_string())?;
    drop(f);
    if ilegivel {
        let seg = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let nome = p.file_stem().unwrap_or_default().to_string_lossy();
        fs::rename(p, p.with_file_name(format!("{nome}-ilegivel-{seg}.json"))).map_err(|e| e.to_string())?;
    }
    fs::rename(&t, p).map_err(|e| e.to_string())
}

#[cfg(test)]
mod testes {
    use super::*;
    use serde_json::json;
    #[test]
    fn arquivo_ilegivel_fica_guardado() {
        let d = std::env::temp_dir().join(format!("devito-dados-{}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        let copias = || fs::read_dir(&d).unwrap().flatten().filter(|e| e.file_name().to_string_lossy().contains("-ilegivel-")).map(|e| fs::read(e.path()).unwrap()).collect::<Vec<_>>();
        let p = d.join("rotina.json");
        assert!(matches!(abrir(&p), Ok(Value::Null)));
        gravar(&p, &json!([1])).unwrap();
        gravar(&p, &json!([1, 2])).unwrap();
        assert!(copias().is_empty());
        // Cortado no meio, e so com zeros, como fica depois de uma queda de energia.
        for (n, ruim) in [&b"[{\"texto\":\"dent"[..], &[0u8; 40][..], &[0xff, 0xfe][..]].into_iter().enumerate() {
            let p = d.join(format!("mapa{n}.json"));
            fs::write(&p, ruim).unwrap();
            assert!(matches!(abrir(&p), Err(Falha::Ilegivel(_))));
            gravar(&p, &json!({ "nos": [] })).unwrap();
            assert!(copias().iter().any(|c| c == ruim));
            assert!(matches!(abrir(&p), Ok(v) if v == json!({ "nos": [] })));
        }
        // Uma pasta no lugar do arquivo faz a leitura falhar sem ser por conteudo: nada e gravado.
        let q = d.join("habitos.json");
        fs::create_dir(&q).unwrap();
        assert!(gravar(&q, &json!([])).is_err() && q.is_dir());
        fs::remove_dir_all(&d).unwrap();
    }
}
