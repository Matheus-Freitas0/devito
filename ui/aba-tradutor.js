/* Aba Tradutor. O Alt+T deixa em paraTraduzir o texto selecionado. */
let paraTraduzir = "";

ABAS.tradutor = [
  "Tradutor",
  (tela) => {
    const a = el("textarea", {
        rows: 5,
        maxLength: 500,
        value: paraTraduzir,
        ariaLabel: "Texto",
        style: { width: "100%" },
      }),
      s = el("div", { className: "cx", style: { whiteSpace: "pre-wrap", userSelect: "text", minHeight: "80px" } }),
      L = [
        ["pt-BR", "Português"],
        ["en", "Inglês"],
        ["es", "Espanhol"],
      ],
      op = (v) => el("select", {}, ...L.map(([k, n]) => el("option", { value: k, textContent: n, selected: k === v }))),
      de = op("en"),
      pa = op("pt-BR");
    /* Os dois lados nunca ficam iguais: escolher o idioma do outro lado troca os dois. */
    let par = [de.value, pa.value],
      pronto = false;
    const guarda = () => (par = [de.value, pa.value]);
    de.onchange = () => {
      if (de.value === pa.value) pa.value = par[0];
      guarda();
    };
    pa.onchange = () => {
      if (pa.value === de.value) de.value = par[1];
      guarda();
    };
    const inverte = () => {
      [de.value, pa.value] = [pa.value, de.value];
      guarda();
      if (pronto) [a.value, s.textContent] = [s.textContent.slice(0, 500), a.value];
    };
    const vai = async () => {
      pronto = false;
      s.textContent = "Traduzindo…";
      try {
        s.textContent = await invoke("traduzir", { texto: a.value, de: de.value, para: pa.value });
        pronto = true;
      } catch (e) {
        s.textContent = String(e);
      }
    };
    tela.append(
      ...cab(
        "Tradutor",
        "Selecione um texto em qualquer programa e aperte Alt+T. O trecho é enviado ao serviço MyMemory; não use com senhas ou dados pessoais.",
      ),
      el(
        "div",
        { className: "fm" },
        el(
          "div",
          { className: "idiomas" },
          "De",
          de,
          el(
            "button",
            {
              type: "button",
              className: "inverte",
              title: "Inverter os idiomas",
              ariaLabel: "Inverter os idiomas",
              onclick: inverte,
            },
            icone("inverter"),
          ),
          "para",
          pa,
        ),
      ),
      a,
      el(
        "div",
        { className: "fm" },
        bot("Traduzir", vai, true),
        bot("Significado", async () => {
          pronto = false;
          s.textContent = await invoke("significado", { palavra: a.value });
        }),
      ),
      s,
    );
    if (paraTraduzir) {
      paraTraduzir = "";
      vai();
    }
  },
];
