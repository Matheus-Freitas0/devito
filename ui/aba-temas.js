/* Aba Temas: cor, capsula, atalhos da ilha, fundo do painel e visual do Windows. */
ABAS.temas = [
  "Temas",
  (tela) => {
    const muda = (x) =>
      tenta(async () => {
        const t = { ...TEMA, ...x };
        await salvar("tema", t);
        await emit("tema", t);
      });
    const wds = el("div", { className: "chips" });
    const pintaWds = () => {
      wds.replaceChildren(
        ...[
          ["clima", "Clima"],
          ["pc", "Processador"],
          ["recado", "Recado do Devito"],
        ].map(([id, n]) =>
          el("button", {
            className: "chip" + (TEMA.widgets[id] ? " on" : ""),
            textContent: n,
            onclick: async () => {
              await muda({ widgets: { ...TEMA.widgets, [id]: !TEMA.widgets[id] } });
              pintaWds();
            },
          }),
        ),
      );
    };
    tela.append(
      ...cab("Temas", "Cor, modelo da cápsula, atalhos da ilha e fundo do painel."),
      el(
        "div",
        { className: "li" },
        el("div", { textContent: "Cor de destaque" }),
        el("input", {
          type: "color",
          value: TEMA.cor,
          ariaLabel: "Cor de destaque",
          onchange: (e) => muda({ cor: e.target.value }),
        }),
      ),
      el(
        "div",
        { className: "li" },
        el("div", {}, "Cápsula do topo", el("small", { textContent: "O que aparece com o Devito recolhido." })),
        el(
          "select",
          { ariaLabel: "Modelo da cápsula", onchange: (e) => muda({ modelo: e.target.value }) },
          ...[
            ["completa", "Completa"],
            ["larga", "Completa com data"],
            ["data", "Relógio e data"],
            ["minima", "Só o relógio"],
          ].map(([v, t]) => el("option", { value: v, textContent: t, selected: TEMA.modelo === v })),
        ),
      ),
      el(
        "label",
        { className: "li" },
        el("div", {}, "Luz na borda da ilha", el("small", { textContent: "Um brilho discreto que dá a volta." })),
        el("input", { type: "checkbox", checked: TEMA.luz, onchange: (e) => muda({ luz: e.target.checked }) }),
      ),
      el(
        "div",
        { className: "li" },
        el(
          "div",
          {},
          "Ocultar a ilha",
          el("small", {
            textContent: "Alt+Shift+H oculta e mostra. Também dá pelo ícone do Devito perto do relógio.",
          }),
        ),
        el("button", { textContent: "Ocultar", onclick: () => invoke("barra_mostrar", { sim: false }) }),
      ),
      ...editorAtalhos(muda),
      el("h3", { textContent: "Na ilha também" }),
      wds,
      el("h3", { textContent: "Fundo do painel" }),
      fundos(muda),
      visualWin(),
    );
    pintaWds();
  },
];

function fundos(muda) {
  const cx = el("div", { className: "at" }),
    marca = (id) => [...cx.children].forEach((b) => b.classList.toggle("on", b.dataset.id === id));
  const arq = el("input", {
    type: "file",
    accept: "image/*",
    hidden: true,
    onchange: () =>
      tenta(async () => {
        const f = arq.files[0];
        if (!f) return;
        const b = await createImageBitmap(f),
          e = Math.min(1, 1920 / b.width),
          c = el("canvas", { width: b.width * e, height: b.height * e });
        c.getContext("2d").drawImage(b, 0, 0, c.width, c.height);
        await salvar("fundo", c.toDataURL("image/jpeg", 0.85));
        await muda({ fundo: "minha" });
        marca("minha");
      }),
  });
  cx.append(
    ...Object.entries(FUNDOS).map(([id, g]) =>
      el("button", {
        className: "fd",
        "data-id": id,
        ariaLabel: "Fundo " + (id || "liso"),
        style: { backgroundImage: g },
        onclick: async () => {
          await muda({ fundo: id });
          marca(id);
        },
      }),
    ),
    el("button", { className: "fd", "data-id": "minha", textContent: "Minha imagem", onclick: () => arq.click() }),
  );
  marca(TEMA.fundo);
  return el("div", {}, cx, arq);
}

