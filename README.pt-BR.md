# ARA 1223 · Assistente de Entregas

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demo do ARA 1223](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1223 logo" width="96" align="left">

**Transforma status de entregas em uma fila priorizada de mensagens e tarefas.**

Automatiza tarefas repetitivas de entregas: lê status e ETAs e redige mensagens priorizadas ao cliente em EN, PT ou ES.

<br clear="left">

![Página do ARA 1223](assets/print.png)

## O que faz

- Automatiza tarefas repetitivas de entregas: lê status e ETAs e redige mensagens priorizadas ao cliente em EN, PT ou ES.
- Página trilíngue: interface completa em inglês (padrão), português e espanhol, seletor EN/PT/ES visível, preferência salva em `localStorage`, layout responsivo nos três idiomas.
- API JSON local e CLI com demo determinística offline (dados fictícios, data de referência fixa 2026-12-17) e gráfico gerado pelo próprio agente.

![Gráfico do ARA 1223 gerado pelo agente](assets/grafico.svg)

## Exemplo real (demo determinística)

```console
$ ./bin/ara1223 demo
ARA 1223 Delivery Assistant — demo (fictional deliveries) (2026-12-17)
Deliveries: 8 · Urgent: 3 · Messages drafted: 6 · Tasks: 2
  [P1] D2 reschedule — Hi Bruno, we could not deliver D2. What time works best to reschedule?
  [P1] D1 arriving_soon — Hi Ana! Your delivery D1 arrives in about 9 min. Can you receive it?
  [P1] D3 apologize_delay — Hi Carla, sorry for the delay on delivery D3; new ETA ~55 min.
  [P2] D6 on_the_way — Hi Fabio! Your delivery D6 is on the way (ETA ~42 min).
  [P2] D4 prepare_label — Internal task: print the label and pick delivery D4 for Diego.
  [P2] D7 prepare_label — Internal task: print the label and pick delivery D7 for Gabi.
  [P3] D5 thank_you — Thank you, Elisa! Delivery D5 is complete. Please rate it when you can.
  [P3] D8 status_update — Hi Heitor! Update on delivery D8: being processed.
Recommendations: rec_urgent, rec_review
```

## Como rodar

Requer apenas a biblioteca padrão / runtime de Rust — zero dependências, sem conta, sem rede externa.

```console
./bin/ara1223 --version
./bin/ara1223 demo
./bin/ara1223 assist exemplo/entregas.json
./bin/ara1223 grafico > assets/grafico.svg
./bin/ara1223 serve        # http://127.0.0.1:12230
make check
```

## API

| Method | Route | Description |
|---|---|---|
| GET | `/` | Trilingual page (EN default / PT / ES) |
| GET | `/api/health` | `{"ok":true,"agente":"ara1223","porta":12230}` |
| GET | `/api/demo` | Deterministic demo result as JSON |
| POST | `/api/assist` | Main analysis; JSON body as in `exemplo/entregas.json` |

## Testes

Os testes cobrem o núcleo, a API HTTP e os três idiomas (chaves i18n equivalentes, seletor, preferência salva e os três READMEs linkados). `make check` também compara o gráfico gerado e roda a demo e o exemplo.

```console
make check
```

## Privacidade

Roda só em `127.0.0.1:12230`. Nada sai da sua máquina: sem telemetria, sem CDN, sem nuvem. A entrada fica no seu navegador/terminal, salvo se você mesmo compartilhar.

## Limites honestos

Redige mensagens localmente e não envia nada: sem SMS, e-mail ou integração com transportadora. Revise sempre antes de enviar pelo seu canal.

## Licença

MIT © 2026 allyxzs. Part of the ARA family (12xx — Work, Business & Production).
