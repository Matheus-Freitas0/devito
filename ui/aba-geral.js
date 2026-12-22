/* Aba Visao geral: hora, uso do PC, plano de energia e dicas. */
ABAS.geral = [
  "Visão geral",
  (tela) => {
    const h = el("div", { id: "hora" }),
      dia = el("p", { className: "fr" }),
      ola = el("span", { className: "ola", textContent: "Olá" }),
      chips = el("div", { className: "chips" });
    let nAj = null,
      sis = {},
      dica = 0;
    const peq = (t) => {
      const n = el("div", { className: "n", textContent: "–" }),
        x = el("small", { className: "fr" });
      return {
        e: el("div", { className: "cx" }, el("div", { className: "fr", textContent: t }), n, x),
        set(v, d) {
          n.textContent = v;
          x.textContent = d;
        },
      };
    };
    const cpu = peq("Processador"),
      mem = peq("Memória"),
      aj = peq("Ajustes"),
      gb = el("b"),
      ga = el("div", { className: "gauge" }, gb);
    const plano = el("div", { className: "n", style: { fontSize: "20px" }, textContent: "–" }),
      seg = el("div", { className: "seg" });
    const pintaPlano = (p) => {
      plano.textContent =
        { desempenho: "Desempenho", equilibrado: "Equilibrado", economia: "Economia" }[p] || "Personalizado";
      seg.replaceChildren(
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
      );
    };
    const dt = el("div"),
      dn = el("small", { className: "fr" }),
      pintaDica = () => {
        dt.textContent = DICAS[dica % DICAS.length];
        dn.textContent = (dica % DICAS.length) + 1 + "/" + DICAS.length;
      };
    const anel = el(
        "div",
        { className: "anel" },
        el("div", {}, el("b", { textContent: "–" }), el("small", { className: "fr", textContent: "livres" })),
      ),
      disco = el("div"),
      barras = el("div", { className: "barras" }),
      pico = el("small", { className: "fr" });
    tenta(async () => {
      nAj = await invoke("ajustes_lista");
      pinta(ultimo);
    });
    tenta(async () => pintaPlano(await invoke("energia_plano")));
    SIS.then((x) => {
      sis = x;
      rel();
      pinta(ultimo);
    });
    tela.append(
      el(
        "div",
        { className: "geral" },
        el(
          "div",
          { className: "heroi" },
          ola,
          h,
          dia,
          chips,
          el("img", { className: "masc", src: "img/devito-terno.webp", alt: "" }),
        ),
        el(
          "div",
          { className: "lado" },
          cpu.e,
          aj.e,
          mem.e,
          el("div", { className: "cx" }, el("div", { className: "fr", textContent: "Saúde do PC" }), ga),
          el(
            "div",
            { className: "cx larga" },
            el("div", { className: "fr", textContent: "Plano de energia" }),
            plano,
            seg,
          ),
          el(
            "div",
            { className: "cx larga" },
            el(
              "div",
              { className: "dica" },
              el("img", { src: "img/devito-moletom.webp", alt: "" }),
              el("div", {}, el("div", { className: "fr", textContent: "Dicas do Devito" }), dt),
            ),
            el(
              "div",
              { className: "fm", style: { margin: "8px 0 0", justifyContent: "space-between" } },
              dn,
              el("button", {
                textContent: "Próxima",
                onclick: () => {
                  dica++;
                  pintaDica();
                },
              }),
            ),
          ),
        ),
      ),
      el(
        "div",
        { className: "baixo" },
        el(
          "div",
          { className: "cx" },
          el("h3", { style: { margin: "0 0 10px" }, textContent: "Armazenamento" }),
          el("div", { style: { display: "flex", gap: "16px", alignItems: "center" } }, anel, disco),
        ),
        el(
          "div",
          { className: "cx" },
          el(
            "div",
            { style: { display: "flex", justifyContent: "space-between", alignItems: "center" } },
            el("div", {}, el("h3", { style: { margin: 0 }, textContent: "Processador" }), pico),
            el("button", { textContent: "Ver no PC", onclick: () => ir("pc") }),
          ),
          barras,
        ),
      ),
    );
    const rel = () => {
      const d = new Date(),
        hr = d.getHours();
      h.textContent = d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
      dia.textContent = d.toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" });
      ola.textContent =
        (hr < 12 ? "Bom dia" : hr < 18 ? "Boa tarde" : "Boa noite") + (sis.usuario ? ", " + sis.usuario : "");
    };
    const pinta = (s) => {
      if (!s) return;
      const d = s.discos[0],
        up = Math.floor(s.ligado_seg / 60),
        m = (s.mem_usada / s.mem_total) * 100;
      cpu.set(Math.round(s.cpu) + "%", s.cpu > 80 ? "alto agora" : "normal");
      mem.set(Math.round(m) + "%", tam(s.mem_usada) + " de " + tam(s.mem_total));
      if (nAj) {
        const f = nAj.filter((a) => a.feito).length,
          n = Math.round((f / nAj.length) * 60 + (!d || d.livre / d.total > 0.15 ? 20 : 5) + (m < 85 ? 20 : 8));
        aj.set(f + " de " + nAj.length, "ajustes feitos");
        ga.style.setProperty("--v", n);
        gb.textContent = n;
      }
      if (d) {
        anel.style.setProperty("--v", Math.round((1 - d.livre / d.total) * 100));
        anel.querySelector("b").textContent = tam(d.livre);
        disco.replaceChildren(
          el("b", { textContent: d.nome }),
          el("div", { className: "fr", textContent: "de " + tam(d.total) }),
          ...s.discos
            .slice(1, 3)
            .map((x) => el("div", { className: "fr", textContent: x.nome + " " + tam(x.livre) + " livres" })),
        );
      }
      chips.replaceChildren(
        ...[
          [s.cpu_nome, "Processador"],
          [sis.gpu, "Vídeo"],
          [sis.windows, "Sistema"],
          [`ligado há ${Math.floor(up / 60)} h ${up % 60} min`, ""],
          [tam(s.baixando) + "/s", "Internet"],
        ]
          .filter(([v]) => v)
          .map(([v, t]) =>
            el("span", { className: "chip" }, el("b", { textContent: v }), t ? el("small", { textContent: t }) : null),
          ),
      );
      const mx = Math.max(...HIST, 1),
        h40 = [...Array(Math.max(0, 40 - HIST.length)).fill(null), ...HIST];
      barras.replaceChildren(
        ...h40.map((v, i) =>
          el("i", {
            className: i === 39 ? "ul" : "",
            style: { height: Math.min(100, v || 0) + "%", opacity: v === null ? 0.35 : 1 },
            title: v === null ? "" : Math.round(v) + "%",
          }),
        ),
      );
      pico.textContent = HIST.length ? "pico de " + Math.round(mx) + "% nos últimos " + HIST.length * 2 + " s" : "";
    };
    rel();
    pintaDica();
    pinta(ultimo);
    aoPc = pinta;
    const t = setInterval(rel, 1000),
      t2 = setInterval(() => {
        dica++;
        pintaDica();
      }, 12000);
    return () => {
      clearInterval(t);
      clearInterval(t2);
    };
  },
];
