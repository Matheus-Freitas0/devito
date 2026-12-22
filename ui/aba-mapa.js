/* Aba Mapa mental: cartoes que se arrastam e se ligam. */
ABAS.mapa = [
  "Mapa mental",
  async (tela) => {
    const lido = await lerParaMudar(tela, "mapa", "mapa");
    if (!lido) return;
    const m = lido[0] || { nos: [], ligas: [] },
      svg = document.createElementNS("http://www.w3.org/2000/svg", "svg"),
      area = el("div", { id: "mapa" }, svg);
    let sel = null,
      t;
    const grava = () => {
      clearTimeout(t);
      t = setTimeout(() => tenta(() => salvar("mapa", m)), 400);
    };
    const linhas = () =>
      svg.replaceChildren(
        ...m.ligas.map(([a, b]) => {
          const p = m.nos.find((n) => n.id === a),
            q = m.nos.find((n) => n.id === b),
            s = document.createElementNS(svg.namespaceURI, "line");
          for (const [k, v] of Object.entries({
            x1: p.x + 60,
            y1: p.y + 20,
            x2: q.x + 60,
            y2: q.y + 20,
            stroke: "var(--ac)",
            "stroke-width": 2,
          }))
            s.setAttribute(k, v);
          return s;
        }),
      );
    const desenha = () => {
      area.replaceChildren(
        svg,
        ...m.nos.map((n) => {
          const tx = el("div", {
              contentEditable: "plaintext-only",
              textContent: n.texto,
              oninput: (e) => {
                n.texto = e.target.textContent;
                grava();
              },
            }),
            c = el(
              "div",
              { className: "no" + (sel === n.id ? " on" : ""), style: { left: n.x + "px", top: n.y + "px" } },
              tx,
            );
          c.addEventListener("pointerdown", (e) => {
            if (e.target === tx && sel === n.id) return;
            const dx = e.clientX - n.x,
              dy = e.clientY - n.y;
            let moveu = false;
            c.setPointerCapture(e.pointerId);
            c.onpointermove = (v) => {
              moveu = true;
              n.x = Math.max(0, v.clientX - dx);
              n.y = Math.max(0, v.clientY - dy);
              c.style.left = n.x + "px";
              c.style.top = n.y + "px";
              linhas();
            };
            c.onpointerup = () => {
              c.onpointermove = c.onpointerup = null;
              if (moveu) return grava();
              if (sel && sel !== n.id) {
                const k = m.ligas.findIndex((l) => l.includes(sel) && l.includes(n.id));
                k < 0 ? m.ligas.push([sel, n.id]) : m.ligas.splice(k, 1);
                sel = null;
                grava();
              } else sel = n.id;
              desenha();
            };
          });
          return c;
        }),
      );
      linhas();
    };
    tela.append(
      ...cab(
        "Mapa mental",
        "Clique num cartão e depois em outro para ligar ou desligar os dois. Clique de novo no selecionado para escrever.",
      ),
      el(
        "div",
        { className: "fm" },
        el("button", {
          className: "pri",
          textContent: "Novo cartão",
          onclick: () => {
            m.nos.push({
              id: Date.now(),
              x: 40 + (m.nos.length % 6) * 60,
              y: 40 + (m.nos.length % 6) * 50,
              texto: "Nova ideia",
            });
            grava();
            desenha();
          },
        }),
        el("button", {
          textContent: "Apagar selecionado",
          onclick: () => {
            if (!sel) return aviso("Clique num cartão primeiro.");
            m.nos = m.nos.filter((n) => n.id !== sel);
            m.ligas = m.ligas.filter((l) => !l.includes(sel));
            sel = null;
            grava();
            desenha();
          },
        }),
      ),
      area,
    );
    desenha();
  },
];
