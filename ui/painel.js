/* A base do painel: avisos, dados guardados, pecas que as abas usam e a troca de aba. */
const palco = $("#tela");
let atual,
  sair = () => {},
  ultimo = null,
  tAviso;
function aviso(t) {
  if (modo !== "painel") return invoke("notificar", { titulo: "Devito", texto: String(t) }).catch(console.error);
  const a = $("#aviso");
  a.textContent = String(t);
  a.classList.add("on");
  clearTimeout(tAviso);
  tAviso = setTimeout(() => a.classList.remove("on"), Math.max(5000, String(t).length * 60));
}
/* Um aviso da ilha que chegou com o painel aberto por cima dela. */
listen("avisar", (e) => aviso(e.payload));
const tenta = async (f) => {
  try {
    return await f();
  } catch (e) {
    aviso(e.message || e);
  }
};
const ler = (nome) => invoke("dados_ler", { nome }),
  salvar = (nome, valor) => invoke("dados_salvar", { nome, valor });
/* Para as abas que gravam de volta o que leram. Se um arquivo nao abre, a aba explica em vez de aparecer vazia: vazia, a primeira
   mudanca gravaria por cima do que a pessoa tinha. Devolve null quando nao deu. */
async function lerParaMudar(tela, id, ...nomes) {
  const l = await Promise.allSettled(nomes.map(ler)),
    ruins = nomes.filter((_, i) => l[i].status === "rejected");
  if (!ruins.length) return l.map((x) => x.value);
  const zera = async () => {
    if (!confirm("Começar do zero? O arquivo com problema fica guardado na pasta de dados do Devito.")) return;
    for (const n of ruins) await salvar(n, null);
    ir(id);
  };
  tela.append(
    ...cab(ABAS[id][0], "Não consegui abrir o que estava guardado aqui. Nada foi apagado."),
    ...l.filter((x) => x.status === "rejected").map((x) => el("p", { textContent: String(x.reason) })),
    el(
      "div",
      { className: "fm" },
      bot("Tentar de novo", () => ir(id), true),
      bot("Começar do zero", zera),
    ),
  );
  return null;
}
const cab = (t, s) => [el("h2", { textContent: t }), el("p", { className: "fr", textContent: s })];
const cartao = (t) => {
  const n = el("div", { className: "n", textContent: "–" }),
    d = el("small", { className: "fr" }),
    b = el("i");
  return {
    e: el(
      "div",
      { className: "cx" },
      el("div", { className: "fr", textContent: t }),
      n,
      d,
      el("div", { className: "br" }, b),
    ),
    set(v, x, p) {
      n.textContent = v;
      d.textContent = x;
      b.style.width = Math.min(100, p) + "%";
    },
  };
};

const HIST = [],
  SIS = invoke("sistema_info").catch(() => ({}));
const FUNDOS = {
  "": "none",
  noite: "linear-gradient(160deg,#1d3070,#141c2e 55%,#0f4a56)",
  mata: "linear-gradient(160deg,#175540,#132420 60%,#41561f)",
  brasa: "linear-gradient(160deg,#743021,#231a1f 60%,#583a14)",
  vinho: "linear-gradient(160deg,#6b1f57,#211829 60%,#352a72)",
};
const veu = (g) => "linear-gradient(rgba(14,15,18,.72),rgba(14,15,18,.72))," + g;
window.aoTema = async () => {
  let g = FUNDOS[TEMA.fundo];
  if (TEMA.fundo === "minha") {
    const i = await tenta(() => ler("fundo"));
    g = i ? veu(`url("${i}")`) : "none";
  }
  const c = $("#casca");
  c.style.backgroundImage = g && g !== "none" ? g : "";
  window.aoTemaIlha?.();
};

/* Uma linha com titulo, explicacao e botoes. */
const linha = (t, s, ...b) =>
  el("div", { className: "li" }, el("div", {}, t, s ? el("small", { textContent: s }) : null), ...b);

const bot = (t, f, pri) =>
  el("button", {
    type: "button",
    className: pri ? "pri" : "",
    textContent: t,
    onclick: async (e) => {
      const b = e.currentTarget;
      b.disabled = true;
      await tenta(f);
      b.disabled = false;
    },
  });

/* As abas, na ordem em que aparecem. Cada uma fica no arquivo aba-<nome>.js, que preenche [titulo, montar]. */
const ABAS = Object.fromEntries(
  [
    "geral",
    "pc",
    "ajustes",
    "rotina",
    "jogo",
    "mapa",
    "temas",
    "gravar",
    "hoje",
    "conta",
    "copias",
    "tradutor",
    "social",
    "correio",
    "avisos",
    "menu",
    "mais",
  ].map((id) => [id, null]),
);

let aoPc = null,
  vez = 0;
listen("pc", (e) => {
  ultimo = e.payload;
  aoPc?.(ultimo);
});
async function ir(id) {
  const v = ++vez;
  sair();
  sair = () => {};
  aoPc = null;
  atual = id;
  const tela = el("section");
  palco.replaceChildren(tela);
  [...$("#nav").children].forEach((b) => b.setAttribute("aria-selected", b.dataset.id === id));
  $("main").scrollTop = 0;
  const f = await ABAS[id][1](tela);
  if (v === vez) sair = f || (() => {});
  else f?.();
}
const montar = () => {
  $("#nav").append(
    ...Object.entries(ABAS).map(([id, [n]]) =>
      el(
        "button",
        { role: "tab", title: n, ariaLabel: n, "data-id": id, onclick: () => ir(id) },
        icone(id),
        el("span", { textContent: n }),
      ),
    ),
  );
  let l;
  try {
    l = JSON.parse(localStorage.getItem("lugar"));
  } catch {
    /* primeira vez */
  }
  if (l?.soc === "instagram") socQual = l.soc;
  atual = ABAS[l?.aba] ? l.aba : "geral";
};
