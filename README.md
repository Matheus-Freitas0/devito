# Devito

Uma ilha no topo da tela do Windows com o que você usa o dia todo: WhatsApp, Instagram,
e-mail, gravação de tela, tradutor, rotina, uso do PC e um menu de atalhos no mouse.
Feito em Rust para ser leve: recolhido, usa cerca de 20 MB de memória.

> **Código visível, não aberto.** Você pode ler o código e usar o programa de graça para
> fins pessoais. Copiar, alterar ou redistribuir exige autorização. Veja a [licença](LICENSE).

![Ilha do Devito aberta no topo da tela, com atalhos, clima e uso do PC](docs/ilha.png)

![Painel do Devito na aba Visão geral](docs/visao-geral.png)

## Baixar

Baixe o **Devito-instalador.exe** na [página de versões](https://github.com/Matheus-Freitas0/devito/releases/latest) e abra.
Funciona no Windows 11, e a instalação não pede administrador.

O Windows pode mostrar um aviso azul, porque o programa ainda não tem assinatura digital.
Clique em **Mais informações** e depois em **Executar assim mesmo**.

## O que ele faz

- **Ilha:** passe o mouse para ver os atalhos, clique para abrir o painel.
- **Alt+Q:** menu em volta do mouse, com opções diferentes para pasta, navegador, área de trabalho e outros programas.
- **Mensagens:** WhatsApp e Instagram dentro do painel.
- **E-mail:** ler, responder e enviar, com anexos.
- **PC:** uso de processador e memória, limpeza e ajustes do Windows, sempre guardando o valor anterior.
- **Rotina, clima, cotações, notícias, tradutor, mapa mental, temas e modo jogo.**

## Por dentro

<p align="center"><img src="docs/alt-q.png" width="300" alt="Menu do Alt+Q em volta do mouse, com oito opções"><br>O menu do Alt+Q, que abre em volta do mouse.</p>

| Menu do mouse, do seu jeito | Tradutor |
| --- | --- |
| ![Tela para escolher as opções do menu do mouse](docs/menu-do-mouse.png) | ![Tradutor com um texto em inglês traduzido](docs/tradutor.png) |
| **Ajustes do Windows** | **Temas e atalhos da ilha** |
| ![Lista de ajustes do Windows](docs/ajustes.png) | ![Tela de temas, com a ordem dos atalhos](docs/temas.png) |

## Atalhos

| Atalho | O que faz |
| --- | --- |
| Ctrl+Shift+Espaço | abre e fecha o painel |
| Alt+Q | menu do mouse |
| Alt+T | traduz o texto selecionado |
| Ctrl+Shift+W | WhatsApp |
| Alt+Shift+R | grava a tela |
| Alt+Shift+H | esconde e mostra a ilha |

## Seus dados

Ficam no seu computador, em `%APPDATA%`. A senha do e-mail vai para o Gerenciador de
Credenciais do Windows. O Devito não tem servidor próprio. Clima, cotações, notícias e
tradução consultam serviços públicos: Open-Meteo, AwesomeAPI, Google Notícias, MyMemory e Wikcionário.

## Para o titular: gerar o programa

Precisa de Windows 11, [Rust](https://rustup.rs) e [Node.js](https://nodejs.org).

```powershell
.\construir.ps1
```

O instalador sai em `src-tauri\target\release\bundle\nsis`.

## Licença

Copyright (c) 2026 DevShop. Todos os direitos reservados. Veja [LICENSE](LICENSE) e [TERCEIROS.md](TERCEIROS.md).
