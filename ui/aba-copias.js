/* Aba Copiados: os ultimos textos copiados. A lista mora na memoria do Devito (copias.rs); so os fixados vao para o disco. */
let aoCopiar = null;
listen("copias", () => aoCopiar?.());
ABAS.copias = [
  "Copiados",
  (tela) => {
    const busca = el("input", { type: "text", placeholder: "Procurar no que você copiou", ariaLabel: "Procurar" }),
      lista = el("div", { className: "copias" }),
      liga = el("button", { type: "button" }),
      limpa = el("button", { type: "button", textContent: "Limpar" });
    let v = 0;
    const quando = (t) => {
      const d = new Date(t),
        h = d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
      return d.toDateString() === new Date().toDateString()
        ? h
        : d.toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" }) + ", " + h;
    };
    const usa = (c) =>
      tenta(async () => {
        await invoke("copia_usar", { id: c.id });
        // Fecha para a pessoa já colar onde estava.
        recolher();
      });
    const muda = (cmd, args) => async (e) => {
      e.stopPropagation();
      await tenta(() => invoke(cmd, args));
      pinta();
    };
    const pinta = async () => {
      const n = ++v,
        l = await tenta(() => invoke("copias_lista", { busca: busca.value }));
      if (!l || n !== v) return;
      liga.textContent = l.ligada ? "Parar de guardar" : "Voltar a guardar";
      liga.className = l.ligada ? "" : "pri";
      liga.onclick = muda("copias_ligar", { ligada: !l.ligada });
      limpa.disabled = !l.itens.some((c) => !c.fixa);
      lista.replaceChildren(
        ...l.itens.map((c) =>
          el(
            "div",
            { className: "copia" + (c.fixa ? " fixa" : "") },
            el(
              "button",
              { className: "copia-t", title: "Copiar de novo", onclick: () => usa(c) },
              el("span", { textContent: c.texto }),
              el("small", {
                className: "fr",
                textContent: quando(c.quando) + (c.letras > 400 ? ` · ${c.letras.toLocaleString("pt-BR")} letras` : ""),
              }),
            ),
            el(
              "button",
              {
                className: "copia-b",
                title: c.fixa ? "Desafixar" : "Fixar",
                ariaLabel: c.fixa ? "Desafixar" : "Fixar",
                ariaPressed: String(c.fixa),
                onclick: muda("copia_fixar", { id: c.id, fixa: !c.fixa }),
              },
              icone("fixar"),
            ),
            el(
              "button",
              {
                className: "copia-b",
                title: "Apagar",
                ariaLabel: "Apagar",
                onclick: muda("copia_apagar", { id: c.id }),
              },
              icone("fechar"),
            ),
          ),
        ),
      );
      if (!l.itens.length)
        lista.append(
          el("p", {
            className: "fr",
            textContent: l.total
              ? "Nada com essas palavras."
              : l.ligada
                ? "Copie um texto em qualquer programa e ele aparece aqui."
                : "O Devito não está guardando o que você copia.",
          }),
        );
    };
    busca.oninput = pinta;
    limpa.onclick = muda("copias_limpar", {});
    tela.append(
      ...cab(
        "Copiados",
        "Os últimos 50 textos que você copiou. Clique em um para copiar de novo e depois cole com Ctrl+V. Atalho: Alt+Shift+V.",
      ),
      el("div", { className: "fm" }, busca, limpa, liga),
      lista,
      el("p", {
        className: "fr",
        style: { marginTop: "14px" },
        textContent:
          "A lista fica só na memória e some quando o Devito fecha. Os fixados ficam guardados neste PC. Senhas copiadas de um gerenciador de senhas não entram; uma senha copiada de outro lugar entra, e você pode apagar.",
      }),
    );
    pinta();
    aoCopiar = pinta;
    return () => (aoCopiar = null);
  },
];
