/* WhatsApp e Instagram dentro da ilha: a aba reserva a area e o Devito poe a pagina em cima dela. */
let socQual = "whatsapp";
function abrirSocial(qual) {
  socQual = qual;
  if (atual === "social" && palco.firstChild) ir("social");
  return abrirPainel("social");
}
ABAS.social = [
  "Mensagens",
  (tela) => {
    tela.className = "soc";
    const lugar = el("div", { className: "soc-area" }),
      seg = el("div", { className: "seg" }),
      dica = el("small", { className: "fr" });
    let vivo = true;
    /* A pagina vem por cima da ilha; o botao fica nesta barra e pede a lista para ela. */
    const num = el("span", { className: "num", hidden: true }),
      conta = (n) => {
        num.hidden = !n;
        num.textContent = n || "";
      };
    const marc = el(
      "button",
      {
        type: "button",
        className: "marcadas",
        title: "Mensagens marcadas",
        onclick: () =>
          tenta(async () => {
            const n = await invoke("social_marcadas", { cor: TEMA.cor });
            if (n == null) aviso("Espere o WhatsApp terminar de abrir.");
            else conta(n);
          }),
      },
      icone("marcadas"),
      "Marcadas",
      num,
    );
    const vigia = setInterval(() => {
      if (socQual === "whatsapp" && painelPronto)
        invoke("social_marcadas", { cor: null })
          .then((n) => conta(n))
          .catch(() => {});
    }, 3000);
    const mostra = async () => {
      if (!vivo || !painelPronto || $(".dlg")) return;
      const nome = ATALHOS[socQual][0];
      seg.replaceChildren(
        ...["whatsapp", "instagram"].map((k) =>
          el("button", {
            className: k === socQual ? "on" : "",
            textContent: ATALHOS[k][0],
            onclick: () => {
              socQual = k;
              mostra();
            },
          }),
        ),
      );
      dica.textContent = socQual === "whatsapp" ? "Alt+clique numa mensagem para marcar." : "";
      marc.hidden = socQual !== "whatsapp";
      lugar.textContent = `Abrindo o ${nome}…`;
      const r = lugar.getBoundingClientRect();
      usouMensagens = Date.now();
      try {
        await invoke("social_mostrar", { qual: socQual, area: [r.x, r.y, r.width, r.height] });
      } catch (e) {
        lugar.textContent = `Não consegui abrir o ${nome}. ${e}`;
      }
    };
    const esconde = () => {
      usouMensagens = Date.now();
      return tenta(() => invoke("social_esconder"));
    };
    /* A pergunta de desligar o PC aparece na ilha; a pagina sai da frente enquanto isso. */
    const ob = new MutationObserver(() => ($(".dlg") ? esconde() : mostra()));
    ob.observe(document.body, { childList: true });
    tela.append(el("div", { className: "soc-topo" }, seg, dica, marc), lugar);
    aoPainel = mostra;
    aoFechar = esconde;
    mostra();
    return () => {
      vivo = false;
      clearInterval(vigia);
      ob.disconnect();
      aoPainel = aoFechar = null;
      esconde();
    };
  },
];
listen("social", (e) =>
  modo === "painel" && atual === "social" && socQual === e.payload ? recolher() : abrirSocial(e.payload),
);
listen("social-fora", () => {
  if (modo === "painel" && atual === "social" && !segura && !document.hasFocus()) recolher();
});
