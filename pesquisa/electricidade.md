# Memória de cálculo: low-voltage electrical installation of a dwelling in Mozambique (checked 28 Dec 2026)

Origin labels used below: **[MZ]** Mozambican instrument or source; **[PT]** Portugal (RTIEBT, borrowed); **[IEC]** IEC-derived guide (borrowed); **[BR]** Brazil (NBR 5410, borrowed); **[ASSUMPTION]** design input chosen here, not read in any source.

Extraction caveat: pages were read through a fetch tool that returns a model-extracted answer, often from garbled PDF tables. Iz B/C values agree between RTIEBT and Prysmian. Other tables should be checked against the official PDF before being hard-coded.

## Q1. Which regulation applies in Mozambique

### Takeaway
I found no Mozambican technical code for the design of dwelling LV wiring. Mozambique's own rules cover licensing, tariffs and service quality. At least one recent Mozambican design memo uses the old Portuguese RSIUEE; using RTIEBT/IEC 60364 is a design choice that must be declared.

### Cited Findings
- [MZ] Decree 60/2021 approves the licensing regulation for electrical installations. LV means up to 1 kV. Category 5 is installations in private dwellings and annexes fed from an existing LV network; they need no prior exploitation licence (Arts. 3, 6), and owners or tenants may install them if safety conditions are met (Art. 7). Installations must follow "the technical regulations in force" (Arts. 43-44); no standard is named in the parts read — [Decreto 60/2021](https://arene.org.mz/wp-content/uploads/2022/08/Decreto_60.2021_Aprova_Regulamento_Licencas_para_Instalacoes_Electricas_revoga_Decreto_10.2020.pdf)
- [MZ] Same decree: category 4 needs a project by a responsible technician and inspection before use (Arts. 4-5). A declaration of responsibility is required above 50 kVA or 250 V; below both it may be waived (Arts. 10-11) — [Decreto 60/2021](https://arene.org.mz/wp-content/uploads/2022/08/Decreto_60.2021_Aprova_Regulamento_Licencas_para_Instalacoes_Electricas_revoga_Decreto_10.2020.pdf)
- [MZ] A Maputo Municipal Council electrical memo (file uploaded 2025/12) cites Decree 48/2007, the RSIUEE, Portuguese norms, IEC recommendations and CE marking. It uses 220/250 V 50 Hz sockets, lighting 3x1.5 mm², sockets 3x2.5 mm², earth circuit 6 mm², 300 mA differential relays, two earths with 20 mm x 1.5 m copper electrodes. It states no voltage-drop limit or simultaneity factor and has internal inconsistencies — [PTUM memo](https://ptum.gov.mz/wp-content/uploads/2025/12/PTUM_25-11_MEMORIA_ELECT_CR_XPM_MPT.pdf)
- [PT] RSIUEE is Decreto-Lei 740/74 of 26 December 1974 — [DL 740/74](https://content.voltimum.com/pt/20035/200807029012451762_DL740-74_RSIUEE.pdf.pdf) (seen as search result title only)
- [PT] RTIEBT is Portaria 949-A/2006 of 11 September 2006 — [Official text](https://files.dre.pt/gratuitos/1s/2006/09/17501.pdf)
- [MZ] ARENE Resolução Normativa 3/ARENE/2022 (technical and safety standards) applies to off-grid mini-grids and standalone systems, not to grid-fed dwellings — [ARENE RN 3/2022](https://arene.org.mz/wp-content/uploads/2023/06/Resolucao-Normativa-n.o-3ARENE2022-Regulamento-de-Normas-Tecnicas-e-de-Seguranca.pdf)

### Inferences
- The program should print: "No Mozambican dwelling wiring code identified; calculation follows RTIEBT (Portugal) / IEC 60364 by designer's choice; licensing under Decreto 60/2021."
- The memo cites Decree 48/2007 although Decree 60/2021's file name says it revokes Decree 10/2020; the memo's citation is probably outdated.

### Gaps
- Whether RSIUEE is legally in force in Mozambique was not established (no Mozambican instrument adopting it was found).
- INNOQ national standards for LV wiring: none found.
- Later amendments to RTIEBT (Portugal) were not checked.

## Q2. Supply characteristics (EDM)

### Takeaway
Design for 230 V single-phase / 400 V three-phase, 50 Hz. Contracted power is chosen per customer; only the 1.1 kVA social limit and 19.8 kVA large-LV boundary were confirmed, not EDM's list of steps.

### Cited Findings
- [MZ] ARENE's service-quality regulation: typical nominal LV is 400 V three-phase and 230 V single-phase, 50 Hz; the concessionaire installs and owns prepayment active-energy meters (Art. 17); meter error of 3% counts as defective (Art. 19) — [RN 4/ARENE/2022](https://arene.org.mz/wp-content/uploads/2023/06/Resolucao-Normativa-n.o-4ARENE2022-Regulamento-de-Qualidade-de-Servico-e-Relacoes.pdf)
- [MZ] Decree 80/2022 Art. 30: social consumer = dwelling with 1.1 kVA contracted and monthly use up to 125 kWh; domestic consumer = dwellings and private annexes; LV above 19.8 kVA and below 39.6 kVA = large LV consumer — [Decreto 80/2022](https://arene.org.mz/wp-content/uploads/2023/04/Decreto-nr-80.2022-Regulamento-Sistema-Tarifario.pdf)
- Tariffs, April 2025, MZN/kWh: social 1.03; domestic 7.58 plus 257.97/month fixed; CREDELEC is EDM's prepaid system with no monthly fee per the same page (about 78% of customers in 2020) — [energypedia](https://energypedia.info/wiki/Situa%C3%A7%C3%A3o_da_Eletricidade_em_Mo%C3%A7ambique) (secondary; "fixed charge" for domestic vs "no monthly fee" for Credelec is ambiguous on that page)
- Plugs: 230 V 50 Hz; types C and F official, type M widespread, some type N — [worldstandards](https://www.worldstandards.eu/electricity/plug-voltage-by-country/mozambique/) (secondary)
- EDM new connection (business customers): application, contract and payment, connection; documents include electrical project, NUIT, property title — [Scribd copy of EDM page](https://www.scribd.com/document/866097909/Novas-Ligacoes-EDM-Electricidade-de-Mocambique) (weak source)

### Gaps
- EDM's contracted-power steps, the single-phase maximum, the supply voltage tolerance for the public grid, the earthing arrangement EDM delivers, and prospective short-circuit current were not found. EDM sites could not be fetched. Ask EDM; make them program inputs.
- ARENE RN 3/2022 gives ±10% voltage for mini-grids up to 150 kW only — [source](https://arene.org.mz/wp-content/uploads/2023/06/Resolucao-Normativa-n.o-3ARENE2022-Regulamento-de-Normas-Tecnicas-e-de-Seguranca.pdf)

## Q3. Numeric design rules

### Takeaway
RTIEBT supplies contracted power, circuit limits, minimum sections, Iz, correction factors, voltage drop and protection rules. It gives no minimum sockets/lights per room and no dwelling internal demand factors, so these are borrowed from NBR 5410 and other guides.

### Cited Findings

All "[RTIEBT]" items: [Portaria 949-A/2006](https://files.dre.pt/gratuitos/1s/2006/09/17501.pdf) **[PT]**.

**Contracted power (RTIEBT 801.5.2.2), minimum**
| Dwelling | 1-phase 230 V | 3-phase 400 V |
|---|---|---|
| 1 compartment | 3.45 kVA (15 A) | 6.90 kVA (10 A) (the 3-phase row covers up to 6) |
| 2-6 compartments | 6.90 kVA (30 A) | 6.90 kVA (10 A) |
| more than 6 | 10.35 kVA (45 A) | 10.35 kVA (15 A) |
"Compartment" is not defined, per [Circuia summary](https://www.circuia.com/pt/normas/rtiebt).

**Final circuits (801.5.3, 801.5.6, 801.5.9)** [RTIEBT]
- Generally single-phase; generally max 8 utilisation points per circuit; grouped 16 A sockets in one appliance count as one point.
- Fixed air conditioners on separate circuits, max 5 units per circuit.
- All circuits have a PE conductor. Sockets up to 16 A shuttered.
- Automatic disconnection devices in dwellings must be differential (801.5.9); RCD ≤0.5 A provides fire protection (801.5.4.1). [Circuia](https://www.circuia.com/pt/normas/rtiebt) reads the general limit as 500 mA.

**Minimum sections** [RTIEBT 801.5.8]: lighting 1.5 mm²; sockets 2.5; water heater 2.5; washer/dryer/dishwasher 2.5; cooker 4; air conditioning 2.5 (copper). Sockets may use 1.5 mm² on lighting circuits under two conditions (801.5.8). General (524, Quadro 52J): fixed power/lighting copper 1.5 mm², aluminium 2.5 mm².

**Breaker ratings per circuit** (not from RTIEBT; [Circuia](https://www.circuia.com/pt/normas/rtiebt)'s own choice): lighting 10 A; sockets, washer, water heater 16 A; cooker 4 mm² 25 A (6 mm² / 32 A above 5.75 kW).

**Iz, copper, PVC 70 °C, 30 °C air, amperes** — RTIEBT Quadro 52-C1 (2 loaded) / 52-C3 (3 loaded), and [Prysmian guide, Table 7](https://br.prysmian.com/sites/default/files/atoms/files/Guia_de_Dimensionamento-Baixa_Tensao_Rev9.pdf) [IEC-type table in a BR guide]. Cells are "2 loaded / 3 loaded".
| mm² | A1 | A2 | B1 | B2 | C |
|---|---|---|---|---|---|
| 1.5 | 14.5/13.5 | 14/13 | 17.5/15.5 | 16.5/15 | 19.5/17.5 |
| 2.5 | 19.5/18 | 18.5/17.5 | 24/21 | 23/20 | 27/24 |
| 4 | 26/24 | 25/23 | 32/28 | 30/27 | 36/32 |
| 6 | 34/31 | 32/29 | 41/36 | 38/34 | 46/41 |
| 10 | 46/42 | 43/39 | 57/50 | 52/46 | 63/57 |
| 16 | 61/56 | 57/52 | 76/68 | 69/62 | 85/76 |
| 25 | 80/73 | 75/68 | 101/89 | 90/80 | 112/96 |
| 35 | 99/89 | 92/83 | 125/110 | 111/99 | 138/119 |
- A1/A2 = conduit in insulating wall; B1/B2 = conduit on/in wall or trunking; C = fixed directly to wall/ceiling (Prysmian Table 5).

**Ambient temperature factor, PVC, air** (Quadro 52-D1; same in Prysmian Table 11): 10 °C 1.22; 15 1.17; 20 1.12; 25 1.06; 30 1.00; 35 0.94; 40 0.87; 45 0.79; 50 0.71; 55 0.61; 60 0.50. (Intermediate values from [Prysmian](https://br.prysmian.com/sites/default/files/atoms/files/Guia_de_Dimensionamento-Baixa_Tensao_Rev9.pdf); 10, 30, 40, 60 also seen in RTIEBT.)
**Soil temperature, PVC** (52-D2): 10 1.10; 20 1.00; 30 0.89; 40 0.77; 50 0.63; 60 0.45.
**Grouping, circuits in conduit/embedded** (52-E1): 1:1.00; 2:0.80; 3:0.70; 4:0.65; 5:0.60; 6:0.57; 7:0.54; 8:0.52; 9:0.50; 12:0.45; 16:0.41; 20:0.38.
Iz_corrected = Iz_table × k_temp × k_group.

**Overload coordination** (433.2) [RTIEBT]: Ib ≤ In ≤ Iz and I2 ≤ 1.45 Iz.
- MCB to IEC 60898: standard In = 6, 8, 10, 13, 16, 20, 25, 32, 40, 50, 63, 80, 100, 125 A; magnetic trip B 3-5 In, C 5-10 In, D 10-20 In; curve diagrams show 1.13 In and 1.45 In — [Siemens catalogue](https://assets.new.siemens.com/siemens/assets/api/uuid:5e2a000b-6c1f-43be-853e-1799db7956e2/catalogo-minidisjuntores-janeiro-2022-net.pdf)

**Short circuit** (434.3.2) [RTIEBT]: t ≤ (k·S/Icc)² is the standard thermal check; the extraction printed "t = k·S/Icc" without the square, so verify the exponent in the PDF. For t ≤ 5 s; k = 115 Cu/PVC, 143 Cu/XLPE, 76 Al/PVC.

**RCD 30 mA** [RTIEBT]: high sensitivity (531.2.6), required in certain Part 7/8 locations; water heater in bathroom IΔn ≤30 mA; embedded heating without metal sheath ≤30 mA. [Circuia](https://www.circuia.com/pt/normas/rtiebt): also bathroom volume 3 (701.53), outdoor sockets up to 20 A (471.2.3), EV points; not mandatory for ordinary sockets but recommended.
**Bathroom zones** (701): IP vol0 IPX7, vol1 IPX5, vol2 IPX4, vol3 IPX1; vol2 extends 0.60 m, vol3 to 2.40 m; heights 2.25 m and 3.00 m; supplementary bonding 2.5 mm² protected / 4 mm² unprotected.

**Earthing** [RTIEBT]
- TT: RA × Ia ≤ 50 V (413.1.4.2), Ia = IΔn for an RCD. Entrance breaker with differential function: earth resistance below 100 Ω (801.5.6.1). TT as the normal scheme: [Circuia](https://www.circuia.com/pt/normas/rtiebt).
- PE (Quadro 54F, same metal): S ≤16 → S; 16 < S ≤35 → 16; S >35 → S/2. PE outside the cable: min 2.5 mm² protected, 4 mm² unprotected.
- Buried earthing conductor (54A): 16 mm² mechanically protected without corrosion protection; 25 mm² copper unprotected against corrosion (table garbled, verify).
- Main bonding (547.1.1): ≥ half the largest PE, min 6 mm², may be capped at 25 mm² Cu.
- Electrodes (Annex IV): vertical rod copper/steel ≥15 mm diameter; horizontal copper cable ≥25 mm².
- Insulation test: ≤500 V circuits, 500 V test, ≥0.5 MΩ (Table 61A).

**Voltage drop** (525, Quadro 52O) [RTIEBT]: from installation origin; public LV supply: lighting 3%, other 5%; own MT/BT substation: 6% / 8%.
- Formula [IEC, [electrical-installation.org](https://www.electrical-installation.org/enwiki/Calculation_of_voltage_drop_in_steady_load_conditions)]: single-phase ΔU = 2·IB·(R cosφ + X sinφ)·L; three-phase line voltage ΔU = √3·IB·(R cosφ + X sinφ)·L (the √3 was read as "3" in extraction; verify). L in km; R = 23.7/S Ω/km (S mm², copper); X = 0.08 Ω/km, negligible below 50 mm². ΔU% = 100 ΔU/Un.

**Minimum lights and sockets [BR, NBR 5410 as reported by secondary pages]**
- Lighting load: room ≤6 m² → 100 VA; larger → 100 VA for the first 6 m² + 60 VA per full additional 4 m² — [IFRN course page](https://docente.ifrn.edu.br/odailsoncavalcante/disciplinas/eletricidade-instrumental/instalacoes-eletricas-parte-1)
- Sockets: living/bedroom one per 5 m of perimeter or fraction; kitchen/laundry/service one per 3.5 m or fraction, at least 2 at the sink counter; bathroom ≥1 by the basin; balcony ≥1; other rooms ≤6 m² ≥1 — [engenharia360 (NBR 9.5.2.2.1)](https://engenharia360.com/quantas-tomadas-deve-ter-em-cada-comodo/), [IFRN](https://docente.ifrn.edu.br/odailsoncavalcante/disciplinas/eletricidade-instrumental/instalacoes-eletricas-parte-1)
- VA: kitchen/bath/laundry 600 VA each up to 3, then 100 VA; above 6 outlets at least two of 600 VA and the rest 100; other rooms 100 VA each — [engenharia360](https://engenharia360.com/quantas-tomadas-deve-ter-em-cada-comodo/)
- RTIEBT sets no minimum number of sockets or lights per room — [Circuia](https://www.circuia.com/pt/normas/rtiebt)

**Demand / simultaneity**
- [RTIEBT 311.2] non-simultaneity may be taken into account; no dwelling internal table found.
- [BR] Lighting + general sockets, by total W: ≤1000 0.86; -2000 0.75; -3000 0.66; -4000 0.59; -5000 0.52; -6000 0.45; -7000 0.40; -8000 0.35; -9000 0.31; -10000 0.27; above 0.24. Dedicated circuits, by number: 1-2 1.00; 3 0.84; 4 0.76; 5 0.70; 6 0.65; 7 0.60; 8 0.57; 9 0.54; 10 0.52 — [UFRJ notes](https://www.coe.ufrj.br/~kleber/INST_ELET_RES_PARTE_02.pdf) (the page's original standard/utility is not identified)
- [IEC/French] Alternative: by circuit function lighting 1, heating/AC 1, sockets 0.1-0.2; by number of distribution circuits 0.9 (2-3) down to 0.6 (10+) — [electrical-installation.org](https://www.electrical-installation.org/enwiki/Diversity_factor) (examples only)
- [PT] Collective buildings only (Table 803A): 2-4 dwellings 1.00; 5-9 0.75; 10-14 0.56; ≥50 0.34 — RTIEBT.

### Inferences
- Design current: single-phase IB = S/230; three-phase IB = S/(√3·400); if only active power P is given, S = P/cosφ.
- With MCBs, I2 = 1.45 In (reading of the Siemens diagram), so I2 ≤ 1.45 Iz reduces to In ≤ Iz.
- 50 V / 0.5 A = 100 Ω, consistent with 801.5.6.1.

### Gaps
- Design ambient temperature for Mozambican conduits: none sourced; make it an input (example uses 40 °C).
- RCD In ratings, breaker breaking capacity required at an EDM connection, surge protection obligations: not researched/found.
- Exact NBR 5410 text not read directly (paid standard); minimum lighting points per room is normally 1 ceiling point but no source was read for it.

## Q4. Worked example: 3-bedroom house (4-bedroom variant)

### Takeaway
The sample house gives about 8.2 kVA demand: single-phase, 10.35 kVA, 40 A main, 10 mm². Adding an electric cooker pushes it above single-phase 10.35 kVA and the program must flag it.

### Cited Findings
- Rules and tables used are those in Q3 with their links. All room sizes, lengths, appliance powers and ambient temperature below are **[ASSUMPTION]**, not data from any source. Results are my own arithmetic.

**1. Rooms, lighting and sockets (NBR rules)**
| Room | Area m² / perimeter m (assumed) | Light VA | Sockets | Socket VA |
|---|---|---|---|---|
| Living | 20 / 18 | 280 | 4 | 400 |
| Bedrooms x3 | 12 / 14 each | 160 each | 3 each | 300 each |
| Kitchen | 10 / 13 | 160 | 4 | 1900 |
| Bathrooms x2 | 4 each | 100 each | 1 each | 600 each |
| Corridor | 6 | 100 | 1 | 100 |
| Veranda | 8 | 100 | 1 | 100 |
| Laundry | 4 / 8 | 100 | 3 | 1800 |

Totals: lighting 1420 VA; sockets 6400 VA; together 7820.

**2. Dedicated appliances (assumed nameplates):** water heater 2000 W; washing machine 2200 W; 3 air conditioners 1200 W electrical input each (cosφ 0.8 assumed); cooker is gas. Total 7800 W.

**3. Demand.** Lighting+sockets at cosφ = 1 (assumption): 7820 W x 0.35 = 2737 W. Dedicated, 5 circuits: 7800 x 0.70 = 5460 W. Total 8197 W; IB = 8197/230 = 35.6 A. (AC cosφ is ignored in this sum; the factor table is in W.)
RTIEBT minimum for 5 compartments (living, kitchen, 3 bedrooms; counting is an assumption) is 6.9 kVA; demand exceeds it, so choose **10.35 kVA, 45 A**.

**4. Circuits** (B1, 2 loaded, 40 °C → 0.87; two circuits per conduit → 0.80)
| Circuit | Points | IB A | mm² | In A | Iz corrected A | Length m | ΔU V (%) |
|---|---|---|---|---|---|---|---|
| L1 light living, beds, corridor | 5 | 3.7 | 1.5 | 10 | 17.5x0.87x0.8 = 12.2 | 20 | 2.36 (1.0) |
| L2 light kitchen, baths, laundry, veranda | 5 | 2.4 | 1.5 | 10 | 12.2 | 20 | 1.54 (0.7) |
| S1 living, corridor, veranda | 6 | 2.6 | 2.5 | 16 | 24x0.87x0.8 = 16.7 | 25 | 7.6 at 16 A (3.3) |
| S2 bedrooms 1-2 | 6 | 2.6 | 2.5 | 16 | 16.7 | 25 | 7.6 at 16 A (3.3) |
| S3 bedroom 3, both baths | 5 | 6.5 | 2.5 | 16 | 16.7 | 25 | 7.6 at 16 A (3.3) |
| S4 kitchen | 4 | 8.3 | 2.5 | 16 | 16.7 | 15 | 4.55 at 16 A (2.0) |
| S5 laundry | 3 | 7.8 | 2.5 | 16 | 16.7 | 15 | 4.55 at 16 A (2.0) |
| Water heater | 1 | 8.7 | 2.5 | 16 | 16.7 | 15 | 2.47 (1.1) |
| Washer | 1 | 9.6 | 2.5 | 16 | 16.7 | 15 | 2.72 (1.2) |
| AC x3 (one circuit each) | 1 | 6.5 | 2.5 | 16 | 16.7 | 20 | 1.99 (0.9) |

- All satisfy IB ≤ In ≤ Iz. Three circuits in one conduit would give 24x0.87x0.70 = 14.6 A < 16 A: the program must then split conduits or upsize.
- Main/supply cable: IB 35.6, In 40 A. 6 mm²: 41x0.87 = 35.7 A, fails. **10 mm²**: 57x0.87 = 49.6 A, passes. PE = 10 mm². Assumed length 15 m: ΔU = 2x35.6x2.37x0.015 = 2.53 V (1.1%).
- Cumulative drop: worst lighting 1.1 + 1.0 = 2.1% (≤3%); worst sockets 1.1 + 3.3 = 4.4% (≤5%).
- Protection: differential devices on all circuits (801.5.9); 30 mA for bathroom, outdoor, water heater and (recommended) all sockets; upstream up to 500 mA. TT with RA < 100 Ω; main bonding min 6 mm².

**5. Variants**
- Electric cooker, assumed 5000 W: IB 21.7 A, 4 mm², 25 A. Sharing a conduit: 32x0.87x0.8 = 22.3 A < 25 A fails; own conduit 27.8 A passes. Demand: 12800 x 0.65 + 2737 = 11057 W = 48 A, above 45 A: go three-phase (balance phases) or confirm a different demand basis with EDM.
- 4th bedroom (12 m²): +160 VA light, +3 sockets/+300 VA. Lighting+sockets 8280 W, factor 0.31 = 2567 W, demand 8027 W. The lower result than for 3 bedrooms is an artefact of the step table; the program should not let demand fall when load is added (use the larger of adjacent-band values).

### Inferences
**Suggested program flow:** rooms → lighting VA and sockets → circuits (≤8 points, dedicated appliances separate) → demand → contracted power → IB → smallest standard In ≥ IB → smallest section ≥ legal minimum with In ≤ Iz x factors → cumulative ΔU check → short-circuit check → PE, RCD, earth. User/EDM inputs: ambient temperature, installation method, lengths, nameplates and cosφ, phase type, Icc at origin, measured earth resistance, demand-factor method.

### Gaps
- No short-circuit verification in the example (Icc at the EDM connection unknown).
- The example was not checked against any Mozambican inspection practice; a qualified technician must validate before execution.
