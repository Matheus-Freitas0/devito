/* Aba Rotina: habitos, calendario e lembretes. */
const z2 = (n) => String(n).padStart(2, "0");

const diaDe = (d) => `${d.getFullYear()}-${z2(d.getMonth() + 1)}-${z2(d.getDate())}`;

const somaDias = (d, n) => {
  const x = new Date(d);
  x.setDate(x.getDate() + n);
  return x;
};

const SEMANA = ["D", "S", "T", "Q", "Q", "S", "S"];

/** Dias seguidos com "fui", contando de hoje (ou de ontem, se hoje ainda não foi marcado). */
function sequencia(h) {
  let d = new Date(),
    n = 0;
  if (h.marcas[diaDe(d)] !== "fui") d = somaDias(d, -1);
  while (h.marcas[diaDe(d)] === "fui") {
    n++;
    d = somaDias(d, -1);
  }
  return n;
}

function recorde(h) {
  const dias = Object.keys(h.marcas)
    .filter((k) => h.marcas[k] === "fui")
    .sort();
  let m = 0,
    n = 0,
    ant = null;
  for (const k of dias) {
    n = ant && diaDe(somaDias(new Date(ant + "T12:00"), 1)) === k ? n + 1 : 1;
    m = Math.max(m, n);
    ant = k;
  }
  return m;
}

/** Segunda a domingo da semana de hoje. */
const semanaAtual = () => {
  const h = new Date(),
    s = somaDias(h, -((h.getDay() + 6) % 7));
  return [...Array(7)].map((_, i) => somaDias(s, i));
};

