/* Mensagens marcadas no WhatsApp Web. Tudo fica no armazenamento local desta janela; nao ha envio pela rede.
   O botao fica na barra do Devito: aqui em baixo ele cobriria o de enviar. */
(() => {
  if (location.hostname !== "web.whatsapp.com" || window.top !== window) return;
  const TIPOS = { lembrete: ["Lembrete", "#5ed6c4"], pagar: ["Pagar", "#ff9d7a"], receber: ["Receber", "#8fd67a"], boleto: ["Boleto", "#f0c75e"], orcamento: ["Orçamento", "#8fb8ff"] };
  const guarda = window.localStorage; let marcas = [], cor = "#1d7fec";
  try { const l = JSON.parse(guarda.getItem("topo-marcas")); if (Array.isArray(l)) marcas = l; } catch { /* sem marcas ainda */ }
  guarda.removeItem("topo-cfg"); // sobra do borrao, que saiu
  const grava = () => guarda.setItem("topo-marcas", JSON.stringify(marcas));
  const E = (t, cls, ...f) => { const e = document.createElement(t); if (cls) e.className = cls; e.append(...f); return e; };
  const B = (cls, rot, clique, ...f) => { const b = E("button", cls, ...f); b.type = "button"; b.title = rot; b.setAttribute("aria-label", rot); b.addEventListener("click", clique); return b; };
  const ic = (d) => { const s = document.createElementNS("http://www.w3.org/2000/svg", "svg"), p = document.createElementNS(s.namespaceURI, "path"); s.setAttribute("viewBox", "0 0 24 24"); p.setAttribute("d", d); s.append(p); return s; };
  const MARCA = "M7 4h10a1 1 0 0 1 1 1v15l-6-4-6 4V5a1 1 0 0 1 1-1z", X = "M6 6l12 12M18 6L6 18", OK = "M5 12.5l4.5 4.5L19 7.5", IR = "M5 12h13M12.5 6.5L18 12l-5.5 5.5";
  /* Numa arvore separada, para o estilo do WhatsApp e o nosso nao se misturarem. */
  const dono = document.createElement("div"), raiz = dono.attachShadow({ mode: "open" }), folha = new CSSStyleSheet();
  folha.replaceSync(`*{box-sizing:border-box}:host{all:initial}.cx{position:fixed;z-index:99999;background:#111216;color:#f2f3f5;font:13px/1.45 'Segoe UI Variable Text','Segoe UI',sans-serif;border:1px solid #2a2c33;border-radius:18px;box-shadow:0 18px 48px rgba(0,0,0,.45);animation:e .16s ease-out}@keyframes e{from{opacity:0;transform:translateY(-8px)}}@media (prefers-reduced-motion:reduce){.cx{animation:none}}
svg{width:18px;height:18px;fill:none;stroke:currentColor;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round;flex:none}button{font:inherit;color:inherit;border:1px solid #2a2c33;background:#1f2126;cursor:pointer;transition:border-color .12s,background .12s}button:hover{border-color:var(--ac)}button:focus-visible{outline:2px solid var(--ac);outline-offset:2px}
.lista{top:14px;right:14px;width:360px;max-width:calc(100vw - 28px);max-height:calc(100vh - 28px);display:flex;flex-direction:column}.topo{display:flex;align-items:center;gap:9px;padding:14px 14px 12px 16px;font-size:15px;font-weight:650}.topo svg{color:var(--ac)}.num{min-width:22px;padding:1px 7px;border-radius:11px;background:var(--ac);color:#fff;font-size:12px;text-align:center}.x{margin-left:auto;width:30px;height:30px;display:grid;place-items:center;border-radius:50%;padding:0}.x svg{color:inherit;width:14px;height:14px}
.itens{overflow:auto;padding:0 12px 12px;display:grid;gap:8px;scrollbar-width:thin;scrollbar-color:#3a3d46 transparent}.it{background:#1a1b20;border:1px solid #24262c;border-left:3px solid var(--c);border-radius:12px;padding:10px 12px}.l1{display:flex;align-items:center;gap:8px;font-size:12px}.tag{color:var(--c);font-weight:650}.quando{color:#9a9da7;margin-left:auto}.quem{font-weight:600;margin-top:4px;overflow-wrap:anywhere}.txt{color:#c3c6ce;overflow-wrap:anywhere;display:-webkit-box;-webkit-line-clamp:4;-webkit-box-orient:vertical;overflow:hidden}
.acoes{display:flex;gap:7px;margin-top:9px}.ir{background:var(--ac);border-color:var(--ac);color:#fff;font-weight:600}.ir:hover{filter:brightness(1.12)}.nota{left:50%;bottom:26px;translate:-50% 0;display:flex;align-items:center;gap:12px;padding:9px 10px 9px 18px;border-radius:22px;max-width:calc(100vw - 40px)}.nota button{border-radius:14px;padding:4px 12px}
.ok,.ir{display:inline-flex;align-items:center;gap:6px;padding:5px 12px 5px 9px;border-radius:14px;font-size:12.5px}.ok svg,.ir svg{width:14px;height:14px}.ok:hover{background:var(--ac);color:#fff}.vazio{display:grid;justify-items:center;gap:8px;text-align:center;color:#9a9da7;padding:18px 26px 28px}.vazio svg{width:34px;height:34px;color:#4a4e59}.vazio b{color:#f2f3f5}
.tipos{width:176px;padding:8px;display:grid;gap:3px}.tipos p{margin:3px 8px 5px;color:#9a9da7;font-size:12px}.tipos button{display:flex;align-items:center;gap:10px;padding:8px 10px;border-radius:10px;border-color:transparent;background:none;text-align:left}.tipos button:hover{background:#1f2126}.tipos i{width:10px;height:10px;border-radius:50%;background:var(--c)}`);
  raiz.adoptedStyleSheets = [folha];
  let caixa = null; const fecha = () => { caixa?.remove(); caixa = null; };
  const mostra = (cls, ...f) => { fecha(); caixa = E("div", "cx " + cls, ...f); caixa.style.setProperty("--ac", cor); if (!dono.isConnected) document.body.append(dono); raiz.append(caixa); return caixa; };
  const quando = (t) => { const d = new Date(t), h = d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" }); return d.toDateString() === new Date().toDateString() ? "hoje, " + h : d.toLocaleDateString("pt-BR", { day: "2-digit", month: "2-digit" }) + ", " + h; };
  const lista = () => {
    const topo = E("div", "topo", ic(MARCA), "Marcadas", marcas.length ? E("span", "num", String(marcas.length)) : "", B("x", "Fechar", fecha, ic(X)));
    const itens = marcas.map((m) => {
      const [nome, c] = TIPOS[m.tipo] || ["Marcada", "#9a9da7"], l = E("div", "it", E("div", "l1", E("span", "tag", nome), E("span", "quando", quando(m.id))), E("div", "quem", m.conversa), E("div", "txt", m.texto), E("div", "acoes", B("ir", "Abrir a conversa nesta mensagem", () => irPara(m), ic(IR), "Ir para a mensagem"), B("ok", "Concluir e tirar da lista", () => { marcas = marcas.filter((x) => x.id !== m.id); grava(); lista(); }, ic(OK), "Concluir")));
      l.style.setProperty("--c", c); return l;
    });
    mostra("lista", topo, itens.length ? E("div", "itens", ...itens) : E("div", "vazio", ic(MARCA), E("b", "", "Nada marcado ainda"), "Segure Alt e clique numa mensagem para guardar aqui.")).dataset.lista = "1";
  };
  /* Ir ate a mensagem. So usa o que esta na tela, como uma pessoa faria: abre a conversa na lista (ou pela busca) e sobe ate achar. */
  const dorme = (t) => new Promise((r) => setTimeout(r, t)), limpo = (t) => (t || "").replace(/\s+/g, " ").trim();
  const aberta = () => limpo(document.querySelector("#main header span[dir=auto]")?.textContent);
  const espera = async (f, t) => { for (let i = 0; i < t / 100; i++) { const r = f(); if (r) return r; await dorme(100); } return null; };
  let apertando = false; const aperta = (e) => { apertando = true; for (const [C, t] of [[PointerEvent, "pointerdown"], [MouseEvent, "mousedown"], [PointerEvent, "pointerup"], [MouseEvent, "mouseup"], [MouseEvent, "click"]]) e.dispatchEvent(new C(t, { bubbles: true, cancelable: true, composed: true, view: window, button: 0 })); apertando = false; };
  const naLista = (nome) => [...document.querySelectorAll("#pane-side span[title]")].find((e) => limpo(e.title) === nome);
  const busca = (t) => {
    const b = document.querySelector("#side input[type=text], #side input[role=textbox], #side [contenteditable=true]"); if (!b) return false; b.focus();
    if (b.tagName === "INPUT") { Object.getOwnPropertyDescriptor(HTMLInputElement.prototype, "value").set.call(b, t); b.dispatchEvent(new Event("input", { bubbles: true })); }
    else { document.execCommand("selectAll"); document.execCommand(t ? "insertText" : "delete", false, t); }
    return true;
  };
  const abreConversa = async (nome) => {
    if (aberta() === nome) return true;
    let e = naLista(nome), buscou = false;
    if (!e && (buscou = busca(nome))) e = await espera(() => naLista(nome), 4000);
    let ok = false;
    if (e) { aperta(e); ok = await espera(() => aberta() === nome, 1500); if (!ok && e.isConnected) { aperta(e.closest("[role=row],[role=listitem]") || e); ok = await espera(() => aberta() === nome, 2500); } }
    if (buscou) busca("");
    return !!ok;
  };
  const acha = (m) => {
    if (m.msg) return document.querySelector(`#main [data-id="${CSS.escape(m.msg)}"]`);
    /* Marcada antes de guardarmos qual era: vale a mais recente com o mesmo conteudo. */
    return [...document.querySelectorAll("#main [role=row]")].reverse().find((r) => limpo(r.querySelector(".copyable-text")?.innerText || r.innerText).slice(0, 300) === limpo(m.texto));
  };
  const rolavel = () => { let e = document.querySelector("#main [role=row]"); while (e && e.id !== "main" && !(e.scrollHeight > e.clientHeight + 4 && /auto|scroll/.test(getComputedStyle(e).overflowY))) e = e.parentElement; return e && e.id !== "main" ? e : null; };
  let vez = 0;
  const nota = (t, para) => mostra("nota", t, para ? B("", para, () => { vez++; fecha(); }, para) : "");
  const irPara = async (m) => {
    const eu = ++vez, vale = () => eu === vez, fim = (t) => { const n = nota(t, "Fechar"); setTimeout(() => caixa === n && fecha(), 7000); };
    nota("Abrindo a conversa…", "Parar");
    if (!(await abreConversa(limpo(m.conversa)))) return vale() && fim(`Não achei a conversa "${m.conversa}". Ela pode ter mudado de nome.`);
    let e = await espera(() => !vale() || acha(m), 1500), parado = 0;
    if (vale() && !e) nota("Procurando a mensagem…", "Parar");
    /* Sobe a conversa e espera o WhatsApp trazer as mais antigas. */
    for (const ini = Date.now(); vale() && !e && parado < 8 && Date.now() - ini < 45000;) {
      const r = rolavel(); if (!r) break; const h = r.scrollHeight, antes = r.scrollTop; r.scrollTop = Math.max(0, antes - r.clientHeight * 3); await dorme(300);
      e = acha(m); parado = r.scrollHeight === h && r.scrollTop === antes ? parado + 1 : 0;
    }
    if (!vale()) return;
    if (!(e instanceof Element)) return fim("Abri a conversa, mas não achei a mensagem. Ela pode ser muito antiga ou ter sido apagada.");
    fecha(); e.scrollIntoView({ block: "center" }); await dorme(250); e.scrollIntoView({ block: "center" });
    const c = (e.closest("[role=row]") || e); c.animate([{ boxShadow: `inset 0 0 0 100vmax ${cor}66` }, { boxShadow: `inset 0 0 0 100vmax ${cor}66`, offset: 0.5 }, { boxShadow: `inset 0 0 0 100vmax ${cor}00` }], { duration: 2600 });
  };
  /* Foto, audio e arquivo nao tem texto: dizemos o que e, com a hora. */
  const resumo = (r) => {
    const t = (r.querySelector(".copyable-text")?.innerText || "").trim(), tem = (q) => r.querySelector(q), hora = r.innerText.match(/\b\d{1,2}:\d{2}\b(?!.*\b\d{1,2}:\d{2}\b)/s)?.[0];
    const tipo = tem("audio,[data-icon*=audio],[data-icon*=ptt]") ? "Áudio" : tem("video,[data-icon*=video],[data-icon*=media-play]") ? "Vídeo" : tem("[data-icon*=document],[data-icon*=-doc]") ? "Documento" : tem('img[src^="blob:"]') ? "Imagem" : "";
    return (t ? (tipo && tipo !== "Áudio" ? tipo + ": " : "") + t : tipo ? tipo + (hora ? ", enviado às " + hora : "") : limpo(r.innerText) || "Mídia").slice(0, 300).replace("Imagem, enviado", "Imagem, enviada");
  };
  /* O Devito chama isto pela barra dele: abre ou fecha a lista. Sem cor, so responde quantas ha. */
  window.__devitoMarcas = (c) => { if (c) { cor = c; caixa?.dataset.lista ? fecha() : lista(); } return marcas.length; };
  document.addEventListener("click", (e) => {
    if (apertando || e.composedPath().includes(dono)) return;
    const msg = e.altKey && e.target.closest?.("#main [role=row]"); if (!msg) { vez++; return fecha(); }
    e.preventDefault(); e.stopPropagation();
    const texto = resumo(msg), qual = (msg.closest("[data-id]") || msg.querySelector("[data-id]"))?.dataset.id;
    const conversa = document.querySelector("#main header span[dir=auto]")?.textContent || "Conversa";
    const m = mostra("tipos", E("p", "", "Marcar como"), ...Object.entries(TIPOS).map(([id, [n, c]]) => { const b = B("", "Marcar como " + n, () => { marcas.unshift({ id: Date.now(), tipo: id, texto, conversa, msg: qual }); grava(); fecha(); }, E("i"), n); b.style.setProperty("--c", c); return b; }));
    m.style.left = Math.max(8, Math.min(e.clientX, innerWidth - 190)) + "px"; m.style.top = Math.max(8, Math.min(e.clientY, innerHeight - 260)) + "px";
  }, true);
  document.addEventListener("keydown", (e) => { if (e.key === "Escape" && caixa) { vez++; fecha(); e.stopPropagation(); } }, true);
})();
