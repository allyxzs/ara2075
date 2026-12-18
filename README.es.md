<p align="center"><img src="assets/demo.gif" alt="ARA 2075 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2075 logo" width="120"></p>

# ARA 2075 — Augmented Reality World Builder

**Capas de RA, anclas y escenarios cotidianos — revisados en estabilidad y consentimiento antes de construir.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2075/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 2075 es un cuaderno de planificación para mundos de realidad aumentada: lista anclas (plano, imagen, geo, objeto, rostro) por escenario y capa, y estima la estabilidad de seguimiento según tipo de ancla, luz, textura y oclusión, marca anclas en rostro/cuerpo sin consentimiento y anclas persistentes en personas, avisa de la saturación y estima la batería.

- Escena callejera con overlay de RA y etiquetas flotantes (cian)
- Modelo de estabilidad transparente + alertas de consentimiento/saturación
- Interfaz trilingüe EN (por defecto) / PT / ES con preferencia guardada
- CLI + API JSON local, demo determinista offline

## Interfaz

![ARA 2075](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Ejecutar localmente

Sin crates externos. Rust, solo biblioteca estándar.

```bash
./bin/ara2075 demo
./bin/ara2075 build exemplo/cenas.json
./bin/ara2075 grafico assets/grafico.svg
./bin/ara2075 serve   # http://127.0.0.1:20750
make check
```

## Demo determinista

```text
ARA 2075 — Augmented Reality World Builder (demo, 2026-12-18)
- Bus stop sign      Commute   transit  geo     stability  60.1 
- Cafe menu board    Commute   food     image   stability  77.8 
- Crossing warning   Commute   safety   plane   stability  61.6 
- Museum plaque      Culture   history  image   stability  83.6 
- Statue overlay     Culture   history  object  stability  73.4 
- Face filter ad     Shopping  ads      face    stability  67.3 [consent,people_persistent]
- Shop window price  Shopping  ads      plane   stability  64.5 
- Park tree label    Park      nature   geo     stability  47.4 [unstable]
8 anchors · 6 layers · mean stability 67.0 · est. battery 96 min
  ! ask_consent: Face filter ad
  ! no_persist_people: Face filter ad
  ! improve_anchor: Park tree label
```

## Entrada de ejemplo

[`exemplo/cenas.json`](exemplo/cenas.json) — datos ficticios y fijos (fecha de referencia 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2075","porta":20750}` |
| GET | `/api/demo` | deterministic demo (JSON) |
| POST | `/api/build` | main computation (JSON in/out) |

## Pruebas

```bash
make check
```

La UI trilingüe (EN por defecto / PT / ES, preferencia guardada) y los READMEs están cubiertos por pruebas, incluidos conjuntos de claves i18n iguales.

## Privacidad

Local-first: escucha solo en `127.0.0.1`, sin red externa, sin CDN, sin telemetría, solo biblioteca estándar, cero dependencias. Tus datos nunca salen de tu máquina.

## Límites honestos

Solo ayuda de planificación: estabilidad y batería son heurísticas transparentes, no mediciones de un visor o SDK real, ni consejo de seguridad para overlays en el tráfico. No renderiza RA real.

## Licencia

MIT — ver [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
