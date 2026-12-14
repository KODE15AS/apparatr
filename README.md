# apparatr

Drengen som eier **alle fysiske enheter** som kobles til en drengr, typisk
Shelly-releer og -målere og Modbus-enheter på wifi (DEFA-ladere, Mill-ovn).
`apparatr` eier Docker-nettet `enhetsnett` mot kontor-wifi-en og registeret
over enhetene, og har egen web-side for discovery og admin. Andre drenger
når enhetene gjennom `apparatr` (norm «rutr» i `raven-platform/README.md`).

## Lenker

| Hva | Tilgang | URL |
|---|---|---|
| Dette repoet på GitHub (privat) | 🌐 Krever innlogging | https://github.com/KODE15AS/apparatr |
| Web-side for discovery (venter på Caddy-blokk) | 👁 Lesemodus på web | https://apparatr.kode15.app |
| Øst-Vest-API for andre drenger (venter på rute) | 🔒 Kun rutr, token | http://apparatr.rutr.kode15.app |
| Healthcheck (web-siden) | 🔒 Kun raven | http://127.0.0.1:8111/healthz |
| rutr-gateway (navn, TLS, ruting, drengregisteret) | 🌐 Katalog | https://rutr-gateway.kode15.app |

🌐 = internett · 👁 = lesemodus på web · 🔒 = internt

## Hva dette er

En drengr: ett repo, én container (`apparatr`), låst til raven. Rust
(axum og SQLite). Programmet har to lyttere:

| Port | Hva | Hvem når den |
|---|---|---|
| 8111 | Web-siden. Svarer bare på GET og HEAD. | rutr-gateway over `drengr-nett` (lesemodus); verten på `127.0.0.1` |
| 8112 | Øst-Vest-API-et. `Authorization: Bearer` på alt unntatt `GET /healthz`. | rutr-gateway over `drengr-nett` |

Uten levert token svarer API-et 503 på alt unntatt `/healthz`. Tokenet
leveres av Bitvordr til `secrets/` og leses som fil
(`APPARATR_API_TOKEN_FIL`).

Registeret ligger i `.data/apparatr.db` (SQLite, ikke i git). Det kan
bygges opp igjen fra discovery og har ingen egen backup ennå.

Målbilde, beslutninger og etapper står i
[`handover/HANDOVER.md`](handover/HANDOVER.md). Les den før du gjør noe.

## Kjøre og sjekke

```sh
cargo test                       # prøvene
docker compose up -d --build     # bygg (kjører prøvene) og start
docker exec apparatr apparatr helse
```