ABAS.rotina = [
  "Rotina",
  async (tela) => {
    const lido = await lerParaMudar(tela, "rotina", "rotina", "habitos");
    if (!lido) return;
    const lem = lido[0] || [],
      hab = lido[1] || [];
    let mes = new Date(),
      sel = diaDe(new Date());
    mes.setDate(1);
    const topo = el("div", { className: "rot-topo" }),
      habs = el("div", { className: "rot-habs" }),
      cal = el("div", { className: "cx rot-cal" }),
      dia = el("div", { className: "cx rot-dia" }),
      lista = el("div");
    const grava = async () => {
      await tenta(() => Promise.all([salvar("rotina", lem), salvar("habitos", hab)]));
      pinta();
    };
    const marca = (h, k, v) => {
      if (h.marcas[k] === v) delete h.marcas[k];
      else h.marcas[k] = v;
      grava();
    };
    const pinta = () => {
      const hoje = diaDe(new Date()),
        sem = semanaAtual().map(diaDe),
        ult7 = [...Array(7)].map((_, i) => diaDe(somaDias(new Date(), -i)));
      const feitos = hab.reduce((s, h) => s + ult7.filter((k) => h.marcas[k] === "fui").length, 0),
        meta = hab.reduce((s, h) => s + h.meta, 0);
      const lemFeitos = lem.filter((i) => i.feito && i.quando && Date.now() - i.quando < 7 * 864e5).length,
        pct = meta ? Math.min(100, Math.round((feitos / meta) * 100)) : 0;
      const prox = lem
        .filter((i) => !i.feito && i.quando && i.quando > Date.now())
        .sort((a, b) => a.quando - b.quando)[0];
      const deHoje = lem.filter((i) => i.quando && diaDe(new Date(i.quando)) === hoje);
      topo.replaceChildren(
        el(
          "div",
          { className: "cx" },
          el("div", { className: "fr", textContent: "Resumo dos últimos 7 dias" }),
          el("div", { className: "rot-anel", style: { "--p": pct } }, el("b", { textContent: pct + "%" })),
          el("small", {
            className: "fr",
            textContent: `${feitos} de ${meta} nos hábitos · ${lemFeitos} lembretes feitos`,
          }),
        ),
        el(
          "div",
          { className: "cx" },
          el("div", { className: "fr", textContent: "Próximo lembrete" }),
          el("div", {
            className: "n",
            textContent: prox
              ? new Date(prox.quando).toLocaleString("pt-BR", {
                  weekday: "short",
                  hour: "2-digit",
                  minute: "2-digit",
                })
              : "Nada marcado",
          }),
          el("small", { className: "fr", textContent: prox ? prox.texto : "Crie um lembrete aqui embaixo." }),
        ),
        el(
          "div",
          { className: "cx" },
          el("div", { className: "fr", textContent: "Hoje" }),
          el("div", {
            className: "n",
            textContent: new Date().toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" }),
          }),
          ...(deHoje.length
            ? deHoje.map((i) =>
                el("small", {
                  className: "fr",
                  style: { display: "block", textDecoration: i.feito ? "line-through" : "" },
                  textContent:
                    new Date(i.quando).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" }) +
                    " · " +
                    i.texto,
                }),
              )
            : [el("small", { className: "fr", textContent: "Nada neste dia." })]),
        ),
      );
      const nomeH = el("input", {
        type: "text",
        placeholder: "Novo hábito: academia, ler, beber água…",
        maxLength: 40,
        required: true,
      });
      habs.replaceChildren(
        ...hab.map((h) => {
          const nsem = sem.filter((k) => h.marcas[k] === "fui").length;
          return el(
            "div",
            { className: "cx rot-hab" },
            el(
              "div",
              { className: "rot-hl" },
              el("b", { textContent: h.nome }),
              el("button", {
                className: "x",
                title: "Apagar hábito",
                ariaLabel: "Apagar " + h.nome,
                textContent: "×",
                onclick: () => {
                  if (confirm(`Apagar o hábito "${h.nome}" e as marcações dele?`)) {
                    hab.splice(hab.indexOf(h), 1);
                    grava();
                  }
                },
              }),
            ),
            el(
              "div",
              { className: "rot-hl" },
              el("span", { className: "fr", textContent: "Meta por semana" }),
              el(
                "span",
                { className: "rot-meta" },
                el("button", {
                  textContent: "−",
                  ariaLabel: "Diminuir meta",
                  onclick: () => {
                    h.meta = Math.max(1, h.meta - 1);
                    grava();
                  },
                }),
                el("b", { textContent: h.meta + "x" }),
                el("button", {
                  textContent: "+",
                  ariaLabel: "Aumentar meta",
                  onclick: () => {
                    h.meta = Math.min(7, h.meta + 1);
                    grava();
                  },
                }),
              ),
            ),
            el(
              "div",
              { className: "rot-sem" },
              ...sem.map((k, i) => el("i", { className: h.marcas[k] || "", title: k, "data-d": "STQQSSD"[i] })),
            ),
            el(
              "div",
              { className: "rot-hl" },
              el("span", {
                className: "fr",
                textContent: `${nsem}/${h.meta} na semana · sequência ${sequencia(h)} · recorde ${recorde(h)}`,
              }),
            ),
            el(
              "div",
              { className: "seg" },
              el("button", {
                className: h.marcas[hoje] === "fui" ? "on" : "",
                textContent: "Fui hoje",
                onclick: () => marca(h, hoje, "fui"),
              }),
              el("button", {
                className: h.marcas[hoje] === "faltei" ? "on falta" : "",
                textContent: "Faltei",
                onclick: () => marca(h, hoje, "faltei"),
              }),
            ),
          );
        }),
        el(
          "form",
          {
            className: "cx rot-hab rot-novo",
            onsubmit: (e) => {
              e.preventDefault();
              hab.push({ id: Date.now(), nome: nomeH.value.trim(), meta: 3, marcas: {} });
              grava();
            },
          },
          el("b", { textContent: "Novo hábito" }),
          el("small", { className: "fr", textContent: "Marque todo dia se foi ou faltou e acompanhe a sequência." }),
          nomeH,
          el("button", { className: "pri", textContent: "Criar hábito" }),
        ),
      );
      // Calendário do mês, com pontos para hábitos e lembretes.
      const ini = somaDias(mes, -mes.getDay()),
        dias = [...Array(42)].map((_, i) => somaDias(ini, i));
      cal.replaceChildren(
        el(
          "div",
          { className: "rot-hl" },
          el("b", { textContent: "Calendário" }),
          el(
            "span",
            { className: "rot-meta" },
            el("button", {
              textContent: "‹",
              ariaLabel: "Mês anterior",
              onclick: () => {
                mes.setMonth(mes.getMonth() - 1);
                pinta();
              },
            }),
            el("span", { textContent: mes.toLocaleDateString("pt-BR", { month: "long", year: "numeric" }) }),
            el("button", {
              textContent: "›",
              ariaLabel: "Próximo mês",
              onclick: () => {
                mes.setMonth(mes.getMonth() + 1);
                pinta();
              },
            }),
          ),
        ),
        el(
          "div",
          { className: "rot-grade" },
          ...SEMANA.map((d) => el("span", { className: "fr", textContent: d })),
          ...dias.map((d) => {
            const k = diaDe(d),
              fui = hab.some((h) => h.marcas[k] === "fui"),
              falta = hab.some((h) => h.marcas[k] === "faltei"),
              tem = lem.some((i) => i.quando && diaDe(new Date(i.quando)) === k);
            return el(
              "button",
              {
                className: [
                  "dia",
                  d.getMonth() !== mes.getMonth() ? "fora" : "",
                  k === hoje ? "hoje" : "",
                  k === sel ? "sel" : "",
                ].join(" "),
                ariaLabel: d.toLocaleDateString("pt-BR"),
                onclick: () => {
                  sel = k;
                  pinta();
                },
              },
              String(d.getDate()),
              el(
                "span",
                { className: "pts" },
                fui ? el("i", { className: "fui" }) : null,
                falta ? el("i", { className: "faltei" }) : null,
                tem ? el("i", { className: "lem" }) : null,
              ),
            );
          }),
        ),
        el(
          "div",
          { className: "rot-leg fr" },
          el("span", {}, el("i", { className: "fui" }), "Fui"),
          el("span", {}, el("i", { className: "faltei" }), "Faltei"),
          el("span", {}, el("i", { className: "lem" }), "Lembrete"),
        ),
      );
      const sd = new Date(sel + "T12:00"),
        lemDia = lem.filter((i) => i.quando && diaDe(new Date(i.quando)) === sel);
      dia.replaceChildren(
        el("b", { textContent: sd.toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" }) }),
        ...hab.map((h) =>
          el(
            "div",
            { className: "rot-hl" },
            el("span", { textContent: h.nome }),
            el(
              "span",
              { className: "seg", style: { margin: 0 } },
              el("button", {
                className: h.marcas[sel] === "fui" ? "on" : "",
                textContent: "Fui",
                onclick: () => marca(h, sel, "fui"),
              }),
              el("button", {
                className: h.marcas[sel] === "faltei" ? "on falta" : "",
                textContent: "Faltei",
                onclick: () => marca(h, sel, "faltei"),
              }),
            ),
          ),
        ),
        ...(lemDia.length
          ? lemDia.map((i) =>
              el("small", {
                className: "fr",
                style: { display: "block" },
                textContent:
                  new Date(i.quando).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" }) +
                  " · " +
                  i.texto,
              }),
            )
          : [
              el("small", {
                className: "fr",
                textContent: hab.length
                  ? "Sem lembretes neste dia."
                  : "Sem lembretes neste dia. Crie um hábito para marcar os dias.",
              }),
            ]),
      );
      lista.replaceChildren(
        ...(lem.length
          ? [...lem]
              .sort((a, b) => a.feito - b.feito || (a.quando || 9e15) - (b.quando || 9e15))
              .map((i) =>
                el(
                  "label",
                  { className: "li" },
                  el("input", {
                    type: "checkbox",
                    checked: i.feito,
                    onchange: () => {
                      i.feito = !i.feito;
                      grava();
                    },
                  }),
                  el(
                    "div",
                    { style: { opacity: i.feito ? 0.5 : 1 } },
                    i.texto,
                    el("small", {
                      textContent: i.quando
                        ? new Date(i.quando).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" })
                        : "Sem horário",
                    }),
                  ),
                  el("button", {
                    textContent: "Apagar",
                    onclick: (e) => {
                      e.preventDefault();
                      lem.splice(lem.indexOf(i), 1);
                      grava();
                    },
                  }),
                ),
              )
          : [el("p", { className: "fr", textContent: "Nenhum lembrete ainda." })]),
      );
    };
    const tx = el("input", {
        type: "text",
        placeholder: "O que você precisa lembrar?",
        required: true,
        maxLength: 200,
      }),
      q = el("input", { type: "datetime-local", ariaLabel: "Data e hora" });
    tela.append(
      ...cab("Rotina", "Hábitos, calendário e lembretes. Tudo fica só neste PC."),
      topo,
      el("h3", { textContent: "Hábitos" }),
      habs,
      el("div", { className: "rot-meio" }, cal, dia),
      el("h3", { textContent: "Lembretes" }),
      el(
        "form",
        {
          className: "fm",
          onsubmit: (e) => {
            e.preventDefault();
            lem.push({
              id: Date.now(),
              texto: tx.value.trim(),
              quando: q.value ? new Date(q.value).getTime() : null,
              feito: false,
            });
            tx.value = q.value = "";
            grava();
          },
        },
        tx,
        q,
        el("button", { className: "pri", textContent: "Adicionar" }),
      ),
      lista,
    );
    pinta();
  },
];
