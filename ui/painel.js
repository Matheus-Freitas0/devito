const palco = $("#tela"); let atual, sair = () => {}, ultimo = null, tAviso;
function aviso(t) { if (modo !== "painel") return invoke("notificar", { titulo: "Devito", texto: String(t) }).catch(console.error); const a = $("#aviso"); a.textContent = String(t); a.classList.add("on"); clearTimeout(tAviso); tAviso = setTimeout(() => a.classList.remove("on"), Math.max(5000, String(t).length * 60)); }
const tenta = async (f) => { try { return await f(); } catch (e) { aviso(e.message || e); } };
const ler = (nome) => invoke("dados_ler", { nome }), salvar = (nome, valor) => invoke("dados_salvar", { nome, valor });
const cab = (t, s) => [el("h2", { textContent: t }), el("p", { className: "fr", textContent: s })];
const cartao = (t) => { const n = el("div", { className: "n", textContent: "–" }), d = el("small", { className: "fr" }), b = el("i"); return { e: el("div", { className: "cx" }, el("div", { className: "fr", textContent: t }), n, d, el("div", { className: "br" }, b)), set(v, x, p) { n.textContent = v; d.textContent = x; b.style.width = Math.min(100, p) + "%"; } }; };

const HIST = [], SIS = invoke("sistema_info").catch(() => ({}));
const FUNDOS = { "": "none", noite: "linear-gradient(160deg,#1d3070,#141c2e 55%,#0f4a56)", mata: "linear-gradient(160deg,#175540,#132420 60%,#41561f)", brasa: "linear-gradient(160deg,#743021,#231a1f 60%,#583a14)", vinho: "linear-gradient(160deg,#6b1f57,#211829 60%,#352a72)" };
const veu = (g) => "linear-gradient(rgba(14,15,18,.72),rgba(14,15,18,.72))," + g;
window.aoTema = async () => { let g = FUNDOS[TEMA.fundo]; if (TEMA.fundo === "minha") { const i = await tenta(() => ler("fundo")); g = i ? veu(`url("${i}")`) : "none"; } const c = $("#casca"); c.style.backgroundImage = g && g !== "none" ? g : ""; window.aoTemaIlha?.(); };
function fundos(muda) {
  const cx = el("div", { className: "at" }), marca = (id) => [...cx.children].forEach((b) => b.classList.toggle("on", b.dataset.id === id));
  const arq = el("input", { type: "file", accept: "image/*", hidden: true, onchange: () => tenta(async () => {
    const f = arq.files[0]; if (!f) return; const b = await createImageBitmap(f), e = Math.min(1, 1920 / b.width), c = el("canvas", { width: b.width * e, height: b.height * e }); c.getContext("2d").drawImage(b, 0, 0, c.width, c.height);
    await salvar("fundo", c.toDataURL("image/jpeg", 0.85)); await muda({ fundo: "minha" }); marca("minha");
  }) });
  cx.append(...Object.entries(FUNDOS).map(([id, g]) => el("button", { className: "fd", "data-id": id, ariaLabel: "Fundo " + (id || "liso"), style: { backgroundImage: g }, onclick: async () => { await muda({ fundo: id }); marca(id); } })), el("button", { className: "fd", "data-id": "minha", textContent: "Minha imagem", onclick: () => arq.click() })); marca(TEMA.fundo);
  return el("div", {}, cx, arq);
}
const ABAS = {
  geral: ["Visão geral", (tela) => {
    const h = el("div", { id: "hora" }), dia = el("p", { className: "fr" }), ola = el("span", { className: "ola", textContent: "Olá" }), chips = el("div", { className: "chips" });
    let nAj = null, sis = {}, dica = 0;
    const peq = (t) => { const n = el("div", { className: "n", textContent: "–" }), x = el("small", { className: "fr" }); return { e: el("div", { className: "cx" }, el("div", { className: "fr", textContent: t }), n, x), set(v, d) { n.textContent = v; x.textContent = d; } }; };
    const cpu = peq("Processador"), mem = peq("Memória"), aj = peq("Ajustes"), gb = el("b"), ga = el("div", { className: "gauge" }, gb);
    const plano = el("div", { className: "n", style: { fontSize: "20px" }, textContent: "–" }), seg = el("div", { className: "seg" });
    const pintaPlano = (p) => { plano.textContent = { desempenho: "Desempenho", equilibrado: "Equilibrado", economia: "Economia" }[p] || "Personalizado"; seg.replaceChildren(...[["desempenho", "Desempenho"], ["equilibrado", "Equilibrado"], ["economia", "Economia"]].map(([id, n]) => el("button", { className: p === id ? "on" : "", textContent: n, onclick: () => tenta(async () => { await invoke("energia_definir", { plano: id }); pintaPlano(id); }) }))); };
    const dt = el("div"), dn = el("small", { className: "fr" }), pintaDica = () => { dt.textContent = DICAS[dica % DICAS.length]; dn.textContent = (dica % DICAS.length) + 1 + "/" + DICAS.length; };
    const anel = el("div", { className: "anel" }, el("div", {}, el("b", { textContent: "–" }), el("small", { className: "fr", textContent: "livres" }))), disco = el("div"), barras = el("div", { className: "barras" }), pico = el("small", { className: "fr" });
    tenta(async () => { nAj = await invoke("ajustes_lista"); pinta(ultimo); }); tenta(async () => pintaPlano(await invoke("energia_plano")));
    SIS.then((x) => { sis = x; rel(); pinta(ultimo); });
    tela.append(el("div", { className: "geral" },
      el("div", { className: "heroi" }, ola, h, dia, chips, el("img", { className: "masc", src: "img/devito-terno.webp", alt: "" })),
      el("div", { className: "lado" }, cpu.e, aj.e, mem.e, el("div", { className: "cx" }, el("div", { className: "fr", textContent: "Saúde do PC" }), ga),
        el("div", { className: "cx larga" }, el("div", { className: "fr", textContent: "Plano de energia" }), plano, seg),
        el("div", { className: "cx larga" }, el("div", { className: "dica" }, el("img", { src: "img/devito-moletom.webp", alt: "" }), el("div", {}, el("div", { className: "fr", textContent: "Dicas do Devito" }), dt)), el("div", { className: "fm", style: { margin: "8px 0 0", justifyContent: "space-between" } }, dn, el("button", { textContent: "Próxima", onclick: () => { dica++; pintaDica(); } }))))),
      el("div", { className: "baixo" },
        el("div", { className: "cx" }, el("h3", { style: { margin: "0 0 10px" }, textContent: "Armazenamento" }), el("div", { style: { display: "flex", gap: "16px", alignItems: "center" } }, anel, disco)),
        el("div", { className: "cx" }, el("div", { style: { display: "flex", justifyContent: "space-between", alignItems: "center" } }, el("div", {}, el("h3", { style: { margin: 0 }, textContent: "Processador" }), pico), el("button", { textContent: "Ver no PC", onclick: () => ir("pc") })), barras)));
    const rel = () => { const d = new Date(), hr = d.getHours(); h.textContent = d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" }); dia.textContent = d.toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" }); ola.textContent = (hr < 12 ? "Bom dia" : hr < 18 ? "Boa tarde" : "Boa noite") + (sis.usuario ? ", " + sis.usuario : ""); };
    const pinta = (s) => {
      if (!s) return; const d = s.discos[0], up = Math.floor(s.ligado_seg / 60), m = (s.mem_usada / s.mem_total) * 100;
      cpu.set(Math.round(s.cpu) + "%", s.cpu > 80 ? "alto agora" : "normal"); mem.set(Math.round(m) + "%", tam(s.mem_usada) + " de " + tam(s.mem_total));
      if (nAj) { const f = nAj.filter((a) => a.feito).length, n = Math.round((f / nAj.length) * 60 + (!d || d.livre / d.total > 0.15 ? 20 : 5) + (m < 85 ? 20 : 8)); aj.set(f + " de " + nAj.length, "ajustes feitos"); ga.style.setProperty("--v", n); gb.textContent = n; }
      if (d) { anel.style.setProperty("--v", Math.round((1 - d.livre / d.total) * 100)); anel.querySelector("b").textContent = tam(d.livre); disco.replaceChildren(el("b", { textContent: d.nome }), el("div", { className: "fr", textContent: "de " + tam(d.total) }), ...s.discos.slice(1, 3).map((x) => el("div", { className: "fr", textContent: x.nome + " " + tam(x.livre) + " livres" }))); }
      chips.replaceChildren(...[[s.cpu_nome, "Processador"], [sis.gpu, "Vídeo"], [sis.windows, "Sistema"], [`ligado há ${Math.floor(up / 60)} h ${up % 60} min`, ""], [tam(s.baixando) + "/s", "Internet"]].filter(([v]) => v).map(([v, t]) => el("span", { className: "chip" }, el("b", { textContent: v }), t ? el("small", { textContent: t }) : null)));
      const mx = Math.max(...HIST, 1), h40 = [...Array(Math.max(0, 40 - HIST.length)).fill(null), ...HIST]; barras.replaceChildren(...h40.map((v, i) => el("i", { className: i === 39 ? "ul" : "", style: { height: Math.min(100, v || 0) + "%", opacity: v === null ? 0.35 : 1 }, title: v === null ? "" : Math.round(v) + "%" }))); pico.textContent = HIST.length ? "pico de " + Math.round(mx) + "% nos últimos " + HIST.length * 2 + " s" : "";
    };
    rel(); pintaDica(); pinta(ultimo); aoPc = pinta; const t = setInterval(rel, 1000), t2 = setInterval(() => { dica++; pintaDica(); }, 12000); return () => { clearInterval(t); clearInterval(t2); };
  }],
  pc: ["PC", () => {}],
  ajustes: ["Ajustes", (tela) => {
    let falta = []; const r = el("p", { className: "fr" }), corpo = el("div"); const todos = (rot, aplicar, perg) => el("button", { textContent: rot, className: aplicar ? "pri" : "", onclick: async (e) => { if (!confirm(perg)) return; const b = e.target; b.disabled = true; await tenta(async () => { const { feitos: n, falhas, erro } = await invoke("ajustes_todos", { aplicar }), ok = n ? `${n} ajustes ${aplicar ? "aplicados" : "desfeitos"}.` : falhas.length ? "" : aplicar && falta.length ? `Só falta o que você liga ou desliga na tela do Windows: ${falta.join(", ")}.` : "Nada a fazer."; aviso(falhas.length ? `${ok} Não deu em ${falhas.length}: ${falhas.join(", ")}. ${erro || ""}`.trim() : ok); }); b.disabled = false; f(); } });
    tela.append(el("h2", { textContent: "Ajustes do Windows" }), r, el("div", { className: "fm" }, todos("Resolver tudo", true, "Aplicar todos os ajustes que faltam? O valor atual de cada um fica guardado para você poder voltar."), todos("Voltar tudo", false, "Voltar todos os ajustes que o Devito mudou?")), corpo);
    const f = () => tenta(async () => {
      const l = await invoke("ajustes_lista"); falta = l.filter((a) => a.manual && !a.feito).map((a) => a.titulo); r.textContent = `${l.filter((a) => a.feito).length} de ${l.length} feitos. O valor anterior é guardado antes de cada mudança. Alguns só valem depois de sair e entrar no Windows.`;
      corpo.replaceChildren(...[...new Set(l.map((a) => a.grupo))].flatMap((g) => [el("h3", { textContent: g }), ...l.filter((a) => a.grupo === g).map((a) => {
        const faz = (cmd) => async (e) => { e.target.disabled = true; await tenta(() => invoke(cmd, { id: a.id })); f(); };
        return el("div", { className: "li" }, el("div", {}, a.titulo, el("small", { textContent: a.desc + (a.admin ? " O Windows pede permissão." : "") })), a.feito ? el("span", { className: "ok", textContent: "Feito" }) : null,
          a.pode_voltar ? el("button", { textContent: "Voltar", onclick: faz("ajuste_voltar") }) : null, a.feito && !a.manual ? null : el("button", { className: a.feito ? "" : "pri", textContent: a.manual ? "Abrir configuração" : "Aplicar", onclick: faz("ajuste_aplicar") }));
      })]));
    }); f();
  }],
  rotina: ["Rotina", () => {}],
  jogo: ["Modo jogo", () => {}],
  mapa: ["Mapa mental", async (tela) => {
    const m = (await tenta(() => ler("mapa"))) || { nos: [], ligas: [] }, svg = document.createElementNS("http://www.w3.org/2000/svg", "svg"), area = el("div", { id: "mapa" }, svg); let sel = null, t;
    const grava = () => { clearTimeout(t); t = setTimeout(() => tenta(() => salvar("mapa", m)), 400); };
    const linhas = () => svg.replaceChildren(...m.ligas.map(([a, b]) => { const p = m.nos.find((n) => n.id === a), q = m.nos.find((n) => n.id === b), s = document.createElementNS(svg.namespaceURI, "line"); for (const [k, v] of Object.entries({ x1: p.x + 60, y1: p.y + 20, x2: q.x + 60, y2: q.y + 20, stroke: "var(--ac)", "stroke-width": 2 })) s.setAttribute(k, v); return s; }));
    const desenha = () => { area.replaceChildren(svg, ...m.nos.map((n) => {
      const tx = el("div", { contentEditable: "plaintext-only", textContent: n.texto, oninput: (e) => { n.texto = e.target.textContent; grava(); } }), c = el("div", { className: "no" + (sel === n.id ? " on" : ""), style: { left: n.x + "px", top: n.y + "px" } }, tx);
      c.addEventListener("pointerdown", (e) => { if (e.target === tx && sel === n.id) return; const dx = e.clientX - n.x, dy = e.clientY - n.y; let moveu = false; c.setPointerCapture(e.pointerId);
        c.onpointermove = (v) => { moveu = true; n.x = Math.max(0, v.clientX - dx); n.y = Math.max(0, v.clientY - dy); c.style.left = n.x + "px"; c.style.top = n.y + "px"; linhas(); };
        c.onpointerup = () => { c.onpointermove = c.onpointerup = null; if (moveu) return grava(); if (sel && sel !== n.id) { const k = m.ligas.findIndex((l) => l.includes(sel) && l.includes(n.id)); k < 0 ? m.ligas.push([sel, n.id]) : m.ligas.splice(k, 1); sel = null; grava(); } else sel = n.id; desenha(); }; });
      return c; })); linhas(); };
    tela.append(...cab("Mapa mental", "Clique num cartão e depois em outro para ligar ou desligar os dois. Clique de novo no selecionado para escrever."), el("div", { className: "fm" }, el("button", { className: "pri", textContent: "Novo cartão", onclick: () => { m.nos.push({ id: Date.now(), x: 40 + (m.nos.length % 6) * 60, y: 40 + (m.nos.length % 6) * 50, texto: "Nova ideia" }); grava(); desenha(); } }), el("button", { textContent: "Apagar selecionado", onclick: () => { if (!sel) return aviso("Clique num cartão primeiro."); m.nos = m.nos.filter((n) => n.id !== sel); m.ligas = m.ligas.filter((l) => !l.includes(sel)); sel = null; grava(); desenha(); } })), area); desenha();
  }],
  temas: ["Temas", (tela) => {
    const muda = (x) => tenta(async () => { const t = { ...TEMA, ...x }; await salvar("tema", t); await emit("tema", t); });
    const wds = el("div", { className: "chips" });
    const pintaWds = () => { wds.replaceChildren(...[["clima", "Clima"], ["pc", "Processador"], ["recado", "Recado do Devito"]].map(([id, n]) => el("button", { className: "chip" + (TEMA.widgets[id] ? " on" : ""), textContent: n, onclick: async () => { await muda({ widgets: { ...TEMA.widgets, [id]: !TEMA.widgets[id] } }); pintaWds(); } }))); };
    tela.append(...cab("Temas", "Cor, modelo da cápsula, atalhos da ilha e fundo do painel."), el("div", { className: "li" }, el("div", { textContent: "Cor de destaque" }), el("input", { type: "color", value: TEMA.cor, ariaLabel: "Cor de destaque", onchange: (e) => muda({ cor: e.target.value }) })),
      el("div", { className: "li" }, el("div", {}, "Cápsula do topo", el("small", { textContent: "O que aparece com o Devito recolhido." })), el("select", { ariaLabel: "Modelo da cápsula", onchange: (e) => muda({ modelo: e.target.value }) }, ...[["completa", "Completa"], ["larga", "Completa com data"], ["data", "Relógio e data"], ["minima", "Só o relógio"]].map(([v, t]) => el("option", { value: v, textContent: t, selected: TEMA.modelo === v })))),
      el("label", { className: "li" }, el("div", {}, "Luz na borda da ilha", el("small", { textContent: "Um brilho discreto que dá a volta." })), el("input", { type: "checkbox", checked: TEMA.luz, onchange: (e) => muda({ luz: e.target.checked }) })),
      el("div", { className: "li" }, el("div", {}, "Ocultar a ilha", el("small", { textContent: "Alt+Shift+H oculta e mostra. Também dá pelo ícone do Devito perto do relógio." })), el("button", { textContent: "Ocultar", onclick: () => invoke("barra_mostrar", { sim: false }) })), ...editorAtalhos(muda), el("h3", { textContent: "Na ilha também" }), wds, el("h3", { textContent: "Fundo do painel" }), fundos(muda), visualWin()); pintaWds();
  }],
};
let aoPc = null, vez = 0;
listen("pc", (e) => { ultimo = e.payload; aoPc?.(ultimo); });
async function ir(id) { const v = ++vez; sair(); sair = () => {}; aoPc = null; atual = id; const tela = el("section"); palco.replaceChildren(tela); [...$("#nav").children].forEach((b) => b.setAttribute("aria-selected", b.dataset.id === id)); $("main").scrollTop = 0; const f = await ABAS[id][1](tela); if (v === vez) sair = f || (() => {}); else f?.(); }
const montar = () => { $("#nav").append(...Object.entries(ABAS).map(([id, [n]]) => el("button", { role: "tab", title: n, ariaLabel: n, "data-id": id, onclick: () => ir(id) }, icone(id), el("span", { textContent: n })))); let l; try { l = JSON.parse(localStorage.getItem("lugar")); } catch { /* primeira vez */ } if (l?.soc === "instagram") socQual = l.soc; atual = ABAS[l?.aba] ? l.aba : "geral"; };

