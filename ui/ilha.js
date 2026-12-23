/* Abrir e recolher o painel. A capsula, o cartao do mouse e a caixa que cresce sao desenhados em Rust (ilha.rs);
   esta pagina so existe enquanto o painel e usado, e aparece por cima da caixa quando ela termina de crescer. */
const ilha = $("#ilha");
let modo = "capsula",
  segura = false,
  grav = null;
const quadro = () =>
  new Promise((r) => {
    const t = setTimeout(r, 60);
    requestAnimationFrame(() => {
      clearTimeout(t);
      r();
    });
  });
// A aba é montada antes de a página aparecer; montar durante a animação travava a abertura.
const preparaPalco = () => {
  if (!palco.firstChild) ir(atual || "geral");
};
const limpaPalco = () => {
  if (modo === "capsula" && palco.firstChild) {
    ++vez;
    sair();
    sair = () => {};
    aoPc = null;
    palco.replaceChildren();
  }
};
/* O esqueleto desenhado na ilha fica no lugar até a aba ter o que mostrar, com as imagens prontas, e nunca mais que isto. */
const temConteudo = async () => {
  const fim = Date.now() + 900;
  while (!palco.firstElementChild?.childElementCount && Date.now() < fim) await quadro();
  const imagens = [...palco.querySelectorAll("img")].map((i) => i.decode().catch(() => {}));
  await Promise.race([Promise.all(imagens), new Promise((r) => setTimeout(r, Math.max(0, fim - Date.now())))]);
};
let painelPronto = false,
  aoPainel = null,
  aoFechar = null; // aoPainel: a abertura terminou; aoFechar: vai recolher
let fechou = Date.now(),
  abriuEm = 0;
let vezModo = 0; // abrir, fechar e abrir de novo depressa: só a última vale
async function irModo(m) {
  if (m === modo) return;
  modo = m;
  const v = ++vezModo;
  if (painelPronto) {
    painelPronto = false;
    aoFechar?.();
  }
  if (m === "capsula") {
    fechou = Date.now();
    guardaLugar();
    ilha.dataset.modo = m;
    invoke("ilha_modo", { modo: m, aba: atual });
    // Recolhido, a aba aberta sai da memória e para de trabalhar; volta ao abrir o painel.
    return setTimeout(limpaPalco, 200);
  }
  tick();
  invoke("ilha_modo", { modo: m, aba: atual });
  preparaPalco();
  await temConteudo();
  await quadro();
  await quadro();
  if (v !== vezModo) return;
  // A caixa de baixo só pode sair quando esta página já estiver pintada: antes disso, sobraria um buraco no lugar.
  const pintou = new Promise((r) => {
    const f = (e) => {
      if (e.target !== ilha || e.propertyName !== "opacity") return;
      ilha.removeEventListener("transitionend", f);
      r();
    };
    ilha.addEventListener("transitionend", f);
    setTimeout(r, 2500);
  });
  ilha.dataset.modo = m;
  await pintou;
  await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
  if (v !== vezModo) return;
  invoke("painel_cobriu");
  $("#nav [aria-selected=true]")?.focus({ preventScroll: true });
  painelPronto = true;
  aoPainel?.();
}
function abrirPainel(aba) {
  if (aba && aba !== atual) ir(aba);
  return irModo("painel");
}
const recolher = () => irModo("capsula");
listen("ilha", (e) => irModo(e.payload));
listen("aba", (e) => abrirPainel(e.payload));
listen("energia", () => energiaDlg());
listen("gravar", () => gravar());
listen("traduzir", (e) => {
  paraTraduzir = (e.payload || "").slice(0, 500);
  ir("tradutor");
  irModo("painel");
});
/* Fechado, o navegador inteiro sai da memória logo em seguida. Ele espera um pouco mais depois das mensagens, que demoram a carregar,
   e de um e-mail aberto. Uma gravação, um rascunho, uma tarefa pela metade ou a conexão do e-mail seguram a página. */
const DEMORA = 8e3,
  DEMORA_MAIOR = 45e3;
