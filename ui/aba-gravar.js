/* Aba Gravar: opcoes e ultimas gravacoes. Quem grava e a funcao gravar, em ilha.js. */
const GRAV = { mic: false, som: true, fps: 30, qual: "1080" };

ESCUTAS.push(
  ler("gravar")
    .then((c) => c && Object.assign(GRAV, c))
    .catch(() => {}),
);

ABAS.gravar = [
  "Gravar",
  async (tela) => {
    const b = el("button", { className: "pri grande" }),
      ult = el("div");
    const pinta = () => {
      b.textContent = grav ? "■ Parar a gravação" : "● Gravar a tela";
      b.classList.toggle("rec", !!grav);
    };
    const muda = (x) => {
      Object.assign(GRAV, x);
      tenta(() => salvar("gravar", GRAV));
      opcoes();
    };
    const opc = el("div");
    const opcoes = () =>
      opc.replaceChildren(
        el(
          "label",
          { className: "li" },
          el("div", {}, "Microfone", el("small", { textContent: "Sua voz no vídeo." })),
          el("input", { type: "checkbox", checked: GRAV.mic, onchange: (e) => muda({ mic: e.target.checked }) }),
        ),
        el(
          "label",
          { className: "li" },
          el(
            "div",
            {},
            "Som do PC",
            el("small", { textContent: 'Marque "Compartilhar áudio" na janelinha do Windows.' }),
          ),
          el("input", { type: "checkbox", checked: GRAV.som, onchange: (e) => muda({ som: e.target.checked }) }),
        ),
        el(
          "div",
          { className: "li" },
          el("div", {}, "Quadros por segundo"),
          el(
            "div",
            { className: "seg", style: { margin: 0, width: "180px" } },
            ...[30, 60].map((f) =>
              el("button", {
                className: GRAV.fps === f ? "on" : "",
                textContent: String(f),
                onclick: () => muda({ fps: f }),
              }),
            ),
          ),
        ),
        el(
          "div",
          { className: "li" },
          el(
            "div",
            {},
            "Qualidade",
            el("small", { textContent: "Original grava no tamanho da tela, e o arquivo fica maior." }),
          ),
          el(
            "div",
            { className: "seg", style: { margin: 0, width: "260px" } },
            ...[
              ["720", "720p"],
              ["1080", "1080p"],
              ["original", "Original"],
            ].map(([v, n]) =>
              el("button", {
                className: GRAV.qual === v ? "on" : "",
                textContent: n,
                onclick: () => muda({ qual: v }),
              }),
            ),
          ),
        ),
      );
    const pintaUlt = () =>
      tenta(async () => {
        const l = await invoke("gravacoes");
        ult.replaceChildren(
          ...(l.length
            ? l.map((g) =>
                linha(
                  g.nome,
                  new Date(g.quando).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }) +
                    " · " +
                    tam(g.bytes),
                  el("button", {
                    textContent: "Abrir",
                    onclick: () => tenta(() => invoke("gravacao_abrir", { nome: g.nome })),
                  }),
                ),
              )
            : [el("p", { className: "fr", textContent: "Nenhuma gravação ainda." })]),
        );
      });
    b.onclick = async () => {
      await gravar();
      pinta();
    };
    tela.append(
      ...cab(
        "Gravar a tela",
        "O Windows pergunta o que gravar: a tela inteira, uma janela ou uma aba. Atalho para começar e parar: Alt+Shift+R.",
      ),
      el(
        "div",
        { className: "rot-meio" },
        el("div", { className: "cx" }, opc, el("div", { className: "fm" }, b)),
        el(
          "div",
          { className: "cx" },
          el(
            "div",
            { className: "rot-hl" },
            el("b", { textContent: "Últimas gravações" }),
            el("button", {
              textContent: "Abrir pasta",
              onclick: () => tenta(() => invoke("gravacao_abrir", { nome: null })),
            }),
          ),
          el("small", { className: "fr", textContent: "Salvas em Vídeos › Devito" }),
          ult,
        ),
      ),
    );
    opcoes();
    pinta();
    pintaUlt();
    let era = !!grav;
    const t = setInterval(() => {
      pinta();
      if (era && !grav) setTimeout(pintaUlt, 800);
      era = !!grav;
    }, 1000);
    return () => clearInterval(t);
  },
];
