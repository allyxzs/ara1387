<p align="center"><img src="assets/demo.gif" alt="ARA 1387 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1387 logo" width="120"></p>

# ARA 1387 — Arquivo de Cidades Históricas

**Cada ficha guardada: risco de preservação, cópias e metadados — antes que o papel desista.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1387/actions/workflows/ci.yml/badge.svg)

## O que faz

O ARA 1387 preserva registros e metadados de cidades históricas: para cada registro pondera condição física, idade, número de cópias e completude dos metadados num risco de preservação, classifica urgente / atenção / estável e monta uma lista de salvaguarda por registro.

- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Local and private: `127.0.0.1:13870` only, standard library only

## Interface

![ARA 1387](assets/print.png)

## Gráfico gerado pelo próprio código

![chart](assets/grafico.svg)

## Como rodar

Sem dependências externas. Só biblioteca padrão. (Rust)

```bash
./bin/ara1387 demo
./bin/ara1387 archive exemplo/registros.json
./bin/ara1387 grafico assets/grafico.svg
./bin/ara1387 serve   # http://127.0.0.1:13870
make check
```

## Demo determinística

```text
ARA 1387 — Historic Cities Archive (demo, 2026-12-17)
- Cathedral baptism book     risk  79.5 urgent  Olinda 1690 condition 25 copies 0 metadata 40
- Council minutes 1742       risk  62.9 urgent  Ouro Preto 1742 condition 38 copies 1 metadata 55
- Market hall blueprints     risk  44.4 watch   Belém 1901 condition 57 copies 1 metadata 68
- Harbor customs ledger      risk  37.5 watch   Paraty 1820 condition 64 copies 2 metadata 80
- Tram line photographs      risk  18.0 stable  Santos 1912 condition 82 copies 4 metadata 92
5 records · 2 urgent · most at risk Cathedral baptism book
```

## Entrada de exemplo

Veja [`exemplo/`](exemplo/) — dados fictícios e fixos (data de referência 2026-12-17), totalmente offline.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1387","porta":13870}` |
| GET | `/api/demo` | resultado determinístico da demo |
| POST | `/api/archive` | análise principal (corpo JSON como o exemplo) |

## Testes

```bash
make check
```

Os testes cobrem a pontuação central, os endpoints health/demo da API, a página trilíngue (dicionários EN/PT/ES com chaves idênticas, seletor, preferência salva, inglês padrão) e os três READMEs se linkando.

## Privacidade

Roda só em `127.0.0.1:13870`. Sem rede externa, sem CDN, sem telemetria; seus dados nunca saem da sua máquina.

## Limites honestos

Limites honestos: ajuda local de organização a partir dos dados que você fornece. Não substitui arquivistas, conservadores nem órgãos oficiais de patrimônio, e não digitaliza nem guarda os registros em si.

## Licença

MIT © 2026 allyxzs