const ocupado = () => !!grav || PEDIDOS.n > 0 || emRasc.size > 0 || (!!emEtapa && Date.now() - fechou < 6e5);
let usouMensagens = 0;
const espera = () => (fechou - usouMensagens < 5e3 || emAberta ? DEMORA_MAIOR : DEMORA);
setInterval(() => {
  if (modo === "capsula" && !ocupado() && Date.now() - fechou > espera())
    window.__TAURI__.core.invoke("painel_soltar").catch(console.error);
}, 2000);
/* A aba onde a pessoa estava volta, mesmo que a página tenha saído da memória. */
const guardaLugar = () => {
  localStorage.setItem("lugar", JSON.stringify({ aba: atual, soc: socQual }));
};
document.addEventListener("keydown", (e) => {
  if (e.key === "Escape" && !$(".dlg")) recolher();
});
// Clicar fora fecha o painel, como um dropdown. Dialogos do proprio painel nao contam.
window.__TAURI__.window.getCurrentWindow().onFocusChanged(({ payload: f }) => {
  if (f) return;
  setTimeout(async () => {
    if (atual === "social" && (await invoke("social_em_foco"))) return;
    if (!document.hasFocus() && modo === "painel" && !segura && !$(".dlg")) recolher();
  }, 150);
});
const confirmar = window.confirm.bind(window);
window.confirm = (t) => {
  segura = true;
  try {
    return confirmar(t);
  } finally {
    setTimeout(() => (segura = false), 400);
  }
};
document.addEventListener(
  "click",
  (e) => {
    if (e.target.type === "file") {
      segura = true;
      window.addEventListener("focus", () => setTimeout(() => (segura = false), 400), { once: true });
    }
  },
  true,
);

/* Uso do PC, enquanto o painel esta aberto. O historico fica no Devito, porque a pagina nem sempre existe. */
async function tick() {
  if (modo !== "painel") return;
  try {
    const [s, h] = await Promise.all([invoke("pc_estado"), invoke("pc_historico")]);
    HIST.splice(0, HIST.length, ...h);
    emit("pc", s);
  } catch (e) {
    console.error(e);
  }
}
setInterval(tick, 2000);

/* Os atalhos que podem ir para a ilha. A mesma lista esta em ilha.rs. */
const ATALHOS = {
  pc: ["PC", "pc"],
  tradutor: ["Tradutor", "tradutor"],
  gravar: ["Gravar", "gravar"],
  rotina: ["Rotina", "rotina"],
  whatsapp: ["WhatsApp", "whatsapp"],
  instagram: ["Instagram", "instagram"],
  mapa: ["Mapa mental", "mapa"],
  hoje: ["Hoje", "hoje"],
  ajustes: ["Ajustes", "ajustes"],
  temas: ["Temas", "temas"],
  jogo: ["Modo jogo", "jogo"],
  bloquear: ["Bloquear", "bloquear"],
  desligar: ["Desligar", "desligar"],
  geral: ["Visão geral", "geral"],
  correio: ["E-mail", "correio"],
  copias: ["Copiados", "copias"],
  conta: ["Conta", "conta"],
};
const DICAS = [
  "Segure Alt+Q, aponte e solte. Com um toque só, o menu fica aberto.",
  "Selecione um texto e aperte Alt+T para traduzir.",
  "Na aba Rotina você cria lembretes com dia e hora.",
  "Ctrl+Shift+W abre o WhatsApp aqui na ilha.",
  "Em Ajustes, “Resolver tudo” aplica tudo de uma vez e guarda como estava.",
  "Alt+Shift+H oculta a ilha e traz ela de volta.",
  "Ctrl+Shift+Espaço abre e fecha o painel.",
  "Gravou a tela? O vídeo fica em Vídeos\\Devito.",
  "Alt+Shift+V mostra os últimos textos que você copiou.",
  "Alt+Shift+C abre a conta rápida. Tente “100 usd em reais”.",
];

/* Trilho do painel: mascote, bloquear, desligar e aparencia. */
const rb = (ic, rot, f, cls = "rb") =>
  el("button", { className: cls, title: rot, ariaLabel: rot, onclick: f }, icone(ic), cls.includes("rl") ? rot : null);
function pintaTrilho() {
  $("#trilho").replaceChildren(
    el(
      "button",
      { className: "avatar", title: "Visão geral", ariaLabel: "Visão geral", onclick: () => ir("geral") },
      el("img", { src: "img/devito-rosto.png", alt: "" }),
    ),
    rb("bloquear", "Bloquear o PC", () => tenta(() => invoke("pc_bloquear"))),
    rb("desligar", "Desligar, reiniciar ou suspender", () => energiaDlg()),
    el("div", { className: "vao" }),
    rb("fundo", "Fundo", () => ir("temas"), "rb rl"),
    rb("temas", "Temas", () => ir("temas"), "rb rl"),
    rb("recolher", "Recolher", () => recolher(), "rb rl"),
  );
}
function energiaDlg() {
  abrirPainel();
  const fecha = () => d.remove(),
    faz = (acao, perg) => async () => {
      if (perg && !confirm(perg)) return;
      fecha();
      await tenta(() =>
        invoke(acao === "bloquear" ? "pc_bloquear" : "pc_desligar", acao === "bloquear" ? {} : { acao }),
      );
    };
  const d = el(
    "div",
    { className: "dlg", onclick: (e) => e.target === d && fecha() },
    el(
      "div",
      { role: "dialog", ariaLabel: "Energia" },
      el("h2", { textContent: "Desligar o PC" }),
      el("p", { className: "fr", textContent: "Salve o que estiver aberto antes." }),
      el(
        "div",
        { className: "fm" },
        el("button", { textContent: "Bloquear", onclick: faz("bloquear") }),
        el("button", { textContent: "Suspender", onclick: faz("suspender") }),
        el("button", { textContent: "Reiniciar", onclick: faz("reiniciar", "Reiniciar o PC agora?") }),
        el("button", { className: "pri", textContent: "Desligar", onclick: faz("desligar", "Desligar o PC agora?") }),
      ),
      el("button", { textContent: "Cancelar", onclick: fecha }),
    ),
  );
  document.body.append(d);
  d.querySelector("button").focus();
}
SIS.then((s) => {
  if (!s.usuario) return;
  $("#quem").replaceChildren(el("div", {}, el("b", { textContent: s.usuario }), s.pc));
});

