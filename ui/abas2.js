/* Rotina com hábitos e calendário, gravação com opções, modo jogo e visual do Windows. */
const GRAV = { mic: false, som: true, fps: 30, qual: "1080" };
ESCUTAS.push(ler("gravar").then((c) => c && Object.assign(GRAV, c)).catch(() => {}));

const z2 = (n) => String(n).padStart(2, "0");
const diaDe = (d) => `${d.getFullYear()}-${z2(d.getMonth() + 1)}-${z2(d.getDate())}`;
const somaDias = (d, n) => { const x = new Date(d); x.setDate(x.getDate() + n); return x; };
const SEMANA = ["D", "S", "T", "Q", "Q", "S", "S"];

/** Dias seguidos com "fui", contando de hoje (ou de ontem, se hoje ainda não foi marcado). */
function sequencia(h) {
  let d = new Date(), n = 0;
  if (h.marcas[diaDe(d)] !== "fui") d = somaDias(d, -1);
  while (h.marcas[diaDe(d)] === "fui") { n++; d = somaDias(d, -1); }
  return n;
}
function recorde(h) {
  const dias = Object.keys(h.marcas).filter((k) => h.marcas[k] === "fui").sort();
  let m = 0, n = 0, ant = null;
  for (const k of dias) { n = ant && diaDe(somaDias(new Date(ant + "T12:00"), 1)) === k ? n + 1 : 1; m = Math.max(m, n); ant = k; }
  return m;
}
/** Segunda a domingo da semana de hoje. */
const semanaAtual = () => { const h = new Date(), s = somaDias(h, -((h.getDay() + 6) % 7)); return [...Array(7)].map((_, i) => somaDias(s, i)); };

