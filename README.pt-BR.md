<p align="center"><img src="assets/demo.gif" alt="ARA 2075 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 2075 logo" width="120"></p>

# ARA 2075 — Augmented Reality World Builder

**Camadas de RA, âncoras e cenários do dia a dia — conferidos em estabilidade e consentimento antes de construir.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara2075/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 2075 é um caderno de planejamento para mundos de realidade aumentada: liste âncoras (plano, imagem, geo, objeto, rosto) por cenário e camada, e ele estima a estabilidade de rastreamento pelo tipo de âncora, luz, textura e oclusão, sinaliza âncoras em rosto/corpo sem consentimento e âncoras persistentes em pessoas, alerta sobre poluição visual e estima a bateria.

- Cena de rua com overlay de RA e etiquetas flutuantes (ciano)
- Modelo de estabilidade transparente + alertas de consentimento/poluição
- Interface trilíngue EN (padrão) / PT / ES com preferência salva
- CLI + API JSON local, demo determinística offline

## Interface

![ARA 2075](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Rodar localmente

Sem crates externas. Rust, só biblioteca padrão.

```bash
./bin/ara2075 demo
./bin/ara2075 build exemplo/cenas.json
./bin/ara2075 grafico assets/grafico.svg
./bin/ara2075 serve   # http://127.0.0.1:20750
make check
```

## Demo determinística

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

## Entrada de exemplo

[`exemplo/cenas.json`](exemplo/cenas.json) — dados fictícios e fixos (data de referência 2026-12-18), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara2075","porta":20750}` |
| GET | `/api/demo` | deterministic demo (JSON) |
| POST | `/api/build` | main computation (JSON in/out) |

## Testes

```bash
make check
```

UI trilíngue (EN padrão / PT / ES, preferência salva) e READMEs são cobertos por testes, incluindo conjuntos de chaves i18n iguais.

## Privacidade

Local-first: escuta só em `127.0.0.1`, sem rede externa, sem CDN, sem telemetria, só biblioteca padrão, zero dependências. Seus dados nunca saem da sua máquina.

## Limites honestos

Apenas ajuda de planejamento: estabilidade e bateria são heurísticas transparentes, não medições de um headset ou SDK real, nem orientação de segurança para overlays no trânsito. Não renderiza RA de verdade.

## Licença

MIT — veja [LICENSE](LICENSE). Copyright (c) 2026 allyxzs.
