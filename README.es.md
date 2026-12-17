# ARA 1223 · Asistente de Entregas

**English** · [Português](README.pt-BR.md) · [Español](README.es.md)

![Demostración de ARA 1223](assets/demo.gif)

<img src="assets/logo.svg" alt="ARA 1223 logo" width="96" align="left">

**Convierte estados de entregas en una cola priorizada de mensajes y tareas.**

Automatiza tareas repetitivas de entregas: lee estados y ETAs y redacta mensajes priorizados al cliente en EN, PT o ES.

<br clear="left">

![Página de ARA 1223](assets/print.png)

## Qué hace

- Automatiza tareas repetitivas de entregas: lee estados y ETAs y redacta mensajes priorizados al cliente en EN, PT o ES.
- Página trilingüe: interfaz completa en inglés (predeterminado), portugués y español, selector EN/PT/ES visible, preferencia guardada en `localStorage`, diseño adaptable en los tres idiomas.
- API JSON local y CLI con demostración determinista sin conexión (datos ficticios, fecha de referencia fija 2026-12-17) y gráfico generado por el propio agente.

![Gráfico de ARA 1223 generado por el agente](assets/grafico.svg)

## Ejemplo real (demostración determinista)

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

## Cómo ejecutar

Solo requiere la biblioteca estándar / runtime de Rust — cero dependencias, sin cuenta, sin red externa.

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

## Pruebas

Las pruebas cubren el núcleo, la API HTTP y los tres idiomas (claves i18n equivalentes, selector, preferencia guardada y los tres README enlazados). `make check` también compara el gráfico generado y ejecuta la demostración y el ejemplo.

```console
make check
```

## Privacidad

Se ejecuta solo en `127.0.0.1:12230`. Nada sale de su máquina: sin telemetría, sin CDN, sin nube. La entrada queda en su navegador/terminal, salvo que usted la comparta.

## Límites honestos

Redacta mensajes localmente y no envía nada: sin SMS, correo ni integración con transportistas. Revise siempre antes de enviar por su canal.

## Licencia

MIT © 2026 allyxzs. Part of the ARA family (12xx — Work, Business & Production).
