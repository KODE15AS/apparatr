# HANDOVER apparatr — levende dokument

Dato: 2026-12-13. Skrevet av Cursor-agent i raven-platform-chatten der
Jørn besluttet norm «rutr» og opprettet repoet. Chat 0 i dette repoet
starter med å lese denne fila.

## Bakgrunn

Til nå har `enhetsnett` vært et delt Docker-nett (172.31.100.0/24, bygget
19.10.2026) som både var veien til smartenhetene og en møteplass for
drengene. Eierskapet lå i `fortigate`-README-en. Jørn besluttet 13.12.2026:

- **`apparatr` overtar `enhetsnett`**, fordi det er kontakten med alt
  fysisk, og trenger egen web-side for discovery og admin.
- **Drengene snakker med hverandre via `rutr-gateway`** (Øst-Vest), ikke
  over `enhetsnett` eller andre delte nett. Fasit: norm «rutr» i
  `raven-platform/README.md`.

## Beslutninger (13.12.2026)

1. `apparatr` eier Docker-nettet `enhetsnett` og registeret over fysiske
   enheter (Shelly, Modbus-enheter på wifi, Mill, …).
2. Drengen er **låst til raven**: FortiGate-policyen «Raven til Klientnett
   (enheter)» slipper bare raven (`10.5.0.22`) til kontor-wifi-en
   (10.10.0.0/24).
3. Web-siden på `https://apparatr.kode15.app` (Nord-Sør) viser discovery
   og admin. Andre drenger bruker et API på
   `http://apparatr.rutr.kode15.app` (Øst-Vest).
4. Brannmur, DHCP-reservasjoner og VLAN eies fortsatt av `fortigate`;
   aksesspunktene av `WifiOmada`.
5. Målbilde: bare `apparatr` står på `enhetsnett`.

## Dagens tilstand (kartlagt 13.12.2026)

På `enhetsnett`:

| Container | Adresse | Hvorfor den står der |
|---|---|---|
| `kodelader-app` | 172.31.100.2 | Modbus TCP mot DEFA-laderne; Shelly kobler selv ut via WebSocket |
| `nokkel` | 172.31.100.3 | Shelly-releer på dørene (direkte RPC) |
| `epost` | 172.31.100.14 | Leveranse-API på port 8105 — ikke en enhet; flyttes til rutr |

Kjente enheter (se `WifiOmada/README.md` og `fortigate/README.md`):
Mill-panelovn 10.10.0.22, Shelly Pro 3EM (kodelader) 10.10.0.14, DEFA
Power-ladere 10.10.0.16 og 10.10.0.21 (Modbus TCP), Shelly-releer for
dørene (se `nokkel/docs/hw/`).

## Etapper

1. **Etappe 0 — skjelett:** velg port, compose med `enhetsnett` (ekstern)
   og `drengr-nett` (slik `rutr-gateway` når drengen), tomt enhetsregister, helsesjekk.
   Oppføring i drengregisteret og A-post `apparatr.kode15.app` (ordre i
   `deploi-dns`).
   - [x] Porter: 8111 web-side (bare GET/HEAD), 8112 Øst-Vest-API (token
     på alt unntatt `GET /healthz`, 503 til tokenet er levert). Bare
     `127.0.0.1:8111` publiseres på verten (14.12).
   - [x] Compose med `drengr-nett` og `enhetsnett`, tomt register i
     SQLite, Docker-helsesjekk `apparatr helse` (14.12).
   - [x] A-post `apparatr.kode15.app` finnes (14.12).
   - [x] Peker til rutr-gateway med port, modus og stier
     (`rutr-gateway/handover/2026-12-14-peker-fra-apparatr-etappe-0.md`).
   - [ ] Caddy-blokk (lesemodus) og Øst-Vest-rute i drengregisteret
     (rutr-gateway).
2. **Etappe 1 — register og discovery:** les dagens enheter inn i
   registeret; discovery på 10.10.0.0/24 (Shelly mDNS/HTTP, Modbus-probe)
   og visning på web-siden. Admin legger til, navngir og knytter enheter
   til drenger.
3. **Etappe 2 — API for drengene:** Øst-Vest-API for å lese og styre
   enheter. Avklar med `nokkel` og `kodelader` hvordan de går over fra
   direkte kall til `apparatr`. Kodeladerens Shelly kobler seg utover via
   WebSocket og påvirkes ikke.
4. **Etappe 3 — overtakelse:** `nokkel` og `kodelader-app` forlater
   `enhetsnett`, og `epost` flytter port 8105 til rutr. Oppdater
   `fortigate/README.md` slik at eierskapet til `enhetsnett` peker hit.

## Åpne spørsmål

- Skal Modbus-styringen av DEFA-laderne bli i `kodelader` (via API-et
  her) eller flyttes hit?
- Hvor tett skal web-siden kobles til Omada (WifiOmada) for discovery?
- ~~Tilgangsmodus for web-siden~~: **lesemodus** (14.12). Styring av
  enheter skal ikke kunne gjøres fra internett. Gjenstår for etappe 1:
  hvordan admin nås. Containeren står på `drengr-nett`, så en skrivende
  lytter der er nåbar for andre drenger (samme grunn som at `bitvordr`
  står utenfor). Admin må derfor kreve innlogging eller token, ikke bare
  ligge på en egen port.
- Funnet 14.12: verken apparatr eller `kodelader-app` når Shelly
  10.10.0.14:80 eller DEFA 10.10.0.16 og .21 på port 502. Mill
  10.10.0.22:80 svarer. Shelly-en og DEFA-laderne har dynamiske adresser
  (DHCP-reservasjonene venter i `fortigate`), så de kan ha fått nye
  adresser. Discovery i etappe 1 skal finne dem.
