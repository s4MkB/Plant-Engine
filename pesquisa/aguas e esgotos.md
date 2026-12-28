# Águas e esgotos: memória de cálculo para moradia unifamiliar em Moçambique (consultado em 28-12-2026)

Read first. Source texts were read through a fetch tool that extracts and summarises the PDF with a small model; it is not a character-for-character copy. Formulas and table values marked "verify" must be checked against the gazette page images before the software is signed off.

Labels: [MZ] Mozambican law; [PT] Portugal; [BR] Brazil; [INT] humanitarian/international guide; [ASSUMPTION] design choice of the researcher, not from any source.

Short names for links:
- D15 = https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf
- D30 = https://www.aquashare.org.mz/wp-content/uploads/2022/06/Decreto_30_2003-Regulamento-de-sistemas-publicos-de-distribuicao-de-agua-e-drenagem-de-aguas-residuais.pdf

## Which Mozambican regulation applies, and what is borrowed from Portugal or Brazil

### Takeaway
The governing text for the house is **Decreto 15/2004** (Regulamento dos Sistemas Prediais de Distribuição de Água e de Drenagem de Águas Residuais), including septic tanks, soil disposal and Maputo rainfall curves. **Decreto 30/2003** governs the public networks and supplies per-capita consumption and connection pressure.

