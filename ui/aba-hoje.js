/* Aba Hoje: clima, cotacoes e noticias. */
const TEMPO = (c) =>
  c === 0
    ? "Céu limpo"
    : c <= 3
      ? "Nuvens"
      : c <= 48
        ? "Neblina"
        : c <= 57
          ? "Garoa"
          : c <= 67
            ? "Chuva"
            : c <= 77
              ? "Neve"
              : c <= 82
                ? "Pancadas de chuva"
                : c <= 86
                  ? "Neve"
                  : "Tempestade";

/* Desenhos coloridos da aba Hoje, feitos para o Devito. Textos fixos daqui, nunca da internet. */
const desenho = (cls, d) => {
  const s = document.createElementNS("http://www.w3.org/2000/svg", "svg");
  s.setAttribute("viewBox", "0 0 48 48");
  s.setAttribute("class", cls);
  s.setAttribute("aria-hidden", "true");
  s.innerHTML = d;
  return s;
};

const CEU = (() => {
  const raios = (x, y, r) =>
    [...Array(8)]
      .map((_, k) => {
        const a = (k * Math.PI) / 4,
          p = (d) => (x + Math.cos(a) * d).toFixed(1) + " " + (y + Math.sin(a) * d).toFixed(1);
        return `M${p(r + 3.5)}L${p(r + 7)}`;
      })
      .join("");
  const sol = (x, y, r) =>
    `<circle cx="${x}" cy="${y}" r="${r}" fill="#ffc53d"/><path d="${raios(x, y, r)}" stroke="#ffc53d" stroke-width="2.6" stroke-linecap="round"/>`;
  const lua = '<path d="M31 6a13 13 0 1 0 11 19A14 14 0 0 1 31 6z" fill="#c9d4f5"/>',
    nuvem = (y, cor) =>
      `<path transform="translate(0 ${y})" d="M14 36a8 8 0 0 1-.6-16A11 11 0 0 1 34.5 18.5 8.8 8.8 0 0 1 35 36z" fill="${cor}"/>`;
  const gotas = (xs, h) =>
    `<path d="${xs.map((x) => `M${x} 36l-${h / 3} ${h}`).join("")}" stroke="#4aa8ff" stroke-width="2.8" stroke-linecap="round"/>`;
  return {
    sol: sol(24, 24, 9),
    lua: '<path d="M29 7a17 17 0 1 0 13 24A18 18 0 0 1 29 7z" fill="#c9d4f5"/>',
    solnuvem: sol(32, 16, 7) + nuvem(3, "#dfe4ee"),
    luanuvem: lua + nuvem(3, "#dfe4ee"),
    nuvem: nuvem(-5, "#8f99ad").replace("translate(0", "translate(6") + nuvem(2, "#dfe4ee"),
    neblina:
      nuvem(-9, "#dfe4ee") +
      '<path d="M9 33h30M13 39h22M18 45h12" stroke="#aab4c8" stroke-width="2.8" stroke-linecap="round"/>',
    garoa: nuvem(-5, "#dfe4ee") + gotas([17, 25, 33], 4),
    chuva: nuvem(-7, "#c3cbda") + gotas([16, 24, 32], 9),
    neve:
      nuvem(-7, "#dfe4ee") +
      '<g fill="#bfe3ff"><circle cx="15" cy="36" r="2.2"/><circle cx="24" cy="39" r="2.2"/><circle cx="33" cy="36" r="2.2"/><circle cx="19" cy="44" r="2.2"/><circle cx="29" cy="44" r="2.2"/></g>',
    raio:
      nuvem(-7, "#a9b3c6") +
      '<path d="M26 25l-8 11h6l-2 10 9-13h-6l3-8z" fill="#ffc53d"/>' +
      '<path d="M13 35l-2 6M37 35l-2 6" stroke="#4aa8ff" stroke-width="2.8" stroke-linecap="round"/>',
  };
})();

const qualCeu = (c, noite) =>
  c === 0
    ? noite
      ? "lua"
      : "sol"
    : c <= 2
      ? noite
        ? "luanuvem"
        : "solnuvem"
      : c === 3
        ? "nuvem"
        : c <= 48
          ? "neblina"
          : c <= 57
            ? "garoa"
            : c <= 67
              ? "chuva"
              : c <= 77
                ? "neve"
                : c <= 82
                  ? "chuva"
                  : c <= 86
                    ? "neve"
                    : "raio";

const icTempo = (c, noite) => desenho("ic-cx", CEU[qualCeu(c, noite)]);

const MOEDAS = {
  BTC: [
    "#f7931a",
    '<path d="M19 14v20M19 14h7a4.8 4.8 0 0 1 0 9.700H19M26 23.700a5.1 5.1 0 0 1 0 10.300H19M15.5 14H19M15.5 34H19M21.5 10.500V14M26 10.500V14M21.5 34v3.500M26 34v3.5"/>',
  ],
  EUR: ["#3b6fe0", '<path d="M32 15.500a10 10 0 1 0 0 17M14 21.500h13M14 26.500h12"/>'],
  USD: [
    "#2fa566",
    '<path d="M30.5 18.500c-.8-2.6-3.2-4-6.5-4-3.7 0-6.5 1.7-6.5 4.7 0 6.3 13.5 3.2 13.5 9.6 0 3-3 4.7-7 4.7-3.7 0-6.3-1.6-7-4.500M24 10.500v27"/>',
  ],
};

