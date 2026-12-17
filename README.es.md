<p align="center"><img src="assets/demo.gif" alt="ARA 1387 demo" width="720"></p>

<p align="center"><img src="assets/logo.svg" alt="ARA 1387 logo" width="120"></p>

# ARA 1387 — Archivo de Ciudades Históricas

**Cada ficha custodiada: riesgo de preservación, copias y metadatos — antes de que el papel se rinda.**

[English](README.md) · [Português](README.pt-BR.md) · [Español](README.es.md)

![CI](https://github.com/allyxzs/ara1387/actions/workflows/ci.yml/badge.svg)

## Qué hace

ARA 1387 preserva registros y metadatos de ciudades históricas: para cada registro pondera condición física, edad, número de copias y completitud de metadatos en un riesgo de preservación, clasifica urgente / atención / estable y arma una lista de salvaguarda por registro.

- Trilingual interface EN (default) / PT / ES with selector and saved preference
- CLI + local JSON API, deterministic offline demo, chart SVG from the code itself
- Local and private: `127.0.0.1:13870` only, standard library only

## Interfaz

![ARA 1387](assets/print.png)

## Gráfico generado por el propio código

![chart](assets/grafico.svg)

## Cómo ejecutar

Sin dependencias externas. Solo biblioteca estándar. (Rust)

```bash
./bin/ara1387 demo
./bin/ara1387 archive exemplo/registros.json
./bin/ara1387 grafico assets/grafico.svg
./bin/ara1387 serve   # http://127.0.0.1:13870
make check
```

## Demo determinista

```text
ARA 1387 — Historic Cities Archive (demo, 2026-12-17)
- Cathedral baptism book     risk  79.5 urgent  Olinda 1690 condition 25 copies 0 metadata 40
- Council minutes 1742       risk  62.9 urgent  Ouro Preto 1742 condition 38 copies 1 metadata 55
- Market hall blueprints     risk  44.4 watch   Belém 1901 condition 57 copies 1 metadata 68
- Harbor customs ledger      risk  37.5 watch   Paraty 1820 condition 64 copies 2 metadata 80
- Tram line photographs      risk  18.0 stable  Santos 1912 condition 82 copies 4 metadata 92
5 records · 2 urgent · most at risk Cathedral baptism book
```

## Entrada de ejemplo

Ver [`exemplo/`](exemplo/) — datos ficticios y fijos (fecha de referencia 2026-12-17), totalmente sin conexión.

## API local

| Method | Route | Description |
|---|---|---|
| GET | `/api/health` | `{"ok":true,"agente":"ara1387","porta":13870}` |
| GET | `/api/demo` | resultado determinista de la demo |
| POST | `/api/archive` | análisis principal (cuerpo JSON como el ejemplo) |

## Pruebas

```bash
make check
```

Las pruebas cubren la puntuación central, los endpoints health/demo de la API, la página trilingüe (diccionarios EN/PT/ES con claves idénticas, selector, preferencia guardada, inglés por defecto) y los tres READMEs enlazándose.

## Privacidad

Corre solo en `127.0.0.1:13870`. Sin red externa, sin CDN, sin telemetría; tus datos nunca salen de tu máquina.

## Límites honestos

Límites honestos: ayuda local de organización a partir de los datos que aportas. No sustituye a archiveros, conservadores ni organismos oficiales de patrimonio, y no digitaliza ni guarda los registros en sí.

## Licencia

MIT © 2026 allyxzs
