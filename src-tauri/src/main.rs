#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod ajustes;
mod area;
mod atualiza;
mod correio;
mod envio;
mod dados;
mod desenho;
mod ilha;
mod roda;
mod extras;
mod info;
mod janelas;
mod limpeza;
mod menu;
mod pc;
mod programas;
mod rotina;
mod sistema;
mod jogo;
mod social;
mod avisos;
mod copias;
mod conta;

use tauri::menu::{Menu, MenuItem};
use tauri::tray::TrayIconBuilder;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// `devito --sair` fecha o que estiver aberto do jeito certo, sem cortar uma gravacao do WhatsApp no meio.
const SAIR: &str = "--sair";

fn main() {
    #[allow(unused_mut)]
    let mut contexto = tauri::generate_context!();
    // Uma copia de teste tem nome proprio: nao divide login, dados nem a vez com a do usuario.
    #[cfg(debug_assertions)]
    if std::env::var_os("DEVITO_PASTA").is_some() { contexto.config_mut().identifier = "br.topo.teste".into(); }
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _| if args.iter().any(|a| a == SAIR) { app.exit(0) } else { janelas::alternar_painel(app) }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_autostart::Builder::new().build())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .manage(pc::Monitor::novo())
        .manage(info::Rede::nova())
        .invoke_handler(tauri::generate_handler![
            pc::pc_estado, pc::pc_historico, pc::pc_programas, pc::programa_fechar, limpeza::sobras_ver, limpeza::sobras_limpar, limpeza::inicio_lista, limpeza::inicio_mudar, limpeza::instalados_lista, limpeza::desinstalar, limpeza::windows_tela,
            ajustes::ajustes_lista, ajustes::ajuste_aplicar, ajustes::ajuste_voltar, ajustes::ajustes_todos,
            dados::dados_ler, dados::dados_salvar,
            janelas::painel_pronto, janelas::painel_cobriu, janelas::painel_soltar, janelas::gravando, janelas::notificar, janelas::barra_mostrar, janelas::ilha_modo, sistema::gravacoes, sistema::gravacao_abrir, sistema::windows_visual, sistema::windows_visual_definir, jogo::jogos_steam, jogo::jogo_abrir,
            sistema::sistema_info, sistema::energia_plano, sistema::energia_definir, sistema::pc_bloquear, sistema::pc_desligar, sistema::gravacao_parte, sistema::gravacao_fim,
            info::cidade_buscar, info::clima, info::cotacoes, info::noticias, info::traduzir, info::significado, info::link_abrir,
            rotina::desligar, social::social_mostrar, social::social_esconder, social::social_em_foco, social::social_marcadas,
            correio::email, correio::email_descobrir, correio::email_entrar, correio::email_sair, correio::email_abrir, correio::email_lido, correio::email_imagem, correio::email_anexos, correio::email_anexo_mostrar, envio::email_enviar, envio::email_anexar, envio::email_soltar, menu::menu_acoes, menu::menu_icones, menu::menu_escolher,
            atualiza::versao, atualiza::atualizar,
            avisos::avisos_ligados, avisos::avisos_ligar, avisos::aviso_exemplo, conta::conta_fazer,
            copias::copias_lista, copias::copia_usar, copias::copiar, copias::copia_fixar, copias::copia_apagar, copias::copias_limpar, copias::copias_ligar,
            extras::jogo_ligado, extras::jogo, extras::inicio_ligado, extras::inicio,
        ])
        .setup(|app| {
            let h = app.handle();
            if std::env::args().any(|a| a == SAIR) { h.exit(0); return Ok(()); }
            janelas::lembrar_aba(h);
            ilha::iniciar(h.clone());
            pc::Monitor::vigiar(h.clone());
            extras::migrar_inicio(h);
            avisos::vigiar(h.clone());
            copias::vigiar(h.clone());
            rotina::vigiar(h.clone());
            atualiza::vigiar(h.clone());
            let g = h.global_shortcut();
            // Um atalho ocupado por outro programa nao pode impedir o app de abrir.
            for (nome, r) in [
                ("Alt+Q", g.on_shortcut("Alt+Q", |a, _, e| menu::atalho(a, e.state))),
                ("Ctrl+Shift+Espaço", g.on_shortcut("Ctrl+Shift+Space", |a, _, e| if e.state == ShortcutState::Pressed { janelas::alternar_painel(a) })),
                ("Ctrl+Shift+W", g.on_shortcut("Ctrl+Shift+W", |a, _, e| if e.state == ShortcutState::Pressed { social::pedir(a, "whatsapp") })),
                ("Alt+Shift+R", g.on_shortcut("Alt+Shift+R", |a, _, e| if e.state == ShortcutState::Pressed { janelas::gravar(a) })),
                ("Alt+Shift+H", g.on_shortcut("Alt+Shift+H", |a, _, e| if e.state == ShortcutState::Pressed { janelas::alternar_barra(a) })),
                ("Alt+Shift+V", g.on_shortcut("Alt+Shift+V", |a, _, e| if e.state == ShortcutState::Pressed { janelas::abrir(a, "aba", "copias") })),
                ("Alt+Shift+C", g.on_shortcut("Alt+Shift+C", |a, _, e| if e.state == ShortcutState::Pressed { janelas::abrir(a, "aba", "conta") })),
                ("Alt+T", g.on_shortcut("Alt+T", |a, _, e| if e.state == ShortcutState::Pressed { extras::traduzir_selecao(a.clone()) })),
            ] {
                if let Err(e) = r { eprintln!("atalho {nome} indisponível: {e}"); }
            }
            let m = Menu::with_items(h, &[
                &MenuItem::with_id(h, "painel", "Abrir o Devito", true, None::<&str>)?,
                &MenuItem::with_id(h, "barra", "Mostrar ou ocultar a ilha\tAlt+Shift+H", true, None::<&str>)?,
                &MenuItem::with_id(h, "sair", "Sair", true, None::<&str>)?,
            ])?;
            TrayIconBuilder::new().icon(app.default_window_icon().expect("ícone do app").clone()).tooltip("Devito").menu(&m)
                .on_menu_event(|a, e| match e.id.as_ref() {
                    "painel" => janelas::alternar_painel(a),
                    "barra" => janelas::alternar_barra(a),
                    "sair" => a.exit(0),
                    _ => {}
                }).build(h)?;
            Ok(())
        })
        .build(contexto)
        .expect("não foi possível iniciar o Devito")
        // Sem nenhuma pagina aberta, o Devito continua vivo: a ilha nao precisa delas.
        .run(|_, e| if let tauri::RunEvent::ExitRequested { code: None, api, .. } = e { api.prevent_exit() });
}
