/* Aba PC: fechar programas, limpar o que sobra, o que abre com o Windows e desinstalar. */
const PC_PARTES = {
  programas: [
    "Programas abertos",
    (c) => {
      const cor = el("i"),
        res = el("b"),
        lista = el("div"),
        win = el("div"),
        linhas = new Map();
      let ocupado = false;
      const det = el(
        "details",
        { className: "pc-win" },
        el("summary", { textContent: "Windows e Devito" }),
        el("p", { className: "fr", textContent: "O PC precisa destes, por isso não dá para fechar por aqui." }),
        win,
      );
      c.append(
        el(
          "div",
          { className: "cx pc-mem" },
          el("div", { className: "fr", textContent: "Memória em uso" }),
          res,
          el("div", { className: "pc-barra" }, cor),
        ),
        lista,
        det,
      );
      const fechar = async (p, b) => {
        if (!confirm(`Fechar ${p.nome}?`)) return;
        ocupado = true;
        b.disabled = true;
        b.textContent = "Fechando…";
        await tenta(async () => {
          const antes = p.memoria;
          let n = await invoke("programa_fechar", { exe: p.exe, forcar: false });
          if (
            n &&
            confirm(
              `${p.nome} continua aberto. Ele pode estar perguntando se você quer salvar, ou só ter ido para perto do relógio.\n\nFechar à força? O que não foi salvo nele se perde.`,
            )
          )
            n = await invoke("programa_fechar", { exe: p.exe, forcar: true });
          aviso(n ? `${p.nome} continua aberto.` : `${p.nome} fechado. Ele usava ${tam(antes)}.`);
        });
        ocupado = false;
        b.disabled = false;
        b.textContent = "Fechar";
        f();
      };
      const linhaDe = (p) => {
        let x = linhas.get(p.exe);
        if (!x) {
          const d = el("small"),
            b = p.protegido
              ? null
              : el("button", { textContent: "Fechar", ariaLabel: "Fechar " + p.nome, onclick: () => fechar(x.p, b) }),
            m = el("b", { className: "pc-n" });
          x = { d, m, e: linha(p.nome, null, m, b) };
          x.e.firstChild.append(d);
          linhas.set(p.exe, x);
        }
        x.p = p;
        x.m.textContent = tam(p.memoria);
        x.d.textContent =
          [
            p.partes > 1 ? `${p.partes} partes` : "",
            p.uso >= 0.5 ? `${p.uso.toFixed(1).replace(".", ",")}% do processador` : "",
          ]
            .filter(Boolean)
            .join(" · ") || "parado";
        return x.e;
      };
      /* So troca a ordem das linhas quando ela muda e ninguem esta clicando. */
      const poe = (e, l) => {
        if (l.length !== e.children.length || l.some((x, i) => e.children[i] !== x)) e.replaceChildren(...l);
      };
      const f = () =>
        tenta(async () => {
          const n = ultimo?.nucleos || 1,
            l = (await invoke("pc_programas")).map((p) => ({ ...p, uso: p.cpu / n }));
          if (ocupado || c.querySelector("button:active")) return;
          const meus = l.filter((p) => !p.protegido && p.memoria > 5e6),
            so = l.filter((p) => p.protegido);
          poe(lista, meus.slice(0, 30).map(linhaDe));
          poe(win, so.slice(0, 15).map(linhaDe));
          det.firstChild.textContent = `Windows e Devito (${tam(so.reduce((a, p) => a + p.memoria, 0))})`;
          for (const k of linhas.keys()) if (!l.some((p) => p.exe === k)) linhas.delete(k);
          if (ultimo) {
            const v = Math.round((ultimo.mem_usada / ultimo.mem_total) * 100);
            res.textContent = `${tam(ultimo.mem_usada)} de ${tam(ultimo.mem_total)} (${v}%)`;
            cor.style.width = v + "%";
            cor.className = v > 85 ? "alto" : "";
          }
        });
      f();
      const t = setInterval(f, 3000);
      return () => clearInterval(t);
    },
  ],
  limpeza: [
    "Limpeza",
    (c) => {
      const lista = el("div"),
        b = el("button", { className: "pri", textContent: "Limpar", disabled: true });
      let itens = [],
        marcados = null;
      c.append(
        el("p", {
          className: "fr",
          textContent: "Arquivos que sobraram e você não precisa mais. Nada é apagado antes de você confirmar.",
        }),
        lista,
        el(
          "div",
          { className: "fm" },
          b,
          bot("Verificar de novo", () => ver()),
        ),
        linha(
          "Restos de atualizações e arquivos grandes",
          "O próprio Windows mostra o que dá para remover.",
          bot("Abrir no Windows", () => invoke("windows_tela", { qual: "disco" })),
        ),
      );
      const escolha = () => itens.filter((i) => marcados.has(i.id) && i.arquivos),
        total = () => {
          const s = escolha().reduce((a, i) => a + i.bytes, 0);
          b.disabled = !escolha().length;
          b.textContent = escolha().length ? `Limpar ${tam(s)}` : "Nada para limpar";
        };
      const ver = async () => {
        b.disabled = true;
        b.textContent = "Verificando…";
        itens = await invoke("sobras_ver");
        marcados ??= new Set(itens.filter((i) => i.marcado).map((i) => i.id));
        lista.replaceChildren(
          ...itens.map((i) => {
            const x = el("input", {
              type: "checkbox",
              checked: marcados.has(i.id) && i.arquivos > 0,
              disabled: !i.arquivos,
              onchange: () => {
                x.checked ? marcados.add(i.id) : marcados.delete(i.id);
                total();
              },
            });
            return el(
              "label",
              { className: "li" },
              x,
              el("div", {}, i.titulo, el("small", { textContent: i.desc + (i.obs ? " " + i.obs : "") })),
              el("b", { className: "pc-n", textContent: i.arquivos ? tam(i.bytes) : "vazio" }),
            );
          }),
        );
        total();
      };
      b.onclick = () =>
        tenta(async () => {
          const l = escolha();
          if (
            !confirm(
              `Apagar de vez?\n\n${l.map((i) => `• ${i.titulo}: ${tam(i.bytes)}`).join("\n")}\n\nNão dá para desfazer.`,
            )
          )
            return;
          b.disabled = true;
          b.textContent = "Limpando…";
          const r = await invoke("sobras_limpar", { ids: l.map((i) => i.id) });
          aviso(`${tam(r.bytes)} liberados.` + (r.em_uso ? ` ${r.em_uso} arquivos estavam em uso e ficaram.` : ""));
          await ver();
        });
      tenta(ver);
    },
  ],
  inicio: [
    "Abre com o Windows",
    (c) => {
      const lista = el("div");
      c.append(
        el("p", {
          className: "fr",
          textContent:
            "Desligue o que não precisa abrir sozinho: o PC liga mais rápido e sobra memória. O programa continua instalado.",
        }),
        lista,
        linha(
          "Aplicativos da Loja",
          "Alguns só aparecem na lista do Windows.",
          bot("Abrir no Windows", () => invoke("windows_tela", { qual: "inicio" })),
        ),
      );
      const ver = async () => {
        const l = await invoke("inicio_lista");
        lista.replaceChildren(
          ...(l.length
            ? l.map((i) =>
                linha(
                  i.nome,
                  (i.sumiu
                    ? "O programa não existe mais neste PC."
                    : i.ligado
                      ? "Abre junto com o Windows."
                      : "Não abre sozinho.") + (i.admin ? " O Windows pede permissão." : ""),
                  i.sumiu && !i.ligado
                    ? null
                    : el("button", {
                        className: i.ligado ? "" : "pri",
                        textContent: i.ligado ? "Desligar" : "Ligar",
                        ariaLabel: (i.ligado ? "Desligar " : "Ligar ") + i.nome,
                        onclick: async (e) => {
                          e.target.disabled = true;
                          await tenta(() => invoke("inicio_mudar", { id: i.id, ligar: !i.ligado }));
                          await tenta(ver);
                        },
                      }),
                ),
              )
            : [el("p", { textContent: "Nenhum programa abre sozinho." })]),
        );
      };
      tenta(ver);
    },
  ],
  instalados: [
    "Desinstalar",
    (c) => {
      const lista = el("div"),
        q = el("input", {
          type: "text",
          placeholder: "Procurar programa",
          ariaLabel: "Procurar programa",
          oninput: () => pinta(),
        });
      let l = [];
      c.append(
        el("p", {
          className: "fr",
          textContent: "Os maiores primeiro. O desinstalador do próprio programa abre e conduz o resto.",
        }),
        el(
          "div",
          { className: "fm" },
          q,
          bot("Atualizar lista", () => ver()),
        ),
        lista,
        linha(
          "Aplicativos da Loja",
          "Eles ficam na lista do Windows.",
          bot("Abrir no Windows", () => invoke("windows_tela", { qual: "apps" })),
        ),
      );
      const pinta = () => {
        const v = l.filter((p) => semAcento(p.nome + " " + p.autor).includes(semAcento(q.value)));
        lista.replaceChildren(
          ...(v.length
            ? v.map((p) =>
                linha(
                  p.nome,
                  [p.autor, p.apoio ? "Outros programas ou o PC dependem dele." : ""].filter(Boolean).join(" · "),
                  el("b", { className: "pc-n", textContent: p.bytes ? tam(p.bytes) : "" }),
                  p.apoio
                    ? null
                    : bot("Desinstalar", async () => {
                        if (!confirm(`Desinstalar ${p.nome}?\n\nO desinstalador dele vai abrir.`)) return;
                        await invoke("desinstalar", { id: p.id });
                        aviso(`Siga o desinstalador de ${p.nome} na tela.`);
                      }),
                ),
              )
            : [el("p", { textContent: "Nenhum programa com esse nome." })]),
        );
      };
      const ver = async () => {
        const n = await invoke("instalados_lista");
        if (JSON.stringify(n) !== JSON.stringify(l)) {
          l = n;
          pinta();
        }
      };
      tenta(ver);
      const t = setInterval(() => ver().catch(console.error), 5000);
      return () => clearInterval(t);
    },
  ],
};
let pcParte = "programas";
ABAS.pc = [
  "PC",
  (tela) => {
    const c = el("div"),
      seg = el("div", { className: "seg pc-seg" });
    let sai = null;
    const abre = (id) => {
      sai?.();
      pcParte = id;
      seg.replaceChildren(
        ...Object.entries(PC_PARTES).map(([k, [n]]) =>
          el("button", { className: k === id ? "on" : "", textContent: n, onclick: () => abre(k) }),
        ),
      );
      c.replaceChildren();
      sai = PC_PARTES[id][1](c);
    };
    tela.append(...cab("Seu PC", "Feche, limpe e remova o que não precisa."), seg, c);
    abre(pcParte);
    return () => sai?.();
  },
];
