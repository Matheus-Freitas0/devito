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

Para conferir se o arquivo é o original:

1. Clique com o botão direito no instalador e escolha **Copiar como caminho**.
2. Abra o PowerShell, digite `Get-FileHash`, dê um espaço, cole o caminho e aperte Enter.
3. Compare o resultado com o SHA-256 que está no fim das notas da versão, na mesma página do download.
   Tanto faz se as letras são maiúsculas ou minúsculas.

Se for diferente, não abra o arquivo e baixe de novo.

Depois de instalado, o Devito avisa quando sai uma versão nova. Para atualizar, vá na aba **Mais**.
A versão 0.1.0 ainda não tem isso: quem a usa precisa baixar a próxima uma vez por aqui.

## O que ele faz

- **Ilha:** passe o mouse para ver os atalhos, clique para abrir o painel.
- **Avisos na ilha:** internet, bateria e carregador, fones e Bluetooth, volume, Caps Lock, lembretes, gravação salva e versão nova. Cada um pode ser desligado, e a ilha não mostra nada em tela cheia. Em notebook, a carga da bateria fica sempre na ilha.
- **Copiados:** os últimos 50 textos copiados, com busca e itens fixados.
- **Conta:** escreva `15% de 230` ou `100 usd em reais`.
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
| Alt+Shift+V | últimos textos copiados |
| Alt+Shift+C | conta e troca de moeda |
| Alt+Shift+R | grava a tela |
| Alt+Shift+H | esconde e mostra a ilha |

## Seus dados

Ficam no seu computador, em `%APPDATA%`. A senha do e-mail vai para o Gerenciador de
Credenciais do Windows. Os textos copiados ficam só na memória e somem quando o Devito fecha;
vão para o disco apenas os que você fixa. O que um gerenciador de senhas marca como secreto não entra.

O Devito não tem servidor próprio. Clima, cotações, notícias e tradução consultam serviços públicos: Open-Meteo, AwesomeAPI, Google Notícias, MyMemory e Wikcionário.
Para saber se há versão nova, o Devito consulta o GitHub duas vezes por dia.

## Para o titular: gerar o programa

Precisa de Windows 11, [Rust](https://rustup.rs) e [Node.js](https://nodejs.org).

```powershell
.\construir.ps1
```

O instalador sai em `src-tauri\target\release\bundle\nsis`.

### Chave de assinatura

Os Devitos instalados só aceitam uma versão nova assinada com a sua chave. Crie a chave uma vez só, com uma senha:

```powershell
npx '@tauri-apps/cli@2' signer generate -w "$env:USERPROFILE\.tauri\devito.key"
```

Guarde uma cópia do arquivo e da senha fora do computador, e nunca os publique. Sem eles, quem já tem o Devito
não recebe mais versões novas e precisa instalar de novo à mão.

### Publicar uma versão

1. Aumente a versão em `src-tauri\tauri.conf.json` e em `src-tauri\Cargo.toml`.
2. Rode `.\construir.ps1`, que pede a senha da chave.
3. No GitHub, crie uma versão com a tag `v` mais o número (como `v0.2.0`) e anexe os dois arquivos da pasta
   `pronto`: `Devito-instalador.exe` e `latest.json`.

## Licença

Copyright (c) 2026 DevShop. Todos os direitos reservados. Veja [LICENSE](LICENSE) e [TERCEIROS.md](TERCEIROS.md).
