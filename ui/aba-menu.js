/* Aba Menu do mouse: a roda de verdade, para arrastar, tirar e colocar. */
ABAS.menu = [
  "Menu do mouse",
  async (tela) => {
    const a = await tenta(() => invoke("menu_acoes"));
    if (!a) return;
    const lido = await lerParaMudar(tela, "menu", "menu");
    if (!lido) return;
    const c = { lugares: {}, versos: {}, programas: [], ...lido[0] },
      MAX = 8;
    let lug = "pasta",
      lado = 0,
      icones = {};
    const LUGS = [
      ["pasta", "Numa pasta"],
      ["navegador", "No navegador"],
      ["mesa", "Na área de trabalho"],
      ["outro", "Em outros programas"],
    ];
    const seg = el("div", { className: "seg mr-lug" }),
      segL = el("div", { className: "seg mr-lado" }),
      palcoR = el("div", { className: "mr-roda" }),
      resto = el("div", { className: "chips" }),
      info = el("p", { className: "fr" }),
      progs = el("div");
    const nome = (id) => a.todas.find((t) => t.id === id)?.nome ?? c.programas.find((p) => "prog:" + p.id === id)?.nome;
    const onde = () => (lado ? c.versos : c.lugares);
    const lista = () => (onde()[lug] || (lado ? a.verso : a.padrao)[lug]).filter((id) => nome(id));
    const grava = async (l) => {
      if (l) onde()[lug] = l;
      pinta();
      await tenta(() => salvar("menu", c));
    };
    const poe = (id) => {
      const l = lista();
      if (l.length >= MAX) return aviso("A roda está cheia, com 8. Tire um antes.");
      return grava([...l, id]);
    };
    const tira = (id) => {
      const l = lista();
      if (!lado && l.length <= 2) return aviso("Deixe pelo menos dois na frente da roda.");
      return grava(l.filter((x) => x !== id));
    };
    const roda = () => {
      let l = lista();
      const r = desenhaRoda(
        l.map((id) => ({ id, nome: nome(id) })),
        icones,
        [el("small", { className: "fr", textContent: "Arraste para trocar de lugar" })],
      );
      r.classList.add("editor");
      const pecas = Object.fromEntries([...r.querySelectorAll(".ri")].map((p) => [p.dataset.id, p])),
        arruma = (menos) =>
          l.forEach((id, k) => {
            if (id !== menos) Object.assign(pecas[id].style, lugarNaRoda(k, l.length));
          });
      for (const id of l) {
        const p = pecas[id];
        p.tabIndex = 0;
        p.setAttribute("role", "button");
        p.setAttribute("aria-label", `${nome(id)}. Setas mudam de lugar, Delete tira.`);
        p.append(
          el("button", {
            type: "button",
            className: "tira",
            textContent: "×",
            title: "Tirar da roda",
            ariaLabel: "Tirar " + nome(id),
            tabIndex: -1,
            onpointerdown: (e) => e.stopPropagation(),
            onclick: () => tira(id),
          }),
        );
        p.onkeydown = async (e) => {
          if (e.key === "Delete") {
            e.preventDefault();
            return tira(id);
          }
          const d = { ArrowLeft: -1, ArrowUp: -1, ArrowRight: 1, ArrowDown: 1 }[e.key];
          if (!d) return;
          e.preventDefault();
          const i = l.indexOf(id),
            j = (i + d + l.length) % l.length,
            n = [...l];
          n.splice(i, 1);
          n.splice(j, 0, id);
          const g = grava(n);
          palcoR.querySelector(`[data-id="${id}"]`)?.focus();
          await g;
        };
        p.onpointerdown = (e) => {
          if (e.button) return;
          e.preventDefault();
          p.focus();
          const de = [...l],
            x0 = e.clientX,
            y0 = e.clientY;
          let puxou = false;
          const move = (ev) => {
            if (!puxou && Math.hypot(ev.clientX - x0, ev.clientY - y0) < 5) return;
            puxou = true;
            p.classList.add("puxando");
            const q = r.getBoundingClientRect(),
              x = ev.clientX - q.left,
              y = ev.clientY - q.top;
            p.style.left = x + "px";
            p.style.top = y + "px";
            if (Math.hypot(x - RODA.lado / 2, y - RODA.lado / 2) < 40) return;
            const j = naDirecao(x - RODA.lado / 2, y - RODA.lado / 2, l.length),
              i = de.indexOf(id);
            if (l[j] === id) return;
            l = [...de];
            [l[i], l[j]] = [l[j], l[i]];
            arruma(id);
          };
          const solta = (ev) => {
            if (ev.type === "pointerup") move(ev);
            else l = de;
            for (const [ev, f] of [
              ["pointermove", move],
              ["pointerup", solta],
              ["pointercancel", solta],
            ])
              window.removeEventListener(ev, f);
            p.classList.remove("puxando");
            arruma();
            if (l.join() !== de.join()) grava(l);
          };
          for (const [ev, f] of [
            ["pointermove", move],
            ["pointerup", solta],
            ["pointercancel", solta],
          ])
            window.addEventListener(ev, f);
        };
      }
      return r;
    };
    const pinta = () => {
      const l = lista();
      seg.replaceChildren(
        ...LUGS.map(([k, n]) =>
          el("button", {
            className: k === lug ? "on" : "",
            textContent: n,
            onclick: () => {
              lug = k;
              pinta();
            },
          }),
        ),
      );
      palcoR.replaceChildren(roda());
      segL.replaceChildren(
        ...["Frente", "Verso"].map((n, k) =>
          el("button", {
            className: k === lado ? "on" : "",
            textContent: n,
            onclick: () => {
              lado = k;
              pinta();
            },
          }),
        ),
      );
      info.textContent =
        l.length >= MAX
          ? "A roda está cheia, com 8. Tire um no × para colocar outro:"
          : `Clique para colocar (cabem mais ${MAX - l.length}):`;
      resto.replaceChildren(
        ...[...a.todas, ...c.programas.map((p) => ({ id: "prog:" + p.id, nome: p.nome }))]
          .filter((i) => !l.includes(i.id))
          .map((i) =>
            el(
              "button",
              { className: "chip mr-chip", disabled: l.length >= MAX, onclick: () => poe(i.id) },
              iconeRoda(i.id, i.nome, icones[i.id]),
              i.nome,
            ),
          ),
      );
      progs.replaceChildren(
        ...c.programas.map((p) =>
          linha(
            p.nome,
            p.caminho,
            bot("Remover", () => {
              c.programas = c.programas.filter((x) => x !== p);
              for (const g of [c.lugares, c.versos]) for (const k in g) g[k] = g[k].filter((x) => x !== "prog:" + p.id);
              return grava();
            }),
          ),
        ),
      );
    };
    const busca = async () => {
      if (!c.programas.length) return;
      icones = (await tenta(() => invoke("menu_icones", { ids: c.programas.map((p) => "prog:" + p.id) }))) || {};
      pinta();
    };
    const junta = async (n, caminho) => {
      if (c.programas.some((p) => p.caminho === caminho)) return aviso("Esse já está na lista.");
      const id = Date.now();
      c.programas.push({ id, nome: n.slice(0, 24), caminho });
      const l = lista(),
        cabe = l.length < MAX;
      await grava(cabe ? [...l, "prog:" + id] : null);
      aviso(cabe ? "Colocado na roda." : "Guardado. Tire um da roda para ele entrar.");
      await busca();
    };
    /* A janela de escolha do Windows tira o foco da ilha; ela espera aberta. */
    const escolhe = async (pasta) => {
      segura = true;
      try {
        const r = await invoke("menu_escolher", { pasta });
        if (r) await junta(...r);
      } finally {
        setTimeout(() => (segura = false), 500);
      }
    };
    const nm = el("input", { type: "text", placeholder: "Nome", ariaLabel: "Nome do site", maxLength: 24 }),
      ur = el("input", { type: "text", placeholder: "https://…", ariaLabel: "Endereço do site" });
    tela.append(
      ...cab(
        "Menu do mouse",
        "Segure Alt+Q, aponte e solte. Ou toque Alt+Q e clique. A roda muda conforme o lugar onde você está, e tem dois lados: gire a rodinha do mouse sobre as opções para virar.",
      ),
      seg,
      el(
        "div",
        { className: "mr" },
        el("div", {}, segL, palcoR),
        el(
          "div",
          {},
          info,
          resto,
          el(
            "div",
            { className: "fm" },
            bot("Adicionar programa", () => escolhe(false)),
            bot("Adicionar pasta", () => escolhe(true)),
            bot("Voltar ao padrão", () => {
              delete c.lugares[lug];
              delete c.versos[lug];
              return grava();
            }),
          ),
        ),
      ),
      el("h3", { textContent: "Seus programas, pastas e sites" }),
      progs,
      el(
        "form",
        {
          className: "fm",
          onsubmit: (e) => {
            e.preventDefault();
            let u;
            try {
              u = new URL(ur.value.trim());
            } catch {
              /* cai no aviso */
            }
            if (!nm.value.trim() || u?.protocol !== "https:")
              return aviso("Escreva um nome e um endereço que comece com https://.");
            tenta(() => junta(nm.value.trim(), u.href));
            nm.value = ur.value = "";
          },
        },
        nm,
        ur,
        el("button", { textContent: "Adicionar site" }),
      ),
    );
    pinta();
    busca();
  },
];
