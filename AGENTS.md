# AGENTS.md — apparatr-drengen

## Slik jobber vi på RAVEN

Følg RAVEN-normene i `raven-platform/README.md`. Start hver chat med å lese
`handover/HANDOVER.md`.

## Denne drengen

`apparatr` er kontakten med alt fysisk: den eier `enhetsnett` og registeret
over enhetene, og gir andre drenger tilgang til dem over Øst-Vest (norm
«rutr»). Drengen er låst til raven.

| Behov | Eier | Hvordan |
|---|---|---|
| Nord-Sør (web-side) og Øst-Vest (API) | `rutr-gateway` | Oppføring i drengregisteret |
| DNS | `deploi-dns` | A-post for `apparatr.kode15.app` |
| Brannmur, DHCP-reservasjoner og VLAN mot enhetene | `fortigate` | Ordre etter norm «bestilling» |
| Wifi-infrastruktur (aksesspunkter, Omada) | `WifiOmada` | Peker i eier-repoet |
| Hemmeligheter (enhetspassord o.l.) | `bitvordr` | Levert som filer til `secrets/` |

Behov hos andre drenger meldes som peker i eier-repoets `handover/`.
Kjøre- og testkommandoer står i `README.md` under «Kjøre og sjekke».