/* Gravar a tela: o Windows mostra a escolha do que gravar; o video vai aos pedacos para Videos\Devito. */
async function gravar() {
  if (grav) return grav.stop();
  // A escolha do que gravar aparece dentro do Devito: o painel precisa estar aberto.
  await irModo("painel");
  segura = true;
  let s;
  const alt = { 720: 720, 1080: 1080 }[GRAV.qual];
  try {
    s = await navigator.mediaDevices.getDisplayMedia({
      video: { frameRate: GRAV.fps, ...(alt ? { height: { max: alt } } : {}) },
      audio: GRAV.som,
    });
  } catch (e) {
    if (e.name !== "NotAllowedError" && e.name !== "AbortError") aviso("Não deu para gravar: " + e.message);
    return;
  } finally {
    setTimeout(() => (segura = false), 500);
  }
  // Microfone e som do PC viram uma trilha só.
  let mic = null,
    ctx = null;
  if (GRAV.mic)
    try {
      mic = await navigator.mediaDevices.getUserMedia({ audio: { echoCancellation: true, noiseSuppression: true } });
    } catch {
      aviso("Sem acesso ao microfone: gravando sem ele.");
    }
  const sons = [s, mic].filter((x) => x?.getAudioTracks().length),
    trilhas = [...s.getVideoTracks()];
  if (sons.length > 1) {
    ctx = new AudioContext();
    const dst = ctx.createMediaStreamDestination();
    sons.forEach((x) => ctx.createMediaStreamSource(x).connect(dst));
    trilhas.push(...dst.stream.getAudioTracks());
  } else if (sons.length) trilhas.push(...sons[0].getAudioTracks());
  const tipo = [
    "video/mp4;codecs=avc1.640028,mp4a.40.2",
    "video/mp4;codecs=avc1,opus",
    "video/mp4",
    "video/webm;codecs=vp9,opus",
    "video/webm;codecs=vp8,opus",
    "video/webm",
  ].find((t) => MediaRecorder.isTypeSupported(t));
  const ext = tipo.startsWith("video/mp4") ? ".mp4" : ".webm";
  const d = new Date(),
    z = (n) => String(n).padStart(2, "0"),
    nome =
      `Devito-${d.getFullYear()}-${z(d.getMonth() + 1)}-${z(d.getDate())}_${z(d.getHours())}-${z(d.getMinutes())}-${z(d.getSeconds())}` +
      ext;
  const r = new MediaRecorder(new MediaStream(trilhas), {
    mimeType: tipo,
    videoBitsPerSecond: { 720: 4e6, 1080: 8e6 }[GRAV.qual] || 12e6,
  });
  let fila = Promise.resolve(),
    erro = null;
  r.ondataavailable = (e) => {
    if (!e.data.size) return;
    fila = fila.then(async () => {
      try {
        await invoke("gravacao_parte", new Uint8Array(await e.data.arrayBuffer()), { headers: { nome } });
      } catch (x) {
        erro = x;
      }
    });
  };
  r.onstop = async () => {
    s.getTracks().forEach((t) => t.stop());
    mic?.getTracks().forEach((t) => t.stop());
    ctx?.close();
    await fila;
    grav = null;
    recUI(false);
    if (erro) return aviso("A gravação parou com erro: " + erro);
    // Quem conta que ficou pronto é a ilha.
    await tenta(() => invoke("gravacao_fim", { nome, abrir: true }));
  };
  s.getVideoTracks()[0].addEventListener("ended", () => r.state !== "inactive" && r.stop());
  r.start(1000);
  grav = r;
  recUI(true);
  recolher();
}
const recUI = (on) => invoke("gravando", { sim: on });
window.aoTemaIlha = () => pintaTrilho();
pintaTrilho();
