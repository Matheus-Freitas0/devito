/* Aba Mais: energia, modo jogo, abrir com o Windows, desligar com hora marcada e a versao do Devito. */
ABAS.mais = [
  "Mais",
  async (tela) => {
    const jg = el("button"),
      ini = el("button"),
      mi = el("input", { type: "number", min: 1, max: 1440, value: 60, ariaLabel: "Minutos" });
    const chave = async (b, le, cmd) => {
      const v = await tenta(() => invoke(le));
      b.textContent = v ? "Desligar" : "Ligar";
      b.onclick = async () => {
        await tenta(() => invoke(cmd, { ligar: !v }));
        chave(b, le, cmd);
      };
    };
    tela.append(
      ...cab("Mais", "Energia, jogo, inicialização e desligamento."),
      linha(
        "Desligar, reiniciar ou suspender",
        "Também fica no trilho do lado esquerdo.",
        bot("Abrir", () => energiaDlg()),
      ),
      linha(
        "Bloquear o PC",
        "Volta para a tela de entrada do Windows.",
        bot("Bloquear", () => invoke("pc_bloquear")),
      ),
      linha("Modo jogo", "Plano Alto desempenho e barra escondida. Ao desligar, volta ao plano que estava antes.", jg),
      linha("Abrir com o Windows", "Inicia o Devito quando você entra no PC.", ini),
      linha(
        "Desligar o PC em (minutos)",
        "",
        mi,
        bot("Programar", () =>
          invoke("desligar", { minutos: Number(mi.value) }).then(() => aviso("Desligamento programado.")),
        ),
        bot("Cancelar", () => invoke("desligar", { minutos: null }).then(() => aviso("Desligamento cancelado."))),
      ),
      linha(
        "Limpeza e desinstalar",
        "Agora ficam na aba PC.",
        bot("Abrir", () => ir("pc")),
      ),
    );
    tela.append(linhaVersao());
    chave(jg, "jogo_ligado", "jogo");
    chave(ini, "inicio_ligado", "inicio");
  },
];

/* A versao deste Devito e o botao para atualizar. Instalar fecha o Devito, entao um rascunho de e-mail pede confirmacao. */
function linhaVersao() {
  const d = el("small"),
    b = el("button", { type: "button" }),
    e = linha("Versão do Devito", null, b);
  e.firstChild.append(d);
  const pinta = (v) => {
    b.hidden = !v.procura;
    b.disabled = false;
    b.className = v.nova ? "pri" : "";
    d.textContent = v.nova ? `Você usa a ${v.atual}. A ${v.nova} já saiu.` : `Você usa a ${v.atual}.`;
    b.textContent = v.nova ? "Atualizar" : "Procurar atualização";
    b.onclick = () => (v.nova ? instala(v) : procura());
  };
  const procura = async () => {
    b.disabled = true;
    b.textContent = "Procurando…";
    const v = await tenta(() => invoke("versao", { agora: true }));
    if (!v) return pinta(await invoke("versao", { agora: false }));
    pinta(v);
    if (!v.nova) d.textContent += " Nenhuma versão nova por enquanto.";
  };
  const instala = async (v) => {
    const perde = emRasc.size ? " O e-mail que você começou a escrever se perde." : "";
    if (!confirm(`Atualizar para a ${v.nova}? O Devito fecha e abre de novo sozinho.${perde}`)) return;
    b.disabled = true;
    b.textContent = "Baixando…";
    aoBaixar = (p) => {
      b.textContent = p < 100 ? `Baixando… ${p}%` : "Instalando…";
    };
    await tenta(() => invoke("atualizar"));
    aoBaixar = null;
    pinta(v);
  };
  tenta(() => invoke("versao", { agora: false })).then((v) => v && pinta(v));
  return e;
}

let aoBaixar = null;

listen("atualizando", (e) => aoBaixar?.(e.payload));