/* Atalhos da ilha em Temas: arrastar para ordenar, X para tirar, clicar embaixo para colocar. */
function editorAtalhos(muda) {
  const grade = el("div", { className: "ordem", role: "list", ariaLabel: "Atalhos na ilha" }),
    resto = el("div", { className: "chips" }),
    info = el("p", { className: "fr" });
  const lista = () => TEMA.atalhos.filter((id) => ATALHOS[id]);
  const grava = async (l, foco) => {
    TEMA.atalhos = l;
    pinta();
    if (foco) grade.querySelector(`[data-id="${foco}"]`)?.focus();
    await muda({ atalhos: l });
  };
  const peca = (id) => {
    const [nome, ic] = ATALHOS[id];
    const p = el(
      "div",
      {
        className: "at-b peca",
        tabIndex: 0,
        role: "listitem",
        "data-id": id,
        ariaLabel: `${nome}. Use as setas para mudar de lugar.`,
        onkeydown: (e) => {
          const d = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -4, ArrowDown: 4 }[e.key],
            l = lista(),
            i = l.indexOf(id);
          if (e.key === "Delete") {
            e.preventDefault();
            return grava(l.filter((x) => x !== id));
          }
          if (!d || e.target !== p) return;
          e.preventDefault();
          const j = i + d;
          if (j < 0 || j >= l.length) return;
          l.splice(i, 1);
          l.splice(j, 0, id);
          grava(l, id);
        },
      },
      icone(ic),
      nome,
      el("button", {
        className: "tira",
        textContent: "×",
        title: "Tirar da ilha",
        ariaLabel: "Tirar " + nome,
        onpointerdown: (e) => e.stopPropagation(),
        onclick: () => grava(lista().filter((x) => x !== id)),
      }),
    );
    p.addEventListener("pointerdown", (e) => {
      if (e.button) return;
      e.preventDefault();
      p.focus();
      const antes = lista().join();
      let x0 = e.clientX,
        y0 = e.clientY,
        puxou = false;
      const move = (ev) => {
        if (!puxou && Math.hypot(ev.clientX - x0, ev.clientY - y0) < 5) return;
        puxou = true;
        p.classList.add("puxando");
        p.style.transform = "";
        const alvo = [...grade.children].find((o) => {
          if (o === p) return false;
          const r = o.getBoundingClientRect();
          return ev.clientX > r.left && ev.clientX < r.right && ev.clientY > r.top && ev.clientY < r.bottom;
        });
        if (alvo) {
          const v = p.getBoundingClientRect(),
            t = [...grade.children];
          t.indexOf(alvo) > t.indexOf(p) ? alvo.after(p) : alvo.before(p);
          const n = p.getBoundingClientRect();
          x0 += n.left - v.left;
          y0 += n.top - v.top;
        }
        p.style.transform = `translate(${ev.clientX - x0}px,${ev.clientY - y0}px) scale(1.06)`;
      };
      const solta = () => {
        window.removeEventListener("pointermove", move);
        window.removeEventListener("pointerup", solta);
        window.removeEventListener("pointercancel", solta);
        p.classList.remove("puxando");
        p.style.transform = "";
        const l = [...grade.children].map((o) => o.dataset.id);
        if (l.join() !== antes) grava(l, id);
      };
      /* na janela, porque trocar a peca de lugar solta a captura do mouse */ window.addEventListener(
        "pointermove",
        move,
      );
      window.addEventListener("pointerup", solta);
      window.addEventListener("pointercancel", solta);
    });
    return p;
  };
  const pinta = () => {
    const l = lista();
    grade.replaceChildren(...l.map(peca));
    info.textContent =
      l.length >= 8
        ? "A ilha está cheia, com 8. Tire um para colocar outro:"
        : `Clique para colocar na ilha (cabem mais ${8 - l.length}):`;
    resto.replaceChildren(
      ...Object.entries(ATALHOS)
        .filter(([id]) => !l.includes(id))
        .map(([id, [n]]) =>
          el("button", {
            className: "chip",
            textContent: "+ " + n,
            disabled: l.length >= 8,
            onclick: () => grava([...l, id]),
          }),
        ),
    );
  };
  pinta();
  return [
    el("h3", { textContent: "Atalhos da ilha" }),
    el("p", {
      className: "fr",
      textContent: "Arraste para mudar a ordem. É assim que eles aparecem ao passar o mouse na cápsula.",
    }),
    grade,
    info,
    resto,
  ];
}

/** Opções de visual do Windows na aba Temas. Mudam na hora, só para o usuário atual. */
function visualWin() {
  const c = el("div");
  tenta(() => invoke("windows_visual")).then(
    (v) =>
      v &&
      c.replaceChildren(
        ...[
          ["escuro", "Modo escuro", "Explorador, apps e menus escuros."],
          ["transparencia", "Transparência", "Efeito de vidro do Windows."],
          ["cor_barra", "Cor na barra e no Iniciar", "Usa a cor de destaque do Windows na barra de tarefas."],
          ["centro", "Ícones no centro", "Barra de tarefas com os ícones no meio, como vem no Windows 11."],
        ].map(([id, t, s]) =>
          el(
            "label",
            { className: "li" },
            el("div", {}, t, el("small", { textContent: s })),
            el("input", {
              type: "checkbox",
              checked: v[id],
              onchange: (e) => tenta(() => invoke("windows_visual_definir", { opcao: id, ligado: e.target.checked })),
            }),
          ),
        ),
      ),
  );
  return el("div", {}, el("h3", { textContent: "Visual do Windows" }), c);
}
