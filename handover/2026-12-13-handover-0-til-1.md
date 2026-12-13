# Handover 0 → 1: apparatr (13.12.2026)

Start med å lese `handover/HANDOVER.md` (målbildet) og norm «rutr» i
`raven-platform/README.md`. Denne fila er tilstanden ved oppstart.

## Hva apparatr er
Drengen som eier alt fysisk: Shelly, Modbus-enheter på wifi (DEFA-ladere),
Mill og lignende. Den eier Docker-nettet `enhetsnett` (172.31.100.0/24)
og registeret over enhetene, og har egen web-side for discovery og admin.
Den er låst til raven, fordi FortiGate bare slipper raven (10.5.0.22) til
kontor-wifi-en (10.10.0.0/24).

## Besluttet 13.12.2026 (Jørn)
- All trafikk går via `rutr-gateway` (tidligere `web-gateway`):
  - Nord-Sør: eksterne brukere ↔ drengene, `https://apparatr.kode15.app`
  - Øst-Vest: drenger ↔ drenger, `http://apparatr.rutr.kode15.app`
    (rutr-inngangen er ikke bygget ennå)
- Drengregisteret i `rutr-gateway` er fasit. `drengr-nett` er bare en
  intern detalj i `rutr-gateway`, ikke en møteplass for drengene.
- Målbildet er at bare apparatr står på `enhetsnett`, og at andre drenger
  når enhetene gjennom apparatrs API.
- Brannmur, DHCP og VLAN eies fortsatt av `fortigate`, og aksesspunktene
  av `WifiOmada`.

## Tilstand nå
- Repoet har README, AGENTS.md og HANDOVER.md, men ingen kode, container
  eller port ennå.
- På `enhetsnett` i dag:
  - `kodelader-app` (Modbus mot DEFA 10.10.0.16 og .21)
  - `nokkel` (Shelly-releer på dørene)
  - `epost` (port 8105, flyttes til rutr)
- Kjente enheter: Mill 10.10.0.22, Shelly Pro 3EM 10.10.0.14 og DEFA
  10.10.0.16 og .21. Se også `WifiOmada/README.md` og `nokkel/docs/hw/`.

## Første steg (etappe 0)
1. Velg port, og skriv compose med `enhetsnett` og `drengr-nett` (begge
   eksterne). Legg til helsesjekk og et tomt enhetsregister.
2. Legg drengen inn i drengregisteret og Caddyfilen i `rutr-gateway`.
3. Send A-post-ordre for `apparatr.kode15.app` i `deploi-dns` (krever
   Jørns klarsignal).

## Åpne spørsmål
- Skal Modbus-styringen av DEFA-laderne bli i `kodelader` eller flyttes
  hit?
- Hvor mye av discovery skal hentes fra Omada (WifiOmada)?
- Hvilken tilgangsmodus skal web-siden ha: offentlig med innlogging,
  lesemodus eller kun Tailscale?
