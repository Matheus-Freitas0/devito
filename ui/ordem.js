/* Atalhos da ilha em Temas: arrastar para ordenar, X para tirar, clicar embaixo para colocar. */
function editorAtalhos(muda) {
  const grade = el("div", { className: "ordem", role: "list", ariaLabel: "Atalhos na ilha" }), resto = el("div", { className: "chips" }), info = el("p", { className: "fr" });
  const lista = () => TEMA.atalhos.filter((id) => ATALHOS[id]);
  const grava = async (l, foco) => { TEMA.atalhos = l; pinta(); if (foco) grade.querySelector(`[data-id="${foco}"]`)?.focus(); await muda({ atalhos: l }); };
  const peca = (id) => {
    const [nome, ic] = ATALHOS[id];
    const p = el("div", { className: "at-b peca", tabIndex: 0, role: "listitem", "data-id": id, ariaLabel: `${nome}. Use as setas para mudar de lugar.`, onkeydown: (e) => {
      const d = { ArrowLeft: -1, ArrowRight: 1, ArrowUp: -4, ArrowDown: 4 }[e.key], l = lista(), i = l.indexOf(id);
      if (e.key === "Delete") { e.preventDefault(); return grava(l.filter((x) => x !== id)); }
      if (!d || e.target !== p) return; e.preventDefault(); const j = i + d; if (j < 0 || j >= l.length) return; l.splice(i, 1); l.splice(j, 0, id); grava(l, id);
    } }, icone(ic), nome, el("button", { className: "tira", textContent: "×", title: "Tirar da ilha", ariaLabel: "Tirar " + nome, onpointerdown: (e) => e.stopPropagation(), onclick: () => grava(lista().filter((x) => x !== id)) }));
    p.addEventListener("pointerdown", (e) => {
      if (e.button) return; e.preventDefault(); p.focus(); const antes = lista().join(); let x0 = e.clientX, y0 = e.clientY, puxou = false;
      const move = (ev) => {
        if (!puxou && Math.hypot(ev.clientX - x0, ev.clientY - y0) < 5) return; puxou = true; p.classList.add("puxando");
        p.style.transform = ""; const alvo = [...grade.children].find((o) => { if (o === p) return false; const r = o.getBoundingClientRect(); return ev.clientX > r.left && ev.clientX < r.right && ev.clientY > r.top && ev.clientY < r.bottom; });
        if (alvo) { const v = p.getBoundingClientRect(), t = [...grade.children]; t.indexOf(alvo) > t.indexOf(p) ? alvo.after(p) : alvo.before(p); const n = p.getBoundingClientRect(); x0 += n.left - v.left; y0 += n.top - v.top; }
        p.style.transform = `translate(${ev.clientX - x0}px,${ev.clientY - y0}px) scale(1.06)`;
      };
      const solta = () => { window.removeEventListener("pointermove", move); window.removeEventListener("pointerup", solta); window.removeEventListener("pointercancel", solta); p.classList.remove("puxando"); p.style.transform = ""; const l = [...grade.children].map((o) => o.dataset.id); if (l.join() !== antes) grava(l, id); };
      /* na janela, porque trocar a peca de lugar solta a captura do mouse */ window.addEventListener("pointermove", move); window.addEventListener("pointerup", solta); window.addEventListener("pointercancel", solta);
    });
    return p;
  };
  const pinta = () => {
    const l = lista(); grade.replaceChildren(...l.map(peca)); info.textContent = l.length >= 8 ? "A ilha está cheia, com 8. Tire um para colocar outro:" : `Clique para colocar na ilha (cabem mais ${8 - l.length}):`;
    resto.replaceChildren(...Object.entries(ATALHOS).filter(([id]) => !l.includes(id)).map(([id, [n]]) => el("button", { className: "chip", textContent: "+ " + n, disabled: l.length >= 8, onclick: () => grava([...l, id]) })));
  };
  pinta(); return [el("h3", { textContent: "Atalhos da ilha" }), el("p", { className: "fr", textContent: "Arraste para mudar a ordem. É assim que eles aparecem ao passar o mouse na cápsula." }), grade, info, resto];
}
