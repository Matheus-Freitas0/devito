/* Aba Modo jogo: preparar o PC e abrir os jogos da Steam. */
ABAS.jogo = [
  "Modo jogo",
  async (tela) => {
    const dev = el("div", { className: "cx" }),
      modo = el("div", { className: "cx" }),
      plano = el("div", { className: "cx" }),
      progs = el("div"),
      jogos = el("div", { className: "gr" });
    const pintaModo = () =>
      tenta(async () => {
        const a = (await invoke("ajustes_lista")).find((x) => x.id === "modojogo");
        if (!a) return modo.remove();
        modo.replaceChildren(
          el("div", { className: "fr", textContent: "Modo de Jogo do Windows" }),
          el("div", { className: "n", textContent: a.feito ? "Ligado" : "Desligado" }),
          el("small", { className: "fr", textContent: "O Windows dá prioridade ao jogo aberto." }),
          el(
            "div",
            { className: "seg" },
            a.feito
              ? a.pode_voltar
                ? el("button", {
                    textContent: "Desligar",
                    onclick: () => tenta(() => invoke("ajuste_voltar", { id: "modojogo" })).then(pintaModo),
                  })
                : el("span", { className: "fr", textContent: "Já vinha ligado no Windows." })
              : el("button", {
                  className: "on",
                  textContent: "Ligar",
                  onclick: () => tenta(() => invoke("ajuste_aplicar", { id: "modojogo" })).then(pintaModo),
                }),
          ),
        );
      });
    const pintaDev = () =>
      tenta(async () => {
        const v = await invoke("jogo_ligado");
        dev.replaceChildren(
          el("div", { className: "fr", textContent: "Modo jogo do Devito" }),
          el("div", { className: "n", textContent: v ? "Ligado" : "Desligado" }),
          el("small", {
            className: "fr",
            textContent: "Alto desempenho e ilha escondida. Ao desligar, volta tudo como estava.",
          }),
          el(
            "div",
            { className: "seg" },
            el("button", {
              className: v ? "" : "on",
              textContent: v ? "Desligar" : "Ligar",
              onclick: () =>
                tenta(() => invoke("jogo", { ligar: !v })).then(() => {
                  pintaDev();
                  tenta(() => invoke("energia_plano")).then(pintaPlano);
                }),
            }),
          ),
        );
      });
    const pintaPlano = (p) =>
      plano.replaceChildren(
        el("div", { className: "fr", textContent: "Plano de energia" }),
        el("div", {
          className: "n",
          textContent:
            { desempenho: "Desempenho", equilibrado: "Equilibrado", economia: "Economia" }[p] || "Personalizado",
        }),
        el("small", { className: "fr", textContent: "Desempenho deixa o PC mais rápido e gasta mais energia." }),
        el(
          "div",
          { className: "seg" },
          ...[
            ["desempenho", "Desempenho"],
            ["equilibrado", "Equilibrado"],
            ["economia", "Economia"],
          ].map(([id, n]) =>
            el("button", {
              className: p === id ? "on" : "",
              textContent: n,
              onclick: () =>
                tenta(async () => {
                  await invoke("energia_definir", { plano: id });
                  pintaPlano(id);
                }),
            }),
          ),
        ),
      );
    const pintaProgs = () =>
      tenta(async () => {
        const l = (await invoke("pc_programas")).filter((p) => !p.protegido).slice(0, 8);
        progs.replaceChildren(
          ...l.map((p) =>
            linha(
              p.nome,
              tam(p.memoria) + " de memória" + (p.partes > 1 ? ` · ${p.partes} janelas e partes` : ""),
              el("button", {
                textContent: "Fechar",
                onclick: async (e) => {
                  if (!confirm(`Fechar ${p.nome} por inteiro? O que não foi salvo nele se perde.`)) return;
                  e.target.disabled = true;
                  await tenta(() => invoke("programa_fechar", { exe: p.exe, forcar: true }));
                  pintaProgs();
                },
              }),
            ),
          ),
        );
      });
    tela.append(
      ...cab("Modo jogo", "Deixe o PC pronto antes de jogar: menos programas abertos, mais desempenho."),
      el("div", { className: "gr" }, dev, modo, plano),
      el("h3", { textContent: "Fechar antes de jogar" }),
      el("p", { className: "fr", textContent: "Os programas que mais ocupam memória agora." }),
      progs,
      el("h3", { textContent: "Seus jogos da Steam" }),
      jogos,
    );
    pintaDev();
    pintaModo();
    tenta(() => invoke("energia_plano")).then(pintaPlano);
    pintaProgs();
    tenta(() => invoke("jogos_steam")).then((l) =>
      jogos.replaceChildren(
        ...(l?.length
          ? l.map((j) =>
              el(
                "div",
                { className: "cx" },
                el("b", { textContent: j.nome }),
                el(
                  "div",
                  { className: "seg" },
                  el("button", {
                    className: "on",
                    textContent: "Jogar",
                    onclick: () => tenta(() => invoke("jogo_abrir", { id: j.id })),
                  }),
                ),
              ),
            )
          : [el("p", { className: "fr", textContent: "Não encontrei jogos da Steam neste PC." })]),
      ),
    );
    const t = setInterval(pintaProgs, 5000);
    return () => clearInterval(t);
  },
];
