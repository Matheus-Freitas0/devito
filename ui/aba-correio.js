/* Aba E-mail: conectar em passos simples, ver a lista, ler, responder e baixar anexos. */
/* Pegar a senha de app leva para o navegador e recolhe a ilha: ao voltar, continua na mesma etapa. A senha nunca fica aqui. */
let emEtapa = null,
  emTodas = false,
  emCaixa = null,
  emAberta = null; // a mensagem aberta volta quando a ilha reabre
/* Rascunhos por mensagem, so na memoria: a ilha recolhe sozinha e o que foi escrito nao pode se perder. */
const emRasc = new Map();
let emPinta = null;
/* Tipos que podem executar algo ao abrir. */
const PERIGO =
  /\.(exe|msi|msix|appx|bat|cmd|com|scr|pif|cpl|ps1|vbs?|vbe|jse?|wsf|wsh|hta|lnk|url|reg|jar|iso|img|vhdx?|chm|dll|docm|xlsm|pptm|html?|svg|one)$/i;
ABAS.correio = [
  "E-mail",
  (tela) => {
    const c = el("div");
    let vivo = true;
    tela.append(
      ...cab("E-mail", "Clique numa mensagem para ler aqui. Ela só fica marcada como lida se você pedir."),
      c,
    );
    const nota = (t) => el("p", { className: "fr", textContent: t }),
      poe = (...x) => {
        if (vivo) c.replaceChildren(...x.filter(Boolean));
      };
    const quando = (d) => {
      const x = new Date(d);
      return isNaN(x)
        ? ""
        : x.toLocaleString("pt-BR", { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
    };
    const quem = (d) => d.replace(/\s*<[^>]*>\s*$/, "").replace(/^"|"$/g, "") || d;
    const abre = (url) => invoke("link_abrir", { url });
    const sair = bot("Desconectar", async () => {
      if (!confirm("Desconectar este e-mail do Devito? A senha guardada é apagada.")) return;
      await invoke("email_sair");
      emCaixa = emAberta = null;
      emRasc.clear();
      inicio();
    });
    const caixa = (x) => {
      emEtapa = null;
      emAberta = null;
      emCaixa = x;
      const filtro = el(
        "div",
        { className: "seg em-filtro" },
        ...[
          [false, "Não lidos"],
          [true, "Todos"],
        ].map(([v, n]) =>
          el("button", {
            className: emTodas === v ? "on" : "",
            textContent: n,
            onclick: () => {
              if (emTodas !== v) {
                emTodas = v;
                ver();
              }
            },
          }),
        ),
      );
      poe(
        el(
          "div",
          { className: "cx em-conta" },
          el(
            "div",
            {},
            el("b", { textContent: x.conta }),
            el("div", {
              className: "fr",
              textContent: x.nao_lidas
                ? `${x.nao_lidas.toLocaleString("pt-BR")} ${x.nao_lidas === 1 ? "não lido" : "não lidos"}`
                : "Tudo lido por aqui.",
            }),
          ),
          bot(emRasc.has(NOVO) ? "Continuar rascunho" : "Escrever", escreveNovo, true),
          filtro,
          bot("Atualizar", ver),
          x.web ? bot("Abrir no navegador", () => abre(x.web)) : null,
          sair,
        ),
        ...x.cartas.map((m) =>
          el(
            "button",
            { className: "em-item" + (m.lida ? "" : " nova"), onclick: () => abrirCarta(m) },
            el("span", { className: "em-de", textContent: quem(m.de) }),
            el("span", { className: "em-as", textContent: m.assunto || "Sem assunto" }),
            el("small", { className: "fr", textContent: quando(m.data) }),
          ),
        ),
        !x.cartas.length
          ? nota(emTodas ? "A caixa de entrada está vazia." : "Nenhuma mensagem nova.")
          : !emTodas && x.nao_lidas > x.cartas.length
            ? nota(`Mostrando os ${x.cartas.length} mais recentes.`)
            : null,
      );
    };
    let vezCarta = 0;
    const abrirCarta = async (m) => {
      const v = ++vezCarta;
      poe(
        el("div", { className: "fm" }, bot("‹ Voltar", volta)),
        el("h3", { textContent: m.assunto || "Sem assunto" }),
        nota("Abrindo a mensagem…"),
      );
      try {
        const x = { ...(await invoke("email_abrir", { uid: m.uid })), lida: m.lida };
        if (v === vezCarta) {
          emAberta = x;
          ler1(x);
        }
      } catch (e) {
        if (v === vezCarta)
          poe(
            el(
              "div",
              { className: "fm" },
              bot("‹ Voltar", volta),
              bot("Tentar de novo", () => abrirCarta(m), true),
            ),
            el("p", { textContent: String(e) }),
          );
      }
    };
    const volta = () => {
      ++vezCarta;
      emAberta = emPinta = null;
      emCaixa ? caixa(emCaixa) : ver();
    };
    const rascunho = () => ({
      para: "",
      cc: "",
      assunto: "",
      texto: "",
      original: true,
      arqs: [],
      erro: "",
      indo: false,
    });
    const MAX = 25e6;
    /* A caixa de escrever, igual para resposta (x = a mensagem) e para e-mail novo (x = null). Devolve a funcao que a redesenha. */
    const compor = (chave, lugar, x, original) => {
      const pintar = () => {
        const r = emRasc.get(chave);
        if (!r) {
          lugar.replaceChildren(...(x?.respondida ? [nota(x.respondida)] : []));
          return;
        }
        const campo = (k, rot) =>
          el(
            "label",
            { className: "em-campo" },
            el("span", { textContent: rot }),
            el("input", {
              type: "text",
              value: r[k],
              disabled: r.indo,
              spellcheck: k === "assunto",
              oninput: (e) => {
                r[k] = e.target.value;
              },
            }),
          );
        const junta = (l) => {
          l = [...l];
          if (!l.length || r.indo) return;
          if ([...r.arqs, ...l].reduce((s, f) => s + f.size, 0) > MAX)
            return aviso("Os anexos passam de 25 MB no total.");
          r.arqs.push(...l);
          pintar();
        };
        const arq = el("input", { type: "file", multiple: true, hidden: true, onchange: () => junta(arq.files) });
        const t = el("textarea", {
          rows: x ? 8 : 12,
          maxLength: 100000,
          value: r.texto,
          disabled: r.indo,
          placeholder: x ? "Escreva sua resposta" : "Escreva sua mensagem",
          ariaLabel: "Mensagem",
          oninput: (e) => {
            r.texto = e.target.value;
          },
          onpaste: (e) => {
            if (e.clipboardData.files.length && !e.clipboardData.getData("text")) {
              e.preventDefault();
              junta(e.clipboardData.files);
            }
          },
        });
        const envia = async () => {
          if (r.indo) return;
          if (!x && !r.assunto.trim() && !confirm("Enviar sem assunto?")) return;
          const cita = x && r.original ? original() : "",
            envio = crypto.randomUUID();
          r.indo = true;
          r.erro = "";
          pintar();
          const texto =
            r.texto.trimEnd() +
            (cita
              ? `\n\nEm ${quando(x.data)}, ${quem(x.de)} escreveu:\n${cita
                  .split("\n")
                  .map((l) => ("> " + l).trimEnd())
                  .join("\n")}`
              : "");
          try {
            for (const f of r.arqs) {
              let b;
              try {
                b = new Uint8Array(await f.arrayBuffer());
              } catch {
                throw `Não consegui ler ${f.name}. Ele foi movido ou mudado depois de anexado? Tire e anexe de novo.`;
              }
              await invoke("email_anexar", b, {
                headers: { "x-envio": envio, "x-nome": btoa(String.fromCharCode(...new TextEncoder().encode(f.name))) },
              });
            }
            const copia = await invoke("email_enviar", {
              pedido: {
                novo: !x,
                para: r.para,
                cc: r.cc,
                assunto: x ? x.assunto : r.assunto,
                texto,
                id: x?.id || "",
                referencias: x?.referencias || "",
                envio,
                anexos: r.arqs.length,
              },
            });
            const pronto =
              (x ? "Resposta enviada." : "E-mail enviado.") +
              (copia ? "" : " Não consegui guardar uma cópia em Enviados.");
            emRasc.delete(chave);
            if (x) x.respondida = pronto;
            aviso(pronto);
          } catch (e) {
            r.erro = String(e);
            invoke("email_soltar", { envio }).catch(() => {});
            aviso("O envio não foi confirmado. Veja o motivo no e-mail.");
          }
          r.indo = false;
          if (emAberta?.uid === chave) emPinta?.();
        };
        const dom = (a) => a.split("@").pop().toLowerCase(),
          de = x ? x.de.match(/<([^>]*)>/)?.[1] || x.de.trim() : "";
        const descarta = () => {
          if ((r.texto.trim() || r.arqs.length) && !confirm("Descartar este rascunho?")) return;
          emRasc.delete(chave);
          emPinta?.();
        };
        lugar.replaceChildren(
          el(
            "div",
            { className: "cx em-resp" },
            el("b", { textContent: x ? "Responder" : "E-mail novo" }),
            campo("para", "Para"),
            !x || r.cc || r.todos ? campo("cc", "Cópia") : null,
            x ? null : campo("assunto", "Assunto"),
            x?.responder && dom(x.responder) !== dom(de)
              ? el("p", {
                  className: "em-erro",
                  textContent: `Atenção: a resposta vai para ${x.responder}, e não para o endereço de quem enviou (${de}).`,
                })
              : null,
            t,
            r.arqs.length
              ? el(
                  "div",
                  { className: "chips" },
                  ...r.arqs.map((f, i) =>
                    el(
                      "span",
                      { className: "chip" },
                      `${f.name} (${tam(f.size)})`,
                      el("button", {
                        type: "button",
                        className: "em-tira",
                        disabled: r.indo,
                        textContent: "×",
                        ariaLabel: "Tirar " + f.name,
                        onclick: () => {
                          r.arqs.splice(i, 1);
                          pintar();
                        },
                      }),
                    ),
                  ),
                )
              : null,
            x
              ? el(
                  "label",
                  { className: "em-orig" },
                  el("input", {
                    type: "checkbox",
                    checked: r.original,
                    disabled: r.indo,
                    onchange: (e) => {
                      r.original = e.target.checked;
                    },
                  }),
                  " Incluir a mensagem original",
                )
              : null,
            arq,
            el(
              "div",
              { className: "fm" },
              el("button", {
                type: "button",
                className: "pri",
                disabled: r.indo,
                textContent: r.indo ? "Enviando…" : "Enviar",
                onclick: envia,
              }),
              el("button", {
                type: "button",
                disabled: r.indo,
                textContent: "Anexar arquivos",
                onclick: () => arq.click(),
              }),
              el("button", { type: "button", disabled: r.indo, textContent: "Descartar", onclick: descarta }),
            ),
            el("p", { className: "em-erro", role: "alert", textContent: r.erro || "" }),
          ),
        );
      };
      emPinta = pintar;
      return pintar;
    };
    const NOVO = "novo",
      escreveNovo = () => {
        ++vezCarta;
        if (!emRasc.has(NOVO)) emRasc.set(NOVO, rascunho());
        emAberta = { uid: NOVO };
        const l = el("div"),
          pinta = compor(NOVO, l, null, null);
        poe(el("div", { className: "fm" }, bot("‹ Voltar", volta)), l);
        pinta();
        emPinta = () => (emRasc.has(NOVO) ? pinta() : volta());
        if (!emRasc.get(NOVO).para) l.querySelector("input").focus();
        $("main").scrollTop = 0;
      };
    /* O html do remetente fica numa caixa isolada: sem scripts, sem formularios e sem baixar nada sozinho. */
    const ler1 = (x) => {
      const lido = bot("Marcar como lido", async () => {
        await invoke("email_lido", { uid: x.uid });
        x.lida = true;
        const k = emCaixa?.cartas.find((y) => y.uid === x.uid);
        if (k && !k.lida) {
          k.lida = true;
          emCaixa.nao_lidas = Math.max(0, emCaixa.nao_lidas - 1);
          if (!emTodas) emCaixa.cartas = emCaixa.cartas.filter((y) => y !== k);
        }
        lido.remove();
        aviso("Marcado como lido.");
      });
      let corpo = el("pre", { className: "em-texto", textContent: x.texto.trim() || "Esta mensagem não tem texto." }),
        imgs = null;
      if (x.html) {
        corpo = el("iframe", { className: "em-html", title: "Mensagem" });
        corpo.setAttribute("sandbox", "allow-same-origin");
        const doc = () => corpo.contentDocument,
          altura = () => {
            if (doc()?.documentElement) {
              corpo.style.height = "80px";
              corpo.style.height = Math.min(20000, doc().documentElement.scrollHeight + 4) + "px";
            }
          };
        corpo.onload = () => {
          const d = doc();
          if (!d) return;
          altura();
          d.addEventListener("click", (e) => {
            const l = e.target.closest?.("a[href], area[href]");
            if (!l) return;
            e.preventDefault();
            let u;
            try {
              u = new URL(l.getAttribute("href"));
            } catch {
              return;
            }
            if (!/^https?:$/.test(u.protocol)) return aviso("Este link não abre por aqui.");
            if (
              confirm(
                `Abrir este endereço no navegador?\n\n${u.host}${u.protocol === "http:" ? "\n\nEste link não usa conexão segura." : ""}`,
              )
            )
              tenta(() => abre(u.href));
          });
          d.addEventListener("keydown", (e) => {
            if (e.key === "Escape") recolher();
          });
          const fora = [...d.querySelectorAll("img[src]")].filter((i) =>
            /^(https?:)?\/\//i.test(i.getAttribute("src")),
          );
          if (!fora.length) return;
          imgs.hidden = false;
          imgs.onclick = async () => {
            imgs.disabled = true;
            imgs.textContent = "Baixando imagens…";
            const urls = [...new Set(fora.map((i) => i.getAttribute("src")))].slice(0, 80);
            let n = 0;
            const um = async () => {
              while (n < urls.length) {
                const u = urls[n++];
                try {
                  const dado = await invoke("email_imagem", { url: u.replace(/^\/\//, "https://") });
                  for (const i of fora)
                    if (i.getAttribute("src") === u) {
                      i.removeAttribute("srcset");
                      i.onload = altura;
                      i.src = dado;
                    }
                } catch {
                  /* imagem que falhou fica em branco */
                }
              }
            };
            await Promise.all([um(), um(), um(), um()]);
            imgs.hidden = true;
            altura();
          };
        };
        corpo.srcdoc = `<!doctype html><meta charset="utf-8"><style>html{color-scheme:light;background:#fff}body{margin:16px;font:14px/1.5 "Segoe UI",sans-serif;color:#1b1c20;overflow-wrap:anywhere}img{max-width:100%;height:auto}</style>${x.html}`;
      }
      const original = () => (x.texto.trim() || corpo.contentDocument?.body?.innerText || "").trim().slice(0, 50000);
      const resp = el("div"),
        escreve = compor(x.uid, resp, x, original);
      const responde = (todos) => {
        const r = emRasc.get(x.uid) || rascunho();
        if (r.indo) return;
        emRasc.set(x.uid, Object.assign(r, { para: x.responder, cc: todos ? x.outros.join(", ") : "", todos }));
        escreve();
        resp.querySelector("textarea").focus();
        resp.scrollIntoView({ block: "nearest" });
      };
      x.salvos ||= {};
      const anx = el("div", { className: "chips em-anexos" }),
        pintaAnx = () =>
          anx.replaceChildren(
            ...x.anexos.map((a, i) =>
              x.salvos[i]
                ? bot(`✓ ${x.salvos[i]} · mostrar na pasta`, () => invoke("email_anexo_mostrar", { nome: x.salvos[i] }))
                : bot(`Baixar ${a.nome} (${tam(a.bytes)})`, () => baixa([i])),
            ),
            ...(x.anexos.length > 1 && x.anexos.some((_, i) => !x.salvos[i])
              ? [bot("Baixar todos", () => baixa(x.anexos.map((_, i) => i).filter((i) => !x.salvos[i])))]
              : []),
          );
      const baixa = async (quais) => {
        const ruins = quais.map((i) => x.anexos[i].nome).filter((n) => PERIGO.test(n));
        if (
          ruins.length &&
          !confirm(
            `Este tipo de arquivo pode conter um programa:\n\n${ruins.join("\n")}\n\nSó baixe se você confia em quem enviou. Baixar?`,
          )
        )
          return;
        aviso("Baixando…");
        const nomes = await invoke("email_anexos", { uid: x.uid, quais });
        quais.forEach((i, k) => {
          x.salvos[i] = nomes[k];
        });
        pintaAnx();
        aviso(nomes.length === 1 ? "Salvo em Downloads." : `${nomes.length} arquivos salvos em Downloads.`);
      };
      pintaAnx();
      imgs = el("button", {
        textContent: "Mostrar imagens",
        title: "Baixar as imagens avisa ao remetente que você abriu",
        hidden: true,
      });
      poe(
        el(
          "div",
          { className: "fm" },
          bot("‹ Voltar", volta),
          x.responder ? bot("Responder", () => responde(false), true) : null,
          x.responder && x.outros.length ? bot("Responder a todos", () => responde(true)) : null,
          x.lida ? null : lido,
          imgs,
          x.web ? bot("Abrir no navegador", () => abre(x.web)) : null,
        ),
        el(
          "div",
          { className: "em-cab" },
          el("h3", { textContent: x.assunto || "Sem assunto" }),
          el(
            "div",
            {},
            el("b", { textContent: quem(x.de) }),
            " ",
            el("small", { className: "fr", textContent: x.de.match(/<([^>]*)>/)?.[1] || "" }),
          ),
          el("small", {
            className: "fr",
            textContent: [quando(x.data), x.para && "para " + x.para.slice(0, 120)].filter(Boolean).join(" · "),
          }),
        ),
        x.anexos.length ? anx : null,
        resp,
        corpo,
      );
      escreve();
      $("main").scrollTop = 0;
    };
    const ver = async () => {
      poe(nota("Abrindo seu e-mail…"));
      try {
        const x = await invoke("email", { todas: emTodas });
        x ? caixa(x) : emEtapa ? senha(...emEtapa) : inicio();
      } catch (e) {
        poe(
          el("p", { textContent: String(e) }),
          el("div", { className: "fm" }, bot("Tentar de novo", ver, true), sair),
        );
      }
    };
    const inicio = (valor = "") => {
      emEtapa = null;
      const e = el("input", {
          type: "text",
          inputMode: "email",
          placeholder: "nome@gmail.com",
          ariaLabel: "Seu e-mail",
          autocomplete: "off",
          value: valor,
        }),
        b = el("button", { className: "pri", textContent: "Continuar" }),
        er = el("p", { className: "em-erro", role: "alert" });
      poe(
        el(
          "div",
          { className: "cx em-caixa" },
          el("h3", { textContent: "Conectar meu e-mail" }),
          nota("Escreva seu e-mail. O Devito descobre o resto."),
          el(
            "form",
            {
              className: "fm",
              onsubmit: async (ev) => {
                ev.preventDefault();
                b.disabled = true;
                b.textContent = "Procurando…";
                er.textContent = "";
                try {
                  senha(e.value.trim(), await invoke("email_descobrir", { email: e.value }));
                } catch (x) {
                  er.textContent = String(x);
                  b.disabled = false;
                  b.textContent = "Continuar";
                }
              },
            },
            e,
            b,
          ),
          er,
        ),
      );
      e.focus();
    };
    const senha = (email, p) => {
      emEtapa = [email, p];
      const volta = el("button", { type: "button", textContent: "Trocar e-mail", onclick: () => inicio(email) }),
        topo = [el("h3", { textContent: p.nome }), nota(email)];
      if (!p.da)
        return poe(
          el(
            "div",
            { className: "cx em-caixa" },
            ...topo,
            el("p", {
              textContent:
                "A Microsoft não deixa programas como o Devito entrarem com senha. Por enquanto dá só para abrir a caixa no navegador.",
            }),
            el(
              "div",
              { className: "fm" },
              bot("Abrir o e-mail", () => abre(p.web), true),
              volta,
            ),
          ),
        );
      const s = el("input", {
          type: "password",
          placeholder: p.chave ? "Cole aqui a senha de app" : "Senha do e-mail",
          ariaLabel: p.chave ? "Senha de app" : "Senha do e-mail",
          autocomplete: "off",
        }),
        sv = el("input", {
          type: "text",
          value: p.servidor,
          placeholder: "imap.empresa.com.br",
          ariaLabel: "Servidor de e-mail",
        }),
        b = el("button", { className: "pri", textContent: "Conectar" }),
        er = el("p", { className: "em-erro", role: "alert" });
      poe(
        el(
          "div",
          { className: "cx em-caixa" },
          ...topo,
          p.chave
            ? el(
                "ol",
                { className: "em-passos" },
                ...p.passos.map((t, i) =>
                  el(
                    "li",
                    {},
                    t,
                    i
                      ? null
                      : el(
                          "div",
                          {},
                          bot("Abrir a página", () => abre(p.chave)),
                        ),
                  ),
                ),
              )
            : nota("Use a mesma senha com que você entra nesse e-mail."),
          p.chave.includes("google")
            ? el(
                "details",
                {},
                el("summary", { textContent: "A página diz que não está disponível?" }),
                nota(
                  "O Google só libera isso com a verificação em duas etapas ligada. Ligue e volte aqui. Em contas de empresa ou escola, o administrador pode ter bloqueado.",
                ),
                bot("Abrir a segurança da conta", () => abre("https://myaccount.google.com/security")),
              )
            : null,
          el(
            "form",
            {
              onsubmit: async (ev) => {
                ev.preventDefault();
                b.disabled = true;
                b.textContent = "Conectando…";
                er.textContent = "";
                try {
                  const x = await invoke("email_entrar", { email, servidor: sv.value, senha: s.value });
                  s.value = "";
                  caixa(x);
                  aviso("E-mail conectado.");
                } catch (x) {
                  er.textContent = String(x);
                  b.disabled = false;
                  b.textContent = "Conectar";
                  s.select();
                }
              },
            },
            el("div", { className: "fm" }, s, b, volta),
            er,
            el(
              "details",
              { open: !p.servidor },
              el("summary", {
                textContent: p.servidor ? "Servidor: " + p.servidor : "Não achei o servidor. Escreva aqui:",
              }),
              sv,
            ),
          ),
          nota("A senha fica no cofre do Windows, neste PC, e só é guardada se funcionar."),
        ),
      );
      if (!p.chave) s.focus();
    };
    emAberta ? (emAberta.uid === NOVO ? (emRasc.has(NOVO) ? escreveNovo() : volta()) : ler1(emAberta)) : ver();
    return () => {
      vivo = false;
      ++vezCarta;
      emPinta = null;
    };
  },
];
