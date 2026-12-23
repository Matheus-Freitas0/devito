/* Aba Conta: uma conta ou uma troca de moeda, escrita do jeito que se fala. Quem calcula e conta.rs. */
const CONTAS = [];
ABAS.conta = [
  "Conta",
  (tela) => {
    const campo = el("input", {
        type: "text",
        className: "conta-c",
        maxLength: 300,
        placeholder: "15% de 230",
        ariaLabel: "Conta ou moeda",
        autocomplete: "off",
        spellcheck: false,
      }),
      res = el("div", { className: "conta-r", role: "status" }),
      det = el("small", { className: "fr" }),
      copia = el("button", { type: "button", className: "pri", textContent: "Copiar", hidden: true }),
      ant = el("div");
    let v = 0,
      t,
      atualR = null;
    const pintaAnt = () =>
      ant.replaceChildren(
        ...(CONTAS.length ? [el("h3", { textContent: "Últimas contas" })] : []),
        ...CONTAS.map((c) =>
          linha(
            c.r.texto,
            c.q,
            bot("Usar", () => poe(c.q)),
          ),
        ),
      );
    const vai = async () => {
      const n = ++v,
        q = campo.value.trim();
      atualR = null;
      copia.hidden = true;
      if (!q) {
        res.textContent = det.textContent = "";
        return;
      }
      try {
        const r = await invoke("conta_fazer", { texto: q });
        if (n !== v) return;
        atualR = { q, r };
        res.textContent = r.texto;
        det.textContent = r.detalhe;
        copia.hidden = false;
      } catch (e) {
        if (n !== v) return;
        // No meio da digitação a conta ainda está pela metade: o aviso fica pequeno, sem assustar.
        res.textContent = "";
        det.textContent = String(e);
      }
    };
    const poe = (q) => {
      campo.value = q;
      campo.focus();
      return vai();
    };
    const usa = () =>
      tenta(async () => {
        clearTimeout(t);
        if (atualR?.q !== campo.value.trim()) await vai();
        if (!atualR) return;
        const c = atualR;
        await invoke("copiar", { texto: c.r.copiar });
        const i = CONTAS.findIndex((x) => x.q === c.q);
        if (i >= 0) CONTAS.splice(i, 1);
        CONTAS.unshift(c);
        CONTAS.splice(6);
        pintaAnt();
        aviso("Copiado: " + c.r.copiar);
      });
    campo.oninput = () => {
      clearTimeout(t);
      t = setTimeout(vai, 180);
    };
    campo.onkeydown = (e) => {
      if (e.key === "Enter") usa();
    };
    copia.onclick = usa;
    tela.append(
      ...cab("Conta", "Escreva a conta ou o valor em outra moeda. Enter copia o resultado. Atalho: Alt+Shift+C."),
      el("div", { className: "cx conta" }, campo, el("div", { className: "conta-l" }, el("div", {}, res, det), copia)),
      el(
        "div",
        { className: "chips" },
        ...["100 usd em reais", "R$ 500 em euro", "15% de 230", "1.299,90 - 10%", "(120 + 80) / 3", "raiz de 144"].map(
          (q) => el("button", { className: "chip", textContent: q, onclick: () => tenta(() => poe(q)) }),
        ),
      ),
      ant,
    );
    pintaAnt();
    const foca = () => campo.focus({ preventScroll: true });
    aoPainel = foca;
    if (painelPronto) foca();
    return () => {
      clearTimeout(t);
      ++v;
      if (aoPainel === foca) aoPainel = null;
    };
  },
];
