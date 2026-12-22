/* Conta o que ainda roda: a página não sai da memória com uma tarefa pela metade. */
const PEDIDOS = { n: 0 },
  invoke = (...a) => {
    PEDIDOS.n++;
    return window.__TAURI__.core.invoke(...a).finally(() => PEDIDOS.n--);
  };
const { emit } = window.__TAURI__.event;
/* Guarda cada escuta: o Devito so manda recados depois que todas estiverem prontas. */
const ESCUTAS = [],
  listen = (n, f) => {
    const p = window.__TAURI__.event.listen(n, f);
    ESCUTAS.push(p);
    return p;
  };
/* Cria elementos por texto, nunca por HTML: nada que o usuario digite vira codigo. */
function el(tag, props = {}, ...filhos) {
  const e = document.createElement(tag);
  for (const [k, v] of Object.entries(props)) {
    if (k.startsWith("on")) e.addEventListener(k.slice(2), v);
    else if (k === "style") Object.assign(e.style, v);
    else if (k in e) e[k] = v;
    else e.setAttribute(k, v);
  }
  e.append(...filhos.filter((f) => f != null));
  return e;
}
const $ = (s) => document.querySelector(s);
const tam = (b) => {
  const u = ["B", "KB", "MB", "GB", "TB"];
  let i = 0;
  while (b >= 1024 && i < 4) {
    b /= 1024;
    i++;
  }
  return b.toLocaleString("pt-BR", { maximumFractionDigits: b < 10 && i ? 1 : 0 }) + " " + u[i];
};
const TEMA = {
  cor: "#5b8def",
  modelo: "completa",
  luz: false,
  fundo: "",
  atalhos: ["ajustes", "pc", "tradutor", "gravar", "rotina", "whatsapp", "mapa", "desligar"],
  widgets: { clima: true, pc: true, recado: true },
};
function aplicarTema(t) {
  Object.assign(TEMA, t || {});
  TEMA.atalhos = TEMA.atalhos.filter((x) => x !== "assistente" && x !== "falar");
  /* ja existiram */ document.documentElement.style.setProperty("--ac", TEMA.cor);
  {
    const [r, g, b] = [1, 3, 5]
      .map((i) => parseInt(TEMA.cor.slice(i, i + 2), 16) / 255)
      .map((c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4));
    document.documentElement.style.setProperty(
      "--sobre",
      0.2126 * r + 0.7152 * g + 0.0722 * b > 0.3 ? "#0c1a1c" : "#fff",
    );
  }
  document.body.dataset.modelo = TEMA.modelo;
  document.body.dataset.luz = TEMA.luz;
  window.aoTema?.();
}
invoke("dados_ler", { nome: "tema" }).then(aplicarTema).catch(console.error);
listen("tema", (e) => aplicarTema(e.payload));
const semAcento = (t) =>
  t
    .toLowerCase()
    .normalize("NFD")
    .replace(/[\u0300-\u036f]/g, "")
    .replace(/[.,!?;"]/g, " ")
    .replace(/\s+/g, " ")
    .trim();