Object.assign(ABAS, {
  rotina: ["Rotina", async (tela) => {
    const lem = (await tenta(() => ler("rotina"))) || [], hab = (await tenta(() => ler("habitos"))) || [];
    let mes = new Date(), sel = diaDe(new Date());
    mes.setDate(1);
    const topo = el("div", { className: "rot-topo" }), habs = el("div", { className: "rot-habs" }), cal = el("div", { className: "cx rot-cal" }), dia = el("div", { className: "cx rot-dia" }), lista = el("div");
    const grava = async () => { await tenta(() => Promise.all([salvar("rotina", lem), salvar("habitos", hab)])); pinta(); };
    const marca = (h, k, v) => { if (h.marcas[k] === v) delete h.marcas[k]; else h.marcas[k] = v; grava(); };
    const pinta = () => {
      const hoje = diaDe(new Date()), sem = semanaAtual().map(diaDe), ult7 = [...Array(7)].map((_, i) => diaDe(somaDias(new Date(), -i)));
      const feitos = hab.reduce((s, h) => s + ult7.filter((k) => h.marcas[k] === "fui").length, 0), meta = hab.reduce((s, h) => s + h.meta, 0);
      const lemFeitos = lem.filter((i) => i.feito && i.quando && Date.now() - i.quando < 7 * 864e5).length, pct = meta ? Math.min(100, Math.round((feitos / meta) * 100)) : 0;
      const prox = lem.filter((i) => !i.feito && i.quando && i.quando > Date.now()).sort((a, b) => a.quando - b.quando)[0];
      const deHoje = lem.filter((i) => i.quando && diaDe(new Date(i.quando)) === hoje);
      topo.replaceChildren(
        el("div", { className: "cx" }, el("div", { className: "fr", textContent: "Resumo dos últimos 7 dias" }), el("div", { className: "rot-anel", style: { "--p": pct } }, el("b", { textContent: pct + "%" })),
          el("small", { className: "fr", textContent: `${feitos} de ${meta} nos hábitos · ${lemFeitos} lembretes feitos` })),
        el("div", { className: "cx" }, el("div", { className: "fr", textContent: "Próximo lembrete" }), el("div", { className: "n", textContent: prox ? new Date(prox.quando).toLocaleString("pt-BR", { weekday: "short", hour: "2-digit", minute: "2-digit" }) : "Nada marcado" }), el("small", { className: "fr", textContent: prox ? prox.texto : "Crie um lembrete aqui embaixo." })),
        el("div", { className: "cx" }, el("div", { className: "fr", textContent: "Hoje" }), el("div", { className: "n", textContent: new Date().toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" }) }),
          ...(deHoje.length ? deHoje.map((i) => el("small", { className: "fr", style: { display: "block", textDecoration: i.feito ? "line-through" : "" }, textContent: new Date(i.quando).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" }) + " · " + i.texto })) : [el("small", { className: "fr", textContent: "Nada neste dia." })])));
      const nomeH = el("input", { type: "text", placeholder: "Novo hábito: academia, ler, beber água…", maxLength: 40, required: true });
      habs.replaceChildren(...hab.map((h) => {
        const nsem = sem.filter((k) => h.marcas[k] === "fui").length;
        return el("div", { className: "cx rot-hab" },
          el("div", { className: "rot-hl" }, el("b", { textContent: h.nome }), el("button", { className: "x", title: "Apagar hábito", ariaLabel: "Apagar " + h.nome, textContent: "×", onclick: () => { if (confirm(`Apagar o hábito "${h.nome}" e as marcações dele?`)) { hab.splice(hab.indexOf(h), 1); grava(); } } })),
          el("div", { className: "rot-hl" }, el("span", { className: "fr", textContent: "Meta por semana" }), el("span", { className: "rot-meta" }, el("button", { textContent: "−", ariaLabel: "Diminuir meta", onclick: () => { h.meta = Math.max(1, h.meta - 1); grava(); } }), el("b", { textContent: h.meta + "x" }), el("button", { textContent: "+", ariaLabel: "Aumentar meta", onclick: () => { h.meta = Math.min(7, h.meta + 1); grava(); } }))),
          el("div", { className: "rot-sem" }, ...sem.map((k, i) => el("i", { className: h.marcas[k] || "", title: k, "data-d": "STQQSSD"[i] }))),
          el("div", { className: "rot-hl" }, el("span", { className: "fr", textContent: `${nsem}/${h.meta} na semana · sequência ${sequencia(h)} · recorde ${recorde(h)}` })),
          el("div", { className: "seg" }, el("button", { className: h.marcas[hoje] === "fui" ? "on" : "", textContent: "Fui hoje", onclick: () => marca(h, hoje, "fui") }), el("button", { className: h.marcas[hoje] === "faltei" ? "on falta" : "", textContent: "Faltei", onclick: () => marca(h, hoje, "faltei") })));
      }), el("form", { className: "cx rot-hab rot-novo", onsubmit: (e) => { e.preventDefault(); hab.push({ id: Date.now(), nome: nomeH.value.trim(), meta: 3, marcas: {} }); grava(); } }, el("b", { textContent: "Novo hábito" }), el("small", { className: "fr", textContent: "Marque todo dia se foi ou faltou e acompanhe a sequência." }), nomeH, el("button", { className: "pri", textContent: "Criar hábito" })));
      // Calendário do mês, com pontos para hábitos e lembretes.
      const ini = somaDias(mes, -mes.getDay()), dias = [...Array(42)].map((_, i) => somaDias(ini, i));
      cal.replaceChildren(el("div", { className: "rot-hl" }, el("b", { textContent: "Calendário" }), el("span", { className: "rot-meta" }, el("button", { textContent: "‹", ariaLabel: "Mês anterior", onclick: () => { mes.setMonth(mes.getMonth() - 1); pinta(); } }), el("span", { textContent: mes.toLocaleDateString("pt-BR", { month: "long", year: "numeric" }) }), el("button", { textContent: "›", ariaLabel: "Próximo mês", onclick: () => { mes.setMonth(mes.getMonth() + 1); pinta(); } }))),
        el("div", { className: "rot-grade" }, ...SEMANA.map((d) => el("span", { className: "fr", textContent: d })), ...dias.map((d) => {
          const k = diaDe(d), fui = hab.some((h) => h.marcas[k] === "fui"), falta = hab.some((h) => h.marcas[k] === "faltei"), tem = lem.some((i) => i.quando && diaDe(new Date(i.quando)) === k);
          return el("button", { className: ["dia", d.getMonth() !== mes.getMonth() ? "fora" : "", k === hoje ? "hoje" : "", k === sel ? "sel" : ""].join(" "), ariaLabel: d.toLocaleDateString("pt-BR"), onclick: () => { sel = k; pinta(); } }, String(d.getDate()), el("span", { className: "pts" }, fui ? el("i", { className: "fui" }) : null, falta ? el("i", { className: "faltei" }) : null, tem ? el("i", { className: "lem" }) : null));
        })), el("div", { className: "rot-leg fr" }, el("span", {}, el("i", { className: "fui" }), "Fui"), el("span", {}, el("i", { className: "faltei" }), "Faltei"), el("span", {}, el("i", { className: "lem" }), "Lembrete")));
      const sd = new Date(sel + "T12:00"), lemDia = lem.filter((i) => i.quando && diaDe(new Date(i.quando)) === sel);
      dia.replaceChildren(el("b", { textContent: sd.toLocaleDateString("pt-BR", { weekday: "long", day: "numeric", month: "long" }) }),
        ...hab.map((h) => el("div", { className: "rot-hl" }, el("span", { textContent: h.nome }), el("span", { className: "seg", style: { margin: 0 } }, el("button", { className: h.marcas[sel] === "fui" ? "on" : "", textContent: "Fui", onclick: () => marca(h, sel, "fui") }), el("button", { className: h.marcas[sel] === "faltei" ? "on falta" : "", textContent: "Faltei", onclick: () => marca(h, sel, "faltei") })))),
        ...(lemDia.length ? lemDia.map((i) => el("small", { className: "fr", style: { display: "block" }, textContent: new Date(i.quando).toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" }) + " · " + i.texto })) : [el("small", { className: "fr", textContent: hab.length ? "Sem lembretes neste dia." : "Sem lembretes neste dia. Crie um hábito para marcar os dias." })]));
      lista.replaceChildren(...(lem.length ? [...lem].sort((a, b) => a.feito - b.feito || (a.quando || 9e15) - (b.quando || 9e15)).map((i) => el("label", { className: "li" }, el("input", { type: "checkbox", checked: i.feito, onchange: () => { i.feito = !i.feito; grava(); } }), el("div", { style: { opacity: i.feito ? 0.5 : 1 } }, i.texto, el("small", { textContent: i.quando ? new Date(i.quando).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }) : "Sem horário" })), el("button", { textContent: "Apagar", onclick: (e) => { e.preventDefault(); lem.splice(lem.indexOf(i), 1); grava(); } }))) : [el("p", { className: "fr", textContent: "Nenhum lembrete ainda." })]));
    };
    const tx = el("input", { type: "text", placeholder: "O que você precisa lembrar?", required: true, maxLength: 200 }), q = el("input", { type: "datetime-local", ariaLabel: "Data e hora" });
    tela.append(...cab("Rotina", "Hábitos, calendário e lembretes. Tudo fica só neste PC."), topo, el("h3", { textContent: "Hábitos" }), habs, el("div", { className: "rot-meio" }, cal, dia),
      el("h3", { textContent: "Lembretes" }), el("form", { className: "fm", onsubmit: (e) => { e.preventDefault(); lem.push({ id: Date.now(), texto: tx.value.trim(), quando: q.value ? new Date(q.value).getTime() : null, feito: false }); tx.value = q.value = ""; grava(); } }, tx, q, el("button", { className: "pri", textContent: "Adicionar" })), lista);
    pinta();
  }],
  jogo: ["Modo jogo", async (tela) => {
    const dev = el("div", { className: "cx" }), modo = el("div", { className: "cx" }), plano = el("div", { className: "cx" }), progs = el("div"), jogos = el("div", { className: "gr" });
    const pintaModo = () => tenta(async () => {
      const a = (await invoke("ajustes_lista")).find((x) => x.id === "modojogo");
      if (!a) return modo.remove();
      modo.replaceChildren(el("div", { className: "fr", textContent: "Modo de Jogo do Windows" }), el("div", { className: "n", textContent: a.feito ? "Ligado" : "Desligado" }), el("small", { className: "fr", textContent: "O Windows dá prioridade ao jogo aberto." }),
        el("div", { className: "seg" }, a.feito ? (a.pode_voltar ? el("button", { textContent: "Desligar", onclick: () => tenta(() => invoke("ajuste_voltar", { id: "modojogo" })).then(pintaModo) }) : el("span", { className: "fr", textContent: "Já vinha ligado no Windows." })) : el("button", { className: "on", textContent: "Ligar", onclick: () => tenta(() => invoke("ajuste_aplicar", { id: "modojogo" })).then(pintaModo) })));
    });
    const pintaDev = () => tenta(async () => {
      const v = await invoke("jogo_ligado");
      dev.replaceChildren(el("div", { className: "fr", textContent: "Modo jogo do Devito" }), el("div", { className: "n", textContent: v ? "Ligado" : "Desligado" }), el("small", { className: "fr", textContent: "Alto desempenho e ilha escondida. Ao desligar, volta tudo como estava." }),
        el("div", { className: "seg" }, el("button", { className: v ? "" : "on", textContent: v ? "Desligar" : "Ligar", onclick: () => tenta(() => invoke("jogo", { ligar: !v })).then(() => { pintaDev(); tenta(() => invoke("energia_plano")).then(pintaPlano); }) })));
    });
    const pintaPlano = (p) => plano.replaceChildren(el("div", { className: "fr", textContent: "Plano de energia" }), el("div", { className: "n", textContent: { desempenho: "Desempenho", equilibrado: "Equilibrado", economia: "Economia" }[p] || "Personalizado" }), el("small", { className: "fr", textContent: "Desempenho deixa o PC mais rápido e gasta mais energia." }),
      el("div", { className: "seg" }, ...[["desempenho", "Desempenho"], ["equilibrado", "Equilibrado"], ["economia", "Economia"]].map(([id, n]) => el("button", { className: p === id ? "on" : "", textContent: n, onclick: () => tenta(async () => { await invoke("energia_definir", { plano: id }); pintaPlano(id); }) }))));
    const pintaProgs = () => tenta(async () => {
      const l = (await invoke("pc_programas")).filter((p) => !p.protegido).slice(0, 8);
      progs.replaceChildren(...l.map((p) => linha(p.nome, tam(p.memoria) + " de memória" + (p.partes > 1 ? ` · ${p.partes} janelas e partes` : ""), el("button", { textContent: "Fechar", onclick: async (e) => { if (!confirm(`Fechar ${p.nome} por inteiro? O que não foi salvo nele se perde.`)) return; e.target.disabled = true; await tenta(() => invoke("programa_fechar", { exe: p.exe, forcar: true })); pintaProgs(); } }))));
    });
    tela.append(...cab("Modo jogo", "Deixe o PC pronto antes de jogar: menos programas abertos, mais desempenho."), el("div", { className: "gr" }, dev, modo, plano),
      el("h3", { textContent: "Fechar antes de jogar" }), el("p", { className: "fr", textContent: "Os programas que mais ocupam memória agora." }), progs,
      el("h3", { textContent: "Seus jogos da Steam" }), jogos);
    pintaDev(); pintaModo(); tenta(() => invoke("energia_plano")).then(pintaPlano); pintaProgs();
    tenta(() => invoke("jogos_steam")).then((l) => jogos.replaceChildren(...(l?.length ? l.map((j) => el("div", { className: "cx" }, el("b", { textContent: j.nome }), el("div", { className: "seg" }, el("button", { className: "on", textContent: "Jogar", onclick: () => tenta(() => invoke("jogo_abrir", { id: j.id })) })))) : [el("p", { className: "fr", textContent: "Não encontrei jogos da Steam neste PC." })])));
    const t = setInterval(pintaProgs, 5000); return () => clearInterval(t);
  }],
  gravar: ["Gravar", async (tela) => {
    const b = el("button", { className: "pri grande" }), ult = el("div");
    const pinta = () => { b.textContent = grav ? "■ Parar a gravação" : "● Gravar a tela"; b.classList.toggle("rec", !!grav); };
    const muda = (x) => { Object.assign(GRAV, x); tenta(() => salvar("gravar", GRAV)); opcoes(); };
    const opc = el("div");
    const opcoes = () => opc.replaceChildren(
      el("label", { className: "li" }, el("div", {}, "Microfone", el("small", { textContent: "Sua voz no vídeo." })), el("input", { type: "checkbox", checked: GRAV.mic, onchange: (e) => muda({ mic: e.target.checked }) })),
      el("label", { className: "li" }, el("div", {}, "Som do PC", el("small", { textContent: "Marque \"Compartilhar áudio\" na janelinha do Windows." })), el("input", { type: "checkbox", checked: GRAV.som, onchange: (e) => muda({ som: e.target.checked }) })),
      el("div", { className: "li" }, el("div", {}, "Quadros por segundo"), el("div", { className: "seg", style: { margin: 0, width: "180px" } }, ...[30, 60].map((f) => el("button", { className: GRAV.fps === f ? "on" : "", textContent: String(f), onclick: () => muda({ fps: f }) })))),
      el("div", { className: "li" }, el("div", {}, "Qualidade", el("small", { textContent: "Original grava no tamanho da tela, e o arquivo fica maior." })), el("div", { className: "seg", style: { margin: 0, width: "260px" } }, ...[["720", "720p"], ["1080", "1080p"], ["original", "Original"]].map(([v, n]) => el("button", { className: GRAV.qual === v ? "on" : "", textContent: n, onclick: () => muda({ qual: v }) })))));
    const pintaUlt = () => tenta(async () => {
      const l = await invoke("gravacoes");
      ult.replaceChildren(...(l.length ? l.map((g) => linha(g.nome, new Date(g.quando).toLocaleString("pt-BR", { dateStyle: "short", timeStyle: "short" }) + " · " + tam(g.bytes), el("button", { textContent: "Abrir", onclick: () => tenta(() => invoke("gravacao_abrir", { nome: g.nome })) }))) : [el("p", { className: "fr", textContent: "Nenhuma gravação ainda." })]));
    });
    b.onclick = async () => { await gravar(); pinta(); };
    tela.append(...cab("Gravar a tela", "O Windows pergunta o que gravar: a tela inteira, uma janela ou uma aba. Atalho para começar e parar: Alt+Shift+R."),
      el("div", { className: "rot-meio" }, el("div", { className: "cx" }, opc, el("div", { className: "fm" }, b)),
        el("div", { className: "cx" }, el("div", { className: "rot-hl" }, el("b", { textContent: "Últimas gravações" }), el("button", { textContent: "Abrir pasta", onclick: () => tenta(() => invoke("gravacao_abrir", { nome: null })) })), el("small", { className: "fr", textContent: "Salvas em Vídeos › Devito" }), ult)));
    opcoes(); pinta(); pintaUlt();
    let era = !!grav; const t = setInterval(() => { pinta(); if (era && !grav) setTimeout(pintaUlt, 800); era = !!grav; }, 1000); return () => clearInterval(t);
  }],
});

/** Opções de visual do Windows na aba Temas. Mudam na hora, só para o usuário atual. */
function visualWin() {
  const c = el("div");
  tenta(() => invoke("windows_visual")).then((v) => v && c.replaceChildren(...[["escuro", "Modo escuro", "Explorador, apps e menus escuros."], ["transparencia", "Transparência", "Efeito de vidro do Windows."], ["cor_barra", "Cor na barra e no Iniciar", "Usa a cor de destaque do Windows na barra de tarefas."], ["centro", "Ícones no centro", "Barra de tarefas com os ícones no meio, como vem no Windows 11."]].map(([id, t, s]) =>
    el("label", { className: "li" }, el("div", {}, t, el("small", { textContent: s })), el("input", { type: "checkbox", checked: v[id], onchange: (e) => tenta(() => invoke("windows_visual_definir", { opcao: id, ligado: e.target.checked })) })))));
  return el("div", {}, el("h3", { textContent: "Visual do Windows" }), c);
}
