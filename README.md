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
| Web-side for discovery og admin (planlagt) | — | https://apparatr.kode15.app |
| Øst-Vest-API for andre drenger (planlagt) | 🔒 Kun rutr | http://apparatr.rutr.kode15.app |
| rutr-gateway (navn, TLS, ruting, drengregisteret) | 🌐 Katalog | https://rutr-gateway.kode15.app |

🌐 = internett · 🔒 = internt

## Status: ikke startet

Repoet ble opprettet 13.12.2026. Målbilde, beslutninger og etapper står i
[`handover/HANDOVER.md`](handover/HANDOVER.md). Les den før du gjør noe.
