/* Aba Avisos: o que aparece por alguns segundos na ilha. Cada tipo liga e desliga sozinho (avisos.rs). */
const AVISOS = [
  ["internet", "Internet", "Quando cai, quando volta e quando você troca de Wi‑Fi.", "wifi"],
  ["energia", "Bateria e carregador", "Ao ligar ou tirar da tomada, com pouca bateria e quando ela enche.", "bateria"],
  ["aparelho", "Fones e aparelhos", "Bluetooth que conecta ou sai, e quando o som muda de lugar.", "fone"],
  ["volume", "Volume", "O Windows também mostra o dele. Desligue aqui se não quiser ver os dois.", "som"],
  ["caps", "Caps Lock", "Quando as letras maiúsculas ligam ou desligam.", "caps"],
  ["lembrete", "Lembretes da Rotina", "Fica na ilha até você mexer no PC. Um clique abre a Rotina.", "rotina"],
  ["gravacao", "Gravação salva", "Quando o vídeo da tela fica pronto.", "gravar"],
  ["versao", "Versão nova do Devito", "Um aviso por versão.", "baixar"],
];
ABAS.avisos = [
  "Avisos",
  async (tela) => {
    const on = await tenta(() => invoke("avisos_ligados"));
    if (!on) return;
    /* O exemplo aparece na ilha, que só fica livre com o painel fechado. */
    const mostra = (tipo) => {
      recolher();
      setTimeout(() => invoke("aviso_exemplo", { tipo }).catch(console.error), 450);
    };
    tela.append(
      ...cab(
        "Avisos",
        "Aparecem na ilha por alguns segundos e somem sozinhos. Em jogo ou vídeo de tela cheia, a ilha não mostra nada.",
      ),
      ...AVISOS.map(([id, nome, sobre, ic]) =>
        el(
          "div",
          { className: "li" },
          icone(ic),
          el("div", {}, nome, el("small", { textContent: sobre })),
          el("button", { textContent: "Ver exemplo", ariaLabel: "Ver exemplo de " + nome, onclick: () => mostra(id) }),
          el("input", {
            type: "checkbox",
            checked: on[id],
            ariaLabel: nome,
            onchange: async (e) => {
              const c = e.target,
                ligado = c.checked;
              try {
                await invoke("avisos_ligar", { tipo: id, ligado });
              } catch (x) {
                c.checked = !ligado;
                aviso(x);
              }
            },
          }),
        ),
      ),
      el("p", {
        className: "fr",
        style: { marginTop: "14px" },
        textContent:
          "Lembretes, gravação salva e versão nova não se perdem: com a ilha oculta, em tela cheia ou com o tipo desligado aqui, eles chegam pela notificação do Windows.",
      }),
    );
  },
];
