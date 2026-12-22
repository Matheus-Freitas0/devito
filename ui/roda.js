/* A roda do menu do mouse: o mesmo desenho no menu e na tela de personalizar. Icones feitos para o Devito. */
const RODA = { lado: 392, fora: 184, dentro: 76, meio: 132 };
// prettier-ignore
const IC_RODA = {
  "copiar": '<rect x="9" y="9" width="11" height="11" rx="2"/><path d="M5 15V6a2 2 0 0 1 2-2h8"/>',
  "colar": '<rect x="5" y="5" width="14" height="16" rx="2"/><path d="M9 5V3h6v2M12 10v6M9.5 13.5 12 16l2.5-2.5"/>',
  "recortar": '<circle cx="6" cy="18" r="2.5"/><circle cx="18" cy="18" r="2.5"/><path d="M7.5 16 17 4M16.5 16 7 4"/>',
  "desfazer": '<path d="M9 6 4 11l5 5"/><path d="M4 11h10a5 5 0 0 1 0 10h-3"/>',
  "refazer": '<path d="m15 6 5 5-5 5"/><path d="M20 11H10a5 5 0 0 0 0 10h3"/>',
  "tudo": '<path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3"/><rect x="8" y="8" width="8" height="8" rx="1"/>',
  "salvar": '<path d="M5 4h11l4 4v11a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1z"/><path d="M8 4v5h7V4M8 20v-6h8v6"/>',
  "localizar": '<circle cx="11" cy="11" r="6.5"/><path d="m16 16 5 5"/>',
  "colados": '<rect x="4" y="5" width="16" height="16" rx="2"/><path d="M9 5V3h6v2M8 11h8M8 15h5"/>',
  "emoji": '<circle cx="12" cy="12" r="9"/><path d="M8.5 14.5a4.5 4.5 0 0 0 7 0M9 9.5h.01M15 9.5h.01"/>',
  "traduzir": '<path d="M4 5h9M8.5 3v2M6 5c0 4 3 7 6 8M11 5c-.5 4-3.5 7.5-7 9M13 21l4-9 4 9M14.5 18h5"/>',
  "nova-pasta": '<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 11v5M9.5 13.5h5"/>',
  "copiar-caminho": '<path d="M10 14a4 4 0 0 0 6 .4l3-3a4 4 0 0 0-5.7-5.7L12 7"/><path d="M14 10a4 4 0 0 0-6-.4l-3 3a4 4 0 0 0 5.7 5.7L12 17"/>',
  "terminal": '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="m7 9 3 3-3 3M13 15h4"/>',
  "acima": '<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M12 17v-6M9.5 13.5 12 11l2.5 2.5"/>',
  "renomear": '<path d="m4 20 1-4L16 5l3 3L8 19zM14 7l3 3"/>',
  "aba": '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 8.5h18M8.5 4v4.5M12 11.5v5M9.5 14h5"/>',
  "reabrir": '<path d="M4 12a8 8 0 1 0 2.5-5.8"/><path d="M4 4v5h5M12 8v4l3 2"/>',
  "fechar-aba": '<rect x="4" y="4" width="16" height="16" rx="3"/><path d="m9 9 6 6M15 9l-6 6"/>',
  "atualizar": '<path d="M20 12a8 8 0 1 1-2.5-5.8"/><path d="M20 4v5h-5"/>',
  "voltar": '<path d="M20 12H4M10 6l-6 6 6 6"/>',
  "avancar": '<path d="M4 12h16M14 6l6 6-6 6"/>',
  "anonima": '<path d="M3 11h18M6 11l1.5-6h9L18 11"/><circle cx="7.5" cy="16" r="3"/><circle cx="16.5" cy="16" r="3"/><path d="M10.5 15.5c1-.7 2-.7 3 0"/>',
  "favoritar": '<path d="m12 3.5 2.6 5.4 5.9.8-4.3 4.1 1 5.9-5.2-2.8-5.2 2.8 1-5.9L3.5 9.7l5.9-.8z"/>',
  "historico": '<circle cx="12" cy="12" r="9"/><path d="M12 7v5l3.5 2"/>',
  "minimizar": '<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M8 16h8"/>',
  "maximizar": '<path d="M14 4h6v6M20 4l-7 7M10 20H4v-6M4 20l7-7"/>',
  "mesa": '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 20h8M12 16v4"/>',
  "captura": '<path d="M4 8V5a1 1 0 0 1 1-1h3M16 4h3a1 1 0 0 1 1 1v3M20 16v3a1 1 0 0 1-1 1h-3M8 20H5a1 1 0 0 1-1-1v-3"/><circle cx="12" cy="12" r="3"/>',
  "tocar": '<path d="M5 5v14l8-7zM16 6v12M20 6v12"/>',
  "proxima": '<path d="M5 5v14l10-7zM19 5v14"/>',
  "mudo": '<path d="M4 9.5v5h3.5L12 19V5L7.5 9.5zM16 9.5l5 5M21 9.5l-5 5"/>',
  "explorador": '<path d="M3 7a2 2 0 0 1 2-2h4l2 2.5h8a2 2 0 0 1 2 2V18a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  "downloads": '<path d="M12 4v11M7.5 10.5 12 15l4.5-4.5M4 20h16"/>',
  "lixeira": '<path d="M4 7h16M9 7V4h6v3M6 7l1 13h10l1-13M10 11v5M14 11v5"/>',
  "papel": '<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="2"/><path d="m21 16-5-5-9 9"/>',
  "tela": '<rect x="3" y="4" width="18" height="12" rx="2"/><path d="M8 21h8M12 16v5M7 12h4"/>',
  "config": '<path d="M4 7h9M17 7h3M4 17h3M11 17h9"/><circle cx="15" cy="7" r="2"/><circle cx="9" cy="17" r="2"/>',
  "tarefas": '<path d="M3 12h4l3-8 4 16 3-8h4"/>',
  "bloquear": '<rect x="5" y="11" width="14" height="10" rx="2"/><path d="M8 11V7a4 4 0 0 1 8 0v4"/>',
  "painel": "",
  "ilha": '<path d="M3 12s3.5-6 9-6 9 6 9 6-3.5 6-9 6-9-6-9-6z"/><path d="M4 4l16 16"/>',
  "gravar": '<rect x="3" y="6" width="13" height="12" rx="2"/><path d="m16 10 5-3v10l-5-3z"/>',
  "correio": '<rect x="3" y="5" width="18" height="14" rx="2"/><path d="m3 7 9 6 9-6"/>',
  "whatsapp": '<path d="M21 12a8.5 8.5 0 0 1-12.6 7.4L3 21l1.6-5.2A8.5 8.5 0 1 1 21 12z"/><path d="M9 9.5c0 3 2.5 5.5 5.5 5.5l1-1.5-2-1-1 1c-1 0-2-1-2-2l1-1-1-2z"/>',
  "instagram": '<rect x="3" y="3" width="18" height="18" rx="5"/><circle cx="12" cy="12" r="4"/><circle cx="17.5" cy="6.5" r=".8"/>',
};
const nsvg = (t, a) => {
  const e = document.createElementNS("http://www.w3.org/2000/svg", t);
  for (const k in a) k === "style" ? (e.style.cssText = a[k]) : e.setAttribute(k, a[k]);
  return e;
};
/* Desenho fixo daqui; programas do usuario usam a imagem do proprio Windows, ou a primeira letra. */
function iconeRoda(id, nome, img) {
  if (id === "painel")
    return el("img", { className: "ic-r rosto", src: "img/devito-rosto.png", alt: "", draggable: false });
  if (img) return el("img", { className: "ic-r", src: img, alt: "", draggable: false });
  if (!IC_RODA[id]) return el("span", { className: "ic-r letra", textContent: (nome.trim()[0] || "?").toUpperCase() });
  const s = nsvg("svg", { viewBox: "0 0 24 24", class: "ic-r", "aria-hidden": "true" });
  s.innerHTML = IC_RODA[id];
  return s;
}
const angulo = (k, n) => -Math.PI / 2 + (k * 2 * Math.PI) / n;
const lugarNaRoda = (k, n) => {
  const a = angulo(k, n),
    c = RODA.lado / 2;
  return { left: c + Math.cos(a) * RODA.meio + "px", top: c + Math.sin(a) * RODA.meio + "px" };
};
const naDirecao = (x, y, n) => Math.round((Math.atan2(y, x) + Math.PI / 2 + 2 * Math.PI) / ((2 * Math.PI) / n)) % n;
/* Quanto a fatia apontada anda para fora. */
const salto = (a) => `--dx:${(Math.cos(a) * 8).toFixed(1)}px;--dy:${(Math.sin(a) * 8).toFixed(1)}px`;
function fatia(k, n) {
  const c = RODA.lado / 2,
    m = Math.min(Math.PI / n, Math.PI * 0.999),
    a = angulo(k, n),
    p = (r, g) => `${(c + Math.cos(g) * r).toFixed(2)} ${(c + Math.sin(g) * r).toFixed(2)}`,
    g = 2.5,
    f = n > 1 ? g / RODA.fora : 0,
    d = n > 1 ? g / RODA.dentro : 0,
    L = m * 2 > Math.PI ? 1 : 0;
  return nsvg("path", {
    class: "fatia",
    "data-k": k,
    style: salto(a),
    d: `M${p(RODA.fora, a - m + f)}A${RODA.fora} ${RODA.fora} 0 ${L} 1 ${p(RODA.fora, a + m - f)}L${p(RODA.dentro, a + m - d)}A${RODA.dentro} ${RODA.dentro} 0 ${L} 0 ${p(RODA.dentro, a - m + d)}Z`,
  });
}
/* itens: [{id, nome}]. icones: imagens por id. meio: o que vai no centro. */
function desenhaRoda(itens, icones, meio) {
  const s = nsvg("svg", { viewBox: `0 0 ${RODA.lado} ${RODA.lado}`, class: "fatias", "aria-hidden": "true" });
  s.append(...itens.map((_, k) => fatia(k, itens.length)));
  const pecas = itens.map((it, k) =>
    el(
      "div",
      { className: "ri", "data-id": it.id, style: lugarNaRoda(k, itens.length) },
      iconeRoda(it.id, it.nome, icones[it.id]),
      el("span", { textContent: it.nome }),
    ),
  );
  pecas.forEach((p, k) => (p.style.cssText += ";" + salto(angulo(k, itens.length))));
  return el("div", { className: "roda" }, s, ...pecas, el("div", { className: "miolo" }, ...meio));
}