const icMoeda = (m) => {
  const [cor, d] = MOEDAS[m] || ["#6b7280", '<path d="M16 20h16M16 28h16"/>'];
  return desenho(
    "ic-cx",
    `<circle cx="24" cy="24" r="21" fill="${cor}"/><g fill="none" stroke="#fff" stroke-width="3" stroke-linecap="round" stroke-linejoin="round">${d}</g>`,
  );
};

const variou = (v) =>
  el(
    "small",
    { className: "fr" },
    v ? el("b", { className: v > 0 ? "subiu" : "caiu", textContent: v > 0 ? "▲ " : "▼ " }) : null,
    v.toLocaleString("pt-BR") + "% hoje",
  );

ABAS.hoje = [
  "Hoje",
  async (tela) => {
    const cl = el("div"),
      co = el("div", { className: "gr" }),
      no = el("div"),
      cid = el("input", { type: "text", placeholder: "Sua cidade", ariaLabel: "Cidade" }),
      tm = el("input", { type: "text", placeholder: "Tema das notícias (opcional)", ariaLabel: "Tema" });
    const verClima = async () => {
      const c = await ler("cidade");
      if (!c)
        return cl.replaceChildren(el("p", { className: "fr", textContent: "Escolha sua cidade para ver o clima." }));
      const v = await invoke("clima", { lat: c.lat, lon: c.lon });
      cl.replaceChildren(
        el(
          "div",
          { className: "gr" },
          el(
            "div",
            { className: "cx com-ic" },
            icTempo(v.current.weather_code, v.current.is_day === 0),
            el("div", { className: "fr", textContent: c.nome }),
            el("div", { className: "n", textContent: Math.round(v.current.temperature_2m) + "°" }),
            el("small", {
              className: "fr",
              textContent: `${TEMPO(v.current.weather_code)}, sensação de ${Math.round(v.current.apparent_temperature)}°`,
            }),
          ),
          ...v.daily.time.slice(1).map((d, i) =>
            el(
              "div",
              { className: "cx com-ic" },
              icTempo(v.daily.weather_code[i + 1]),
              el("div", {
                className: "fr",
                textContent: new Date(d + "T12:00").toLocaleDateString("pt-BR", { weekday: "long" }),
              }),
              el("div", {
                className: "n",
                textContent: `${Math.round(v.daily.temperature_2m_max[i + 1])}° / ${Math.round(v.daily.temperature_2m_min[i + 1])}°`,
              }),
              el("small", {
                className: "fr",
                textContent: `${TEMPO(v.daily.weather_code[i + 1])}, chuva ${v.daily.precipitation_probability_max[i + 1] ?? 0}%`,
              }),
            ),
          ),
        ),
      );
    };
    const verNot = async () => {
      const l = await invoke("noticias", { tema: tm.value });
      no.replaceChildren(
        ...l.map((n) =>
          linha(
            n.titulo,
            n.fonte,
            bot("Ler", () => invoke("link_abrir", { url: n.link })),
          ),
        ),
      );
    };
    tela.append(
      el("h2", { textContent: "Hoje" }),
      el(
        "form",
        {
          className: "fm",
          onsubmit: (e) => {
            e.preventDefault();
            tenta(async () => {
              const l = await invoke("cidade_buscar", { nome: cid.value });
              if (!l.length) throw "Não achei essa cidade.";
              cl.replaceChildren(
                ...l.map((c) =>
                  linha(
                    c.nome,
                    [c.regiao, c.pais].filter(Boolean).join(", "),
                    bot("Escolher", async () => {
                      await salvar("cidade", c);
                      await verClima();
                    }),
                  ),
                ),
              );
            });
          },
        },
        cid,
        el("button", { textContent: "Buscar cidade" }),
      ),
      cl,
      el("h3", { textContent: "Cotações" }),
      co,
      el("h3", { textContent: "Notícias" }),
      el(
        "form",
        {
          className: "fm",
          onsubmit: (e) => {
            e.preventDefault();
            tenta(verNot);
          },
        },
        tm,
        el("button", { textContent: "Buscar notícias" }),
      ),
      no,
    );
    tenta(verClima);
    tenta(verNot);
    tenta(async () => {
      const l = await invoke("cotacoes");
      co.replaceChildren(
        ...l.map((c) =>
          el(
            "div",
            { className: "cx com-ic" },
            icMoeda(c.moeda),
            el("div", { className: "fr", textContent: c.nome.split("/")[0] }),
            el("div", {
              className: "n",
              textContent: Number(c.valor).toLocaleString("pt-BR", { style: "currency", currency: "BRL" }),
            }),
            variou(Number(c.variacao)),
          ),
        ),
      );
    });
  },
];