### Cited Findings
- [MZ] Boletim da República I Série n.º 28 of 15-07-2004 approves Decreto 15/2004 and its building-network regulation — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Decreto 30/2003 Title I covers public water systems; predial connections are covered up to the property boundary (art. 38) — [D30](https://www.aquashare.org.mz/wp-content/uploads/2022/06/Decreto_30_2003-Regulamento-de-sistemas-publicos-de-distribuicao-de-agua-e-drenagem-de-aguas-residuais.pdf)
- [MZ] Art. 101-102 D15: potable and drainage networks must not connect; septic systems apply where there is no public drainage — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Portugal's Decreto Regulamentar 23/95 is the Portuguese general regulation for public and building networks — [Diário da República](https://diariodarepublica.pt/dr/detalhe/decreto-regulamentar/23-1995-431873)

### Inferences
- D15 closely parallels DR 23/95 (same structure, annexes and formulas), so Portuguese formulas are the natural way to fill what D15 gives only as graphs or garbled text. Brazil (NBR) should be a clearly labelled fallback only.

### Gaps
- I did not verify whether Decreto 15/2004 has been amended or repealed up to December 2026, nor any newer municipal on-site sanitation rule (e.g. Maputo). Confirm with the municipality / AURA.
- DR 23/95 itself could not be opened (redirect to an error page); Portuguese values below come from a 2025 Azores manual (ERSARA) and a CYPE/Top Informática calculation manual.

## Numeric values: cold and hot water supply

### Takeaway
D15 gives fixture flows (Anexo 4), pressures (art. 13), velocities (art. 23), tanks (arts. 65-69), pumps (art. 73) and hot-water limit (art. 27). Per-capita consumption comes from D30; the simultaneity curve (Anexo 5) is a graph, so a PT fitted formula is needed.

### Cited Findings
- [MZ] D30 art. 14.1 minimum capitation (L/inhabitant/day): standpipe 30; yard tap 50; house supply in areas up to 2,000 inhabitants 80; areas over 2,000: 125 — [D30](https://www.aquashare.org.mz/wp-content/uploads/2022/06/Decreto_30_2003-Regulamento-de-sistemas-publicos-de-distribuicao-de-agua-e-drenagem-de-aguas-residuais.pdf)
- [MZ] D30 art. 24.2: minimum network pressure at building connections 150 kPa; static maximum 600 kPa; art. 42.1 connection diameter at least 20 mm — [D30](https://www.aquashare.org.mz/wp-content/uploads/2022/06/Decreto_30_2003-Regulamento-de-sistemas-publicos-de-distribuicao-de-agua-e-drenagem-de-aguas-residuais.pdf)
- [MZ] D15 Anexo 4 minimum instantaneous flows (L/s): washbasin 0.10 (communal, per spout 0.05); bidet 0.10; bath 0.25; shower 0.15; slop sink 0.15; WC cistern 0.10; urinal with tap 0.15; kitchen sink 0.20; drinking fountain 0.10; dishwasher 0.15; washing machine 0.20; laundry tub 0.20; WC flushometer 1.50; urinal flushometer 0.50; garden tap 15 mm 0.30; 20 mm 0.45 — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] D15 art. 19: simultaneity coefficient = design flow / accumulated flow; Anexo 5 gives a curve for average comfort, without flushometers. Anexo 6 adds flushometers: 1-3 installed count 1 in use, 4-10: 2 — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Fitted formula: Qc = 0.55 x Qa^0.52 (L/s), for accumulated Qa >= 0.30 L/s — [ERSARA Manual 2025, 5.5](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf)
- [MZ] D15 art. 13: fixture pressure 50-600 kPa, recommended 150-300 kPa. Art. 23: velocity 0.50-2.00 m/s. Art. 53: pressure-reducing valve above 600 kPa. Arts. 39-40: connection velocity 0.50-2.00 m/s, min 20 mm — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Flamant: J = a x U^1.75 x Di^-1.25 (J m/m, U m/s, Di m); a = 0.00056 new copper/stainless cold water; thermoplastics 10-15% lower; hot water 15-20% lower. Local losses as length factor: galvanised 1.15, plastic 1.25, copper/stainless 1.30; meter 20 kPa; storage heater 20 kPa; instantaneous heater 40 kPa. Extra velocity cap Uc = 0.16 x Di^0.714 (Di mm) — [ERSARA Manual 2025](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf)
- [MZ] D15 art. 65.2: storage of drinking water only when the public supply cannot reliably give flow and pressure. Art. 66: useful volume should not exceed the average daily volume of the highest-consumption month, unless justified. Art. 67: preferably 3.00 m horizontally from sewage pipes/chambers. Art. 68: two cells from 2 m3; floor slope 1%. Art. 69: inlet 0.05 m above max level; outlet 0.15 m above floor; overflow 0.05 m above max level; bottom drain above 2 m3 — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Common practice: storage 24-48 h of average consumption (peak-day factor about 1.3) — [ERSARA Manual 2025, 5.5.6](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf). This conflicts with the MZ art. 66 one-day ceiling unless justified.
- [MZ] D15 art. 73: pump sizing uses design flow, upstream pressure, total head and max starts/hour; at least two identical pump sets — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Hydropneumatic vessel: without membrane Vt = 1.25 Qp (pmax+10) / (4N (pmax-pmin)); with membrane Vt = (Qp/4N) x pmax/(pmax-(pmin-2)); Qp m3/h, p in m water, N 20-30 starts/h; pump peak flow about 1.2 x design flow; differential about 10 m — [ERSARA Manual 2025, 5.5.8](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf) (verify)
- [MZ] D15 art. 27: hot water not above 60 °C. Art. 28: cold pipes copper, stainless, galvanised, PVC, PVCC, PEX, HDPE, PP; hot: same list without PVC and HDPE. Art. 24: 0.05 m between hot and cold, reference slope 0.50% — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Storage water heater: 75-100% of daily hot-water demand at 55-60 °C, about 30-40 L per person; instantaneous Qd = 60 Qc/fs (fs 1.5-2.0) — [ERSARA Manual 2025, 5.5.7](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf)

### Inferences
- Software defaults: capitation 125 L/p/d as legal floor (user may raise it), Qc = 0.55 Qa^0.52, Flamant with a = 0.00056 (conservative for plastic), velocity 0.5 to min(2.0, 0.16 Di^0.714), pressure check >= 50 kPa (warn below 150 kPa).

### Gaps
- No Mozambican design capitation for comfortable houses, no MZ head-loss formula and no MZ hot-water demand per person were found.
- Anexo 5 curve could not be read; the 0.55/0.52 fit is Portuguese.
- A table of commercial internal diameters (PPR, PVC, PEX) was not sourced; take it from the supplier catalogue.

## Numeric values: sanitary drainage

### Takeaway
D15 gives discharge flows (Anexo 14), minimum branch diameters (Anexo 19), slopes, stack occupancy (Anexo 20-21), venting and chambers. The simultaneity curve (Anexo 15) needs the PT formula Qc = 7.3497 Qa^0.5352.

### Cited Findings
- [MZ] Anexo 14 discharge flows (L/min): WC 90; bath 60; washing machine 60; dishwasher 60; laundry tub 60; bidet 30; shower 30; washbasin 30; kitchen sink 30; urinals 60-90 (the two fetches disagreed on which urinal type) — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Anexo 19 minimum individual branch diameter (mm): WC 90; bath, bidet, shower, washbasin 40; washing machine, dishwasher, sink, laundry tub 50. Anexo 25 traps (mm): washbasin, bath, bidet, shower 30; sink, washing machine, dishwasher 40; art. 162 seal 50-75 mm — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Qc = 7.3497 x Qa^0.5352 (L/min) — [Top Informática calculation manual](https://www.topinformatica.pt/manuais/redes-de-aguas-residuais-e-pluviais-classico-memoria-de-calculo.pdf)
- [MZ] Art. 110: branch slope 10-40 mm/m; individual branches may run full within Anexo 18 distances, otherwise half full; shared branches half full. Art. 113: vertical parts max 2.00 m. Art. 118: vent branch >= 2/3 of discharge branch; art. 119 rises 0.15 m above highest fixture — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Art. 129: stack occupancy max 1/3 with secondary vent, down to 1/7 without. Anexo 20 (no secondary vent): D50: 1/3; 75-100: 1/5; 100-125: 1/6; above 125: 1/7. Art. 129.3: vent column required if Q > 700 L/min and height > 35 m. Art. 130: stack >= 50 mm and >= connected branches — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Anexo 21 stack formula, as extracted: D = 4.4205 Q^(3/8) ts^(5/8) (D mm, Q L/min) — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf). **The exponent sign is evidently lost in extraction**: with +5/8 a 172 L/min stack gives about 10 mm; with ts^(-5/8) it gives about 93 mm. Use -5/8 and verify on the page image.
- [MZ] Art. 131: offsets <= 10 D; roof vent 0.50 m above roof, 2.00 m above terrace, 1.00 m above the lintel of openings within 4.00 m. Art. 133: cleanouts at direction changes, near top branch, at least every 3 floors, at base — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Anexo 24 / art. 137 vent column, garbled in D15; [PT] Dv = 0.39 x Lv^0.187 x D (Dv, D mm; Lv m) — [Top Informática](https://www.topinformatica.pt/manuais/redes-de-aguas-residuais-e-pluviais-classico-memoria-de-calculo.pdf)
- [MZ] Art. 144: building drain slope 10-40 mm/m (rain may be 5 mm/m if justified), domestic max half full, rain may be full. Art. 145: min 100 mm, never below connected pipes. Art. 146: never reduce downstream. Art. 147: inspection chambers at start, changes of direction/slope/diameter, junctions; max 15 m apart. Art. 154-155: connection to sewer >= 125 mm, slope >= 10 mm/m (ideally 20-40). Art. 170: chamber under 1.00 m deep, plan width >= 0.80 x depth; over 1.00 m deep min 1.00 m, or 1.25 m if depth >= 2.50 m — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT/BR] Manning-Strickler Q = (1/n) A R^(2/3) i^(1/2) — [Top Informática](https://www.topinformatica.pt/manuais/redes-de-aguas-residuais-e-pluviais-classico-memoria-de-calculo.pdf); [BR] n = 0.011 plastic, fibrocement, steel; 0.012 cast iron, smooth concrete; 0.013 ceramic; 0.015 unrendered brick — [NBR 10844 Table 2](https://ecivilufes.wordpress.com/wp-content/uploads/2013/06/nbr-10844-1989-instalac3a7c3b5es-prediais-de-c3a1guas-pluviais.pdf)

### Inferences
- The stack minimum for a house with WCs is practically 90-100 mm (cannot be smaller than the WC branch); DN110 PVC is the natural default.

### Gaps
- Anexo 15 curve and Anexo 18 siphon-to-vent distances/slopes could not be read (graphs). For Anexo 18 an alternative [PT] limit from the newer ERSARA manual (EN 12056 based, a different method, do not mix) is unvented branch max 4.0 m, slope 1-4% — [ERSARA 2025](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf)

## Numeric values: rainwater

### Takeaway
D15 itself gives Maputo IDF curves (Anexo 16), I = a t^b, minimum 5-year return period and 5-minute duration, roof runoff coefficient 1.

### Cited Findings
- [MZ] Anexo 16, Maputo (I mm/h, t min): T=2: a 534.0468, b -0.6075; T=5: 694.504, -0.59383; T=10: 797.3841, -0.5869; T=20: 896.5751, -0.58197; T=25: 930.8815, -0.58119; T=50: 1026.694, -0.57749 — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Art. 106: return period at least 5 years (10, 20, 25 if justified), duration 5 min. Art. 107: C = 1 for roofs and terraces. Anexo 17 ground coefficients for slopes 0-1 / 1-1.5 / 1.5-8 / >8 %: sandy 0.13/0.22/0.31/0.49; semi-sandy 0.22/0.31/0.40/0.58; semi-compact 0.31/0.40/0.49/0.70; compact 0.40/0.49/0.58/0.82 — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Art. 110-111: rain branches slope >= 10 mm/m, may run full, min 40 mm. Art. 124: gutter slope >= 5 mm/m, water depth <= 7/10 of section height — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [PT] Downpipe (Anexo 22 equivalent): Q = (alpha + 0.350 H/D) pi D H sqrt(2 g H), m3/s; alpha 0.453 sharp inlet, 0.578 conical; H head, D m; min 50 mm — [Top Informática](https://www.topinformatica.pt/manuais/redes-de-aguas-residuais-e-pluviais-classico-memoria-de-calculo.pdf); the same coefficients appear in D15 Anexo 22 (verify)
- [PT] Alternative Wyly-Eaton: Q = 3.15e-4 di^2.667 t^1.667 (L/s, di mm), t <= 0.33, recommended 0.20; at t=0.20: PVC 75 mm 2.00 L/s, 90 mm 3.25, 110 mm 5.63, 125 mm 7.94 — [ERSARA 2025, 6.5.11](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf)
- [BR] NBR 10844: Q (L/min) = I A / 60; gutters min slope 0.5%; vertical pipe min 70 mm (stricter than MZ/PT 50 mm) — [NBR 10844](https://ecivilufes.wordpress.com/wp-content/uploads/2013/06/nbr-10844-1989-instalac3a7c3b5es-prediais-de-c3a1guas-pluviais.pdf)

### Inferences
- Computed from Anexo 16 at t = 5 min: T=5: about 267 mm/h; T=10: about 310; T=25: about 365.

### Gaps
- IDF curves for other Mozambican cities were not found in what was read. The software must ask for a/b outside Maputo, or warn that Maputo values are being used.

## Numeric values: septic tank and soakaway / drain field

### Takeaway
D15 arts. 188-194 and Anexos 26-27 fix distances, parameters and the choice of soil device; the volume formula itself was not legible, so use NBR 7229 [BR] or Oxfam [INT] and check against the D15 2 m3 minimum. Infiltration rates come from Oxfam.

### Cited Findings
- [MZ] Art. 189: always followed by infiltration/filtration in soil; >= 1.50 m from buildings and boundaries; >= 3.00 m from large trees and water pipes; not upstream of water sources within 15 m (30 m in sand/gravel, more in fractured rock); cover not deeper than 0.50 m — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Anexo 26: useful volume > 2 m3; wastewater 30-100 L/person/day (80 recommended); digested sludge 0.08-0.26 (0.11); fresh sludge 0.30-1.10 (0.45); retention 1-10 days (3 up to 50 users, 2 up to 500); desludging 180-1000 days (720); digestion 40-90 days (60). Variables V, P, Cp, tr, Cd, ti, ta, Cf — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Anexo 27: compartments <20 users 1; 20-100: 2; >100: 3; L/W 2:1 to 3:1 (one compartment), up to 5:1; liquid depth 1.20-2.00 m. Art. 192 says preferably 2 or 3 compartments, with access at inlet, outlet and between — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [MZ] Art. 194: soakaway well if permeable soil at 2-3 m and water table deeper; infiltration trench/bed if permeable at 1-2 m; filter trench / buried sand filter if impermeable and water table deeper than 1.50 m; filtering mound if water table shallower than 1.50 m — [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf)
- [BR] NBR 7229: V = 1000 + N (C T + K Lf) litres; house per person C = 160/130/100 L (high/medium/low standard), Lf = 1; T = 1.00 day up to 1500 L/day, 0.92 for 1501-3000; K for 2-year cleaning: 134 (t<=10 °C), 105 (10-20), 97 (>20); depth 1.20-2.20 m up to 6 m3; width >= 0.80 m; L/W 2-4; 15 m from wells — [NBR 7229](https://macae.rj.gov.br/midia/uploads/NBR%207229%20de%201993%20-%20Projeto%20Constru%C3%A7%C3%A3o%20e%20Opera%C3%A7%C3%A3o%20de%20Sistemas%20de%20Tanques%20Septicos.pdf)
- [INT] Oxfam: TV = B + DF x RT; B = P N S F (N years; S 40 L/person/year with sullage, 25 toilet only; F = 1 warm climate); DF = 0.9 x water supply; RT 1-3 days. Infiltration rates (L/m2/day): coarse/medium sand 50; fine/loamy sand 33; sandy loam/loam 25; porous silty clay (loam) 20; compact silty/clay loam 10; expansive clay < 10. Soak pit wall area = DF/rate, depth = area/(pi x diameter). Trench length L = N q / (2 D I), D effective depth — [Oxfam septic tank guidelines 2008](https://sswm.info/sites/default/files/reference_attachments/OXFAM%202008%20Septic%20Tank%20Guidelines.pdf)
- [PT] Infiltration devices at least 25 m from groundwater intakes; tank >= 1.5 m from buildings; vent DN100 — [ERSARA 2025, 6.3.3](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf)

### Inferences
- Software rule for wells: 30 m if soil is sand/gravel (common in coastal Mozambique, an assumption about local soils), else 15 m; refuse fractured rock without specialist input.

### Gaps
- D15 Anexo 26 volume formula: not legible. Read the printed gazette before implementing it.
- D15 gives no infiltration rates or trench dimensions in the extracted text; a percolation test on site is needed.

## Worked example: 4-bedroom two-storey house (Maputo)

### Takeaway
Indicative results: design water flow 0.80 L/s; drain 232 L/min in DN110 at 2%; roof 150 m2 gives 11.1 L/s (four DN90 downpipes); septic tank about 3.5 m3; drain field about 23 m of trench in fine sand.

### Cited Findings
- All coefficients used below are from the cited items above: [D15](https://archive.gazettes.africa/archive/mz/2004/mz-government-gazette-series-i-supplement-no-2-dated-2004-07-15-no-28.pdf), [D30](https://www.aquashare.org.mz/wp-content/uploads/2022/06/Decreto_30_2003-Regulamento-de-sistemas-publicos-de-distribuicao-de-agua-e-drenagem-de-aguas-residuais.pdf), [ERSARA](https://servicos-sraa.azores.gov.pt/grastore/ERSARA/Manual_RedesPrediaisAguasEsgotos_2025.pdf), [Oxfam](https://sswm.info/sites/default/files/reference_attachments/OXFAM%202008%20Septic%20Tank%20Guidelines.pdf)

### Inferences
(All arithmetic is the researcher's. Items marked [A] are assumptions.)

**A. Inputs [A].** 8 users. Upper floor: 2 WC, 2 washbasins, 2 showers, 1 bath. Ground floor: 1 WC, 1 washbasin, kitchen sink, washing machine, laundry tub, one 15 mm garden tap. Roof plan area 150 m2. Highest outlet 5.5 m above the connection. Critical pipe run 15 m, plastic, internal diameter 26 mm. Downpipes: 4. Soil: fine sand.

**B. Water.**
- Daily consumption: 8 x 125 = 1,000 L/day.
- Accumulated flow: upper 0.20+0.20+0.30+0.25 = 0.95; ground 0.10+0.10+0.20+0.20+0.20+0.30 = 1.10; Qa = 2.05 L/s.
- Qc = 0.55 x 2.05^0.52 = 0.80 L/s.
- Di 26 mm: U = 1.51 m/s (within 0.5-2.0 and below 0.16 x 26^0.714 = 1.64). At least 23 mm would be needed just to stay under 2 m/s.
- J = 0.00056 x 1.51^1.75 x 0.026^-1.25 = 0.11 m/m; dH = 0.11 x 15 x 1.25 = 2.1 m.
- Direct supply check with 150 kPa (15.3 m) at the connection: 15.3 - 5.5 - 2.1 - 2.0 (meter) = 5.7 m = about 56 kPa. Above the 50 kPa minimum but well below the 150 kPa recommended; a larger pipe or tank plus pump is advisable.
- Tank (if supply is unreliable): art. 66 ceiling about 1.0 m3 (one day); more needs written justification (intermittent supply). From 2 m3, two cells.
- Pump: Qp = 1.2 x 0.80 = 0.96 L/s (3.45 m3/h). Head about 5.5 + 2.1 + 15.3 (150 kPa at top outlet) = 22.9 m (suction losses and meter not included). Hydraulic power rho g Q H = about 0.22 kW (general physics, not from a source read; divide by pump efficiency from the catalogue). Two identical pumps.
- Membrane vessel, N = 25, pmin 23 m, pmax 33 m: Vt = (3.45/100) x 33/(33-21) = 0.095 m3, about 100 L.
- Hot water: 8 x 30-40 = 240-320 L (the source is ambiguous whether 30-40 L/person is demand or storage); thermostat <= 60 °C.

**C. Sanitary drainage.**
- Qa: upper 2x90 + 2x30 + 2x30 + 60 = 360; ground 90+30+30+60+60 = 270; total 630 L/min.
- Upper stack: Qc = 7.3497 x 360^0.5352 = 172 L/min. D (ts = 1/6, exponent -5/8) = 93 mm; with ts = 1/7: 103 mm. Choose DN110 (about 103 mm internal [A]). No vent column needed (Q < 700); extend stack 0.50 m above roof.
- Building drain: Qc = 7.3497 x 630^0.5352 = 232 L/min = 3.86 L/s. DN110 (Di 103), half full, n = 0.011: at 2% capacity 4.7 L/s, OK; at 1% only 3.3 L/s, not OK. Use 2%. Connection to public sewer >= 125 mm.
- Chambers at each junction and change of direction, max 15 m apart.

**D. Rainwater.**
- I (T=5, t=5) = 267 mm/h. Q = 1.0 x 267 x 150 / 3600 = 11.1 L/s; per downpipe (37.5 m2) 2.8 L/s.
- Downpipe PVC 90 mm: 3.25 L/s at t = 0.20, OK (75 mm: 2.00, not OK).
- Gutter rectangular 120 x 80 mm [A], water depth 56 mm (7/10), slope 5 mm/m, n = 0.011: capacity about 4.1 L/s, OK.
- Common rain drain: 125 mm (Di 118 [A]) at 2% full bore about 13.4 L/s, OK. Keep rainwater out of the septic tank.

**E. Septic tank.**
- [BR] NBR 7229: C=130, T=1.00 (1,040 L/day), K=105: V = 1000 + 8 x (130 + 105) = 2,880 L.
- [INT] Oxfam: B = 8 x 2 x 40 x 1 = 640 L; DF = 900 L/day; RT 3 days: TV = 640 + 2,700 = 3,340 L.
- Adopt about 3.5 m3: 2.50 x 1.00 x 1.40 m liquid depth (L/W 2.5; within MZ limits), plus freeboard [A].

**F. Soil disposal.**
- DF = 900 L/day. Fine sand 33 L/m2/day.
- Trench: L = 900 / (2 x 0.60 m [A] x 33) = 23 m (e.g. two trenches of about 12 m).
- Soak pit alternative: wall area 27 m2; with 2.0 m diameter [A] depth 4.3 m, only if the water table allows; often impractical near the coast.
- Distances: 1.5 m from house and boundary; 3 m from trees and water pipes; 30 m from wells in sand.

### Gaps
- Results are preliminary and depend on the assumptions in A, on the items marked "verify", and on a site percolation test and water-table depth. A qualified engineer registered in Mozambique should check them before construction.
