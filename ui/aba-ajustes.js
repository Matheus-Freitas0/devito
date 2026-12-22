/* Aba Ajustes: mudancas do Windows que podem ser aplicadas e desfeitas. */
ABAS.ajustes = [
  "Ajustes",
  (tela) => {
    let falta = [];
    const r = el("p", { className: "fr" }),
      corpo = el("div");
    const todos = (rot, aplicar, perg) =>
      el("button", {
        textContent: rot,
        className: aplicar ? "pri" : "",
        onclick: async (e) => {
          if (!confirm(perg)) return;
          const b = e.target;
          b.disabled = true;
          await tenta(async () => {
            const { feitos: n, falhas, erro } = await invoke("ajustes_todos", { aplicar }),
              ok = n
                ? `${n} ajustes ${aplicar ? "aplicados" : "desfeitos"}.`
                : falhas.length
                  ? ""
                  : aplicar && falta.length
                    ? `Só falta o que você liga ou desliga na tela do Windows: ${falta.join(", ")}.`
                    : "Nada a fazer.";
            aviso(falhas.length ? `${ok} Não deu em ${falhas.length}: ${falhas.join(", ")}. ${erro || ""}`.trim() : ok);
          });
          b.disabled = false;
          f();
        },
      });
    tela.append(
      el("h2", { textContent: "Ajustes do Windows" }),
      r,
      el(
        "div",
        { className: "fm" },
        todos(
          "Resolver tudo",
          true,
          "Aplicar todos os ajustes que faltam? O valor atual de cada um fica guardado para você poder voltar.",
        ),
        todos("Voltar tudo", false, "Voltar todos os ajustes que o Devito mudou?"),
      ),
      corpo,
    );
    const f = () =>
      tenta(async () => {
        const l = await invoke("ajustes_lista");
        falta = l.filter((a) => a.manual && !a.feito).map((a) => a.titulo);
        r.textContent = `${l.filter((a) => a.feito).length} de ${l.length} feitos. O valor anterior é guardado antes de cada mudança. Alguns só valem depois de sair e entrar no Windows.`;
        corpo.replaceChildren(
          ...[...new Set(l.map((a) => a.grupo))].flatMap((g) => [
            el("h3", { textContent: g }),
            ...l
              .filter((a) => a.grupo === g)
              .map((a) => {
                const faz = (cmd) => async (e) => {
                  e.target.disabled = true;
                  await tenta(() => invoke(cmd, { id: a.id }));
                  f();
                };
                return el(
                  "div",
                  { className: "li" },
                  el(
                    "div",
                    {},
                    a.titulo,
                    el("small", { textContent: a.desc + (a.admin ? " O Windows pede permissão." : "") }),
                  ),
                  a.feito ? el("span", { className: "ok", textContent: "Feito" }) : null,
                  a.pode_voltar ? el("button", { textContent: "Voltar", onclick: faz("ajuste_voltar") }) : null,
                  a.feito && !a.manual
                    ? null
                    : el("button", {
                        className: a.feito ? "" : "pri",
                        textContent: a.manual ? "Abrir configuração" : "Aplicar",
                        onclick: faz("ajuste_aplicar"),
                      }),
                );
              }),
          ]),
        );
      });
    f();
  },
];
