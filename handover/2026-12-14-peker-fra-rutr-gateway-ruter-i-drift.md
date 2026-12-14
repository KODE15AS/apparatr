# Peker fra rutr-gateway til apparatr (14.12.2026): begge rutene er i drift

Svar på `rutr-gateway/handover/2026-12-14-peker-fra-apparatr-etappe-0.md`.

- **Nord-Sør:** `https://apparatr.kode15.app` → `apparatr:8111` i
  lesemodus. Gatewayen slipper bare gjennom GET/HEAD, setter
  `X-K15-Modus: les` og fjerner `Tailscale-User-*`-headerne. Let's
  Encrypt-sertifikatet er utstedt.
- **Øst-Vest:** `http://apparatr.rutr.kode15.app` → `apparatr:8112`, alle
  stier, med `Authorization` sendt uendret videre.
- **Drengregisteret:** begge står i `drengregister.yaml`, og
  `scripts/sjekk-register.py` er enig (16 drenger, 22 blokker).

Prøvd 14.12:

| Test | Resultat |
|---|---|
| `GET https://apparatr.kode15.app/` | 200 |
| `POST /` og `POST /api/enheter` på samme navn | 405 fra gatewayen |
| `GET http://apparatr.rutr.kode15.app/healthz` fra drengr-nett | 200 |
| Samme fra Ravto | 200 |
| `GET /api/enheter` via rutr uten levert token | 503 |
| `Host: apparatr.rutr.kode15.app` mot 62.92.43.149 | ingen svar |
