# Detailing and verification of small RC houses: rules, formulas and test cases

Reading conventions:
- "Cited" means taken from the linked page as returned by a fetch tool, which summarises the page. Check any number against the printed page before hard-coding it, above all where noted as OCR or approximate.
- "DERIVED" means hand-calculated by the researcher. It is not from a source and needs independent review before it becomes a golden test.
- "BACKGROUND" means engineering knowledge not verified against a source in this research.

## 1. Short column created by a mid-storey stair landing beam

### Takeaway
A mid-height landing beam roughly halves the free length of the column, so the capacity-design shear rises by about 2 to 2.25 times. The EC8 full-height rule (lc/hc < 3) often does NOT trigger for this case, so the engine must compute the shear from the real clear length and not rely on that ratio alone.

### Cited Findings
- EC8 (cited as 5.4.3.2.2(5); the thesis prints "4.4.3.2.2 (5)", apparently a typo): if lc/hc < 3, the whole height of the primary seismic column is a critical region. [FEUP thesis, p. 38 (approx.)](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf)
- DCM columns, capacity design: Mi,d = gamma_Rd * MRc,i * min(1; SumMRb/SumMRc), gamma_Rd = 1.1; V1,Ed = gamma_Rd*(MRc,1 + MRc,2)/lcl. [same thesis, eqs 2.41-2.42, pp. 35-36 (approx.)](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf); consistent with [JRC EUR 25204 EN, pp. 61-65](https://core.ac.uk/download/38623203.pdf)
- DCM column detailing: nu_d <= 0.65; lcr = max{hc; lcl/6; 0.45 m}; 1% <= rho_l <= 4%; bar >= 8 mm; >= 3 bars per face; restrained bars <= 200 mm apart; hoop >= max(6 mm; dbL/4); critical-zone spacing s <= min{b0/2; 175 mm; 8 dbL}; omega_wd >= 0.08 at the base. [FEUP thesis, Quadro 2.9, p. 41](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf)
- CONFLICT on rho_min and bars per face for DCM: the thesis gives 1% and 3 bars; Fardis Table 5.2 gives rho_min = 0.1*Nd/(Ac*fyd) (floor 0.2%) and >= 2 bars per side for DCM, 1% being DCH [Fardis notes, p. 98](https://eclass.upatras.gr/modules/document/file.php/CIV1516/Chapter%205_seismic%20design%20of%20rc%20buildings%20to%20ec8%20Notes%20MNFardis.pdf); JRC also gives 0.1Nd/(Ac fyd) >= 0.2% and 2 bars [JRC, pp. 64-65](https://core.ac.uk/download/38623203.pdf). EN 1998-1 itself asks for 1% and at least one intermediate bar per side (BACKGROUND), which agrees with the thesis. Use 1% and 3 bars (conservative) until EN 1998-1 5.4.3.2.2 is checked.
- Minimum column side: 200 mm DCM, 250 mm DCH. [Fardis notes, p. 69](https://eclass.upatras.gr/modules/document/file.php/CIV1516/Chapter%205_seismic%20design%20of%20rc%20buildings%20to%20ec8%20Notes%20MNFardis.pdf)
- Captive columns next to partial-height infill: capacity shear uses the clear length l_cl (part not in contact); hoops extend into the contact part over a length equal to the column depth; the whole column is a critical region; if l_cl < 1.5 x column depth, diagonal bars resist M and V. A column with infill on one side only is critical over its full clear height. [Fardis, JRC Lisbon slides 13-15](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/S5_EC8-Lisbon_M%20FARDIS.pdf)
- Short columns (shear span ratio alpha_s < 2) fail by brittle explosive shear; ordinary hoops are the least effective arrangement and inclined bars behave better. [Univ. Evora dissertation, pp. 4-7](https://dspace.uevora.pt/rdpc/bitstream/10174/12229/1/DISSERTA%c3%87%c3%83O%20BRUNO%20DINIZ%20%28n%c2%ba9133%29.pdf)
- Portuguese guidance states short-column situations should be avoided. [FEUP thesis, section 2.4, pp. 12-13](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf)

### Inferences

**TEST SC-1 (DERIVED). Column 250x250, mid-height landing.**
Inputs: b = h = 250 mm; cover 30; hoop 8; 4 x 16 mm bars (2 per face, 402 mm2); d = 204, d' = 46; C25/30, fcd = 16.67 MPa (alpha_cc = 1.0); A500, fyd = 435; Es = 200 GPa; eps_cu = 0.0035; rectangular block 0.8x; NEd = 300 kN; gamma_Rd = 1.1; SumMRb/SumMRc factor taken as 1.0 (conservative).
(4 bars do not meet the 3-bars-per-face rule; this is a mechanics test, not a detailing model. It also equals rho = 1.29%.)
- Neutral axis: compression steel does not yield. 3333.3x + 402*700(x-46)/x - 402*435 = 300000, so x = 97.8 mm, sigma_s' = 370.6 MPa.
- MRd = 325.9*(125-39.1) + 149.0*79 + 174.9*79 (kN, mm) = 53.6 kNm.
- Landing at mid-height, lcl = 1.20 m: VEd = 1.1*2*53.6/1.20 = 98.2 kN.
- Same column without landing, lcl = 2.70 m: VEd = 43.7 kN. Ratio 2.25.
- lcl/hc = 4.8, so the lc/hc < 3 rule does not trigger; shear span ratio = lcl/(2h) = 2.4.
- z = 0.9d = 183.6; cot(theta) = 2.5: Asw/s = VEd/(z*fywd*cot) = 492 mm2/m, so 2-leg 8 mm (100.5 mm2) s <= 204 mm. With cot = 2.0, s <= 163 mm.
- VRd,max (nu1 = 0.54, alpha_cw = 1.0, cot 2.5) = 250*183.6*0.54*16.67/2.9 = 142 kN > 98 kN.
- DCM confinement: b0 = 250-2*30-8 = 182; s <= min(91; 175; 128) = 91, use 90 mm. Confinement governs over shear.
- lcr = max(250; 200; 450) = 450 mm at each end. With 2 x 450 in 1200 mm, confine the full segment.

Engine rules (proposal):
1. Put a node on the column at the landing level and split it into two members, each with its own clear length. Apply the landing beam reactions (G and Q) and its end moments/torsion there. This also addresses weakness (2).
2. For every column segment compute VEd = gamma_Rd*(MRd,top + MRd,bot)/lcl and take the larger of this and the analysis shear.
3. Flag "captive/short column" whenever a beam, slab or partial wall frames into a column between floors, whatever lcl/h is. Treat the whole height as critical (stricter than the code trigger).
4. If lcl < 1.5h, require diagonals or reject the layout.
5. Include the landing and flights as a possible lateral brace: the inclined flight acts as a strut and changes the frame stiffness.

Alternatives that avoid it (BACKGROUND/design judgement; no source with a solved design was found):
- Landing beam carried by hanging stubs (pendurais) from the floor beam above, or short posts off the beam below, with no tie to the main columns. Check the hanger in tension with full anchorage, or the post on a beam as a point load.
- Separate the landing beam from the columns: set it inward on its own supports, with a gap.
- Stair as one folded slab spanning floor beam to floor beam, with no mid-height beam. Longer span, thicker slab.
- Landing cantilevered from a floor or a wall, or cantilever/self-supported flights. Torsion and deflection become critical.
- If unavoidable, keep the landing beam and design as SC-1.

### Gaps
- Text of EC8 5.5.3.2.2 (cited by the coordinator for a clear-length ratio) was not retrieved. 5.5.x applies to DCH. Do not cite it in the engine until read.
- No free source with a fully solved stair-induced short column, or comparing the alternative schemes, was found.

## 2. Stair slabs with landings

### Takeaway
Common practice is to analyse flight plus landings as a strip (inclined beam) or as part of a floor grid model. No good free source on kink detailing was retrieved.

### Cited Findings
- Worked Portuguese example (stair LE1): landing and flight 0.20 m; finishes 1.50 kN/m2; live load 3.00 kN/m2; design loads 13.28 kN/m (landing) and 18.30 kN/m (flight); MEd = 55.80 kNm, VEd = 41.40 kN, VRd = 89.86 kN, mu = 0.11, main bars 16 mm at 0.20 m. Forces from FTOOL; span length was not returned, so it is not yet a complete test. [ISEP thesis (L. Cruz, 2013), section 5.4.4 and Annex A.3](https://recipp.ipp.pt/bitstreams/754f2ca3-6f90-4565-9b23-32cde8c584db/download)
- TQS software offers a full model (floor grid plus the floors above and below with flights and landings) and a simplified single-floor model with approximate supports that "may" give inadequate forces at some connections. Flight bottom steel may continue as landing top steel or anchor independently. [TQS documentation](https://docs.tqs.com.br/Docs/PrintAllReport/3802)
- CYPE's stair tool takes support type at top and bottom and characteristic loads; self-weight is automatic; it does not check manually edited quantities. Its manual does not describe the analysis model or load transfer to the frame. [CYPE Elementos Estruturais manual, pp. 7-10](https://downloads2.cype.com/documentos_pt/manuais/eestru03.pdf)

### Inferences
- Engine model (BACKGROUND): 1 m strip; horizontal span; flight self-weight per plan area = gamma*t/cos(alpha) + steps gamma*r/2; supports simple unless fixity is justified; design span moment near wl2/8 plus nominal top steel at supports.
- Kink detail (BACKGROUND): at a re-entrant (inside) corner a tension bar must not follow the bend, because its resultant pushes the cover off. Use two separate bars that cross and continue straight into the compression zone, each anchored lbd beyond the crossing. Test this as a geometric rule: no tension bar polyline with a re-entrant bend.
- Landing and beam reactions from the stair model must be passed to the frame model.

### Gaps
- No retrieved source for kink/re-entrant detailing. Verify with EN 1992-1-1 section 9 or a university note before release.

## 3. Seismic detailing minimums (REBAP and EC8 DCL/DCM)

### Takeaway
REBAP gives a compact, testable rule set (arts 120-122 normal ductility; 142-146 improved). EC8 DCL adds almost nothing to EC2; DCM adds critical regions, capacity design and confinement.

### Cited Findings
REBAP, from a copy of the official regulation; page numbers approximate. [REBAP PDF](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf). Official record (text needs JavaScript): [DL 349-C/83](https://diariodarepublica.pt/dr/detalhe/decreto-lei/349-c-1983-435595)
- Columns, normal ductility (pp. 89-91): art 120 min side 20 cm, slenderness <= 140; art 121 total steel >= 0.6% (A400/A500) or 0.8% (A235), max 8% including laps, min bar 10 mm (A400/500) or 12 mm (A235), spacing <= 30 cm, faces <= 40 cm may have corner bars only; art 122 hoop spacing <= min(12 x smallest bar dia; smallest side; 30 cm), hoops >= 8 mm if bars >= 25 mm, every bar held by a hoop leg angle <= 135 deg.
- Beams (pp. 75-76): art 89 li/h <= 20*eta (eta = 1.4 A235, 1.0 A400, 0.8 A500); art 90 min tension steel 0.25% / 0.15% / 0.12% of bt*d, max 4% of section.
- Improved ductility (pp. 101-104): art 143 beams b >= 20 cm and > h/4, l/h >= 4, x <= 0.3d over 2d at joints, one face >= 50% of the other, continuous steel >= 1/4 of the largest support steel and >= 2 x 12 mm per face, no laps within 2d, stirrups there s <= min(0.25d; 15 cm), first <= 5 cm, ratio >= 0.10% (A400/500).
- art 144 columns: NSd <= 0.6 fcd Ac; side >= 30 cm; slenderness <= 70; steel 0.6% (A400/500) to 6%; sum of column MRd > sum of beam MRd at joints; end zones (>= largest side and clear height/6) hoops >= 8 mm at <= 10 cm, no laps.
- art 145 joints: ties at <= 10 cm.
- Behaviour coefficients, frames: 2.5 normal, 3.5 improved; frame-wall 2.0/2.5; walls 1.5/2.0 (art 33.2, p. 31).
- A software manual agrees on 20 cm, 0.6% and the art 122 spacing but prints column max "0.4%", an evident error. [Graitec Tricalc manual, pp. 21-23](https://download.graitec.com/public/Tricalc-Gest2025/Documentation/Manual%20de%20Normas%20e%20Regulamentos-PT.pdf)

EC8:
- DCL: no requirements beyond EC2 except materials; recommended only for low seismicity. [FEUP thesis, p. 15](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf)
- DCM beams: bw <= min{bc+hw; 2bc}; eccentricity <= bc/4; lcr = hw; rho_min = 0.5 fctm/fyk; As'/As >= 0.5 in critical zones; hoops >= 6 mm at s <= min{hw/4; 24 dbw; 225; 8 dbL}; first hoop <= 50 mm; capacity shear VEd = (MRb1 + MRb2)/lcl + V(g + psi2 q) with gamma_Rd = 1.0; 1 <= cot(theta) <= 2.5. [same, Quadro 2.7, p. 32 and eqs 2.25-2.26](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf)
- Strong column / weak beam: SumMRc >= 1.3 SumMRb, both directions. [same, eq. 2.19, p. 34](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf)
- DCM joint hoops follow the column critical-region rules. [JRC EUR 25204, flow chart p. 58](https://core.ac.uk/download/38623203.pdf)
- DCM column hoops outside critical regions: spacing <= min(12 dbL; 0.6hc; 0.6bc; 240 mm), from a garbled extraction; verify. [JRC, pp. 64-65](https://core.ac.uk/download/38623203.pdf)

### Inferences
- For houses, a safe default is DCM-style detailing for columns even where DCL is allowed: the cost is mostly extra hoops.
- Column lower bound to use when both regimes must pass: 25x25 cm (DCM allows 20; REBAP improved ductility needs 30).

### Gaps
- Mozambique seismic zoning, design ag, and legal status of RSA/REBAP versus Eurocodes in Mozambique were not researched. LEM papers cite REBAP and RSA (see section 7).
- Weakness (3), plane-frame analysis with simplified wind/seismic (torsion, accidental eccentricity, diaphragm), was not researched.

## 4. Worked examples usable as automated tests

### Takeaway
The punching case below reproduces the published values by independent arithmetic and is the strongest golden test. Beam, footing, slab and short-column cases marked DERIVED need a second check.

### Cited Findings
**TEST SH-1. Vertical stirrups (EC2).** bw = 150, d = 550, z = 500 mm, 2-leg 12 mm at 150, fyd = 391 MPa. fck 30: cot = 1.29, VRd,s ~ 380 kN; fck 60: cot 1.90, ~560 kN; fck 90: cot 2.38, ~701 kN. For VEd = 600 kN, fck 30: 12 mm at 170, cot 1.80, extra longitudinal force ~540 kN. [ECP Worked Examples, Ex. 6.4, pp. 37-38](https://www.theconcreteinitiative.eu/images/ECP_Documents/Eurocode2_WorkedExamples.pdf)
**TEST SH-2. Inclined 45 deg stirrups**, 10 mm 2-leg at 150, fck 30: VRd,s ~ 605 kN. [same, Ex. 6.5, p. 41](https://www.theconcreteinitiative.eu/images/ECP_Documents/Eurocode2_WorkedExamples.pdf)

**TEST PU-1. Punching, interior column.** VEd = 705 kN, beta = 1.15, column 500x500, d = 164, fck 25, rho_l = 0.83%, fywd,ef = 291. Expected: face vEd ~ 2.47 MPa <= vRd,max ~ 3.6; at u1 vEd ~ 1.22 > vRd,c ~ 0.66, so reinforcement needed, ~830 mm2 per perimeter. [JRC/ECP workshop examples, section 3.2.2.3, pp. 71-75](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf)

**TEST SL-1. Column second order.** 500x500, l0 ~ 3.1 m, NEd = 4384 kN, MEd = 42 kNm, C30/37. Expected: lambda ~ 22.5 > lambda_lim ~ 11.5; e2 ~ 14 mm; total M ~ 214.8 kNm; 8 x 20 mm. [same, section 3.2.2.4, pp. 75-84](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf) (OCR; verify)

**TEST BM-0. T-beam.** d = 372: MEd = 89.3 kNm, beff = 2611, As ~ 616 mm2 (4 x 14); support MEd = 132.9 kNm, bw = 250, As ~ 947 mm2. Shear: VEd,red = 115.52 kN, z = 0.9d, fywd 435, cot 2.5, fck 25: VRd,c = 47.90 kN; Asw/s ~ 317 mm2/m; 6 mm 2-leg at 175 (339); VRd,max ~ 259.8 kN. [same, pp. 57-63](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf) (OCR; verify)

**TEST BX-1. Biaxial column (web source, lower reliability).** 400x400, NEd = 3000, Mz = 130, My = 110 kNm, C30, B500, l0 = 2975: lambda ~ 25.7 < lambda_lim ~ 27; check (MEdz/MRdz)^a + (MEdy/MRdy)^a <= 1; a = 1.0 at NEd/NRd 0.1, 1.5 at 0.7; with MRd ~ 202, a ~ 1.43, sum ~ 1.00. The page mixes its moments between directions; use as a smoke test only. [structuralguide.com](https://www.structuralguide.com/biaxial-bending-for-eurocode-2/)

**Footing formulas.** e <= B/6: q = N/(BL)*(1 +/- 6e/B); e > B/6: qmax = 2N/(3 L c), c = distance from load resultant to the compressed edge. [Fayoum Univ. CE402 lecture 6](https://fayoum.edu.eg/stfsys/stfFiles/243/158/6-Eccecntric%20Footing.pdf). Its numeric example is garbled in extraction; do not use as a test.
A 2.0x2.0x0.8 m footing by strut-and-tie (Fs ~ 1458 kN, As ~ 3353 mm2, 17 x 16 mm) is in [the workshop examples, pp. 107-113](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf); not a house-scale case.

**Slab tables.** Bares form: M = mu*p*lx^2/100, lambda = ly/lx; reactions V = nu*p*lx/10. [P. Bastos, UNESP notes, pp. 18-21](https://professor.pucgoias.edu.br/SiteDocente/admin/arquivosUpload/3922/material/Paulo%20Bastos_Lajes%20de%20Concreto_2015.pdf). The coefficient tables (A-8 to A-17) were not in the retrieved part.

### Inferences
**PU-1 independent check (DERIVED, matches):** u0 = 2000, u1 = 2000 + 4*pi*164 = 4061 mm; vEd,u1 = 1.15*705000/(4061*164) = 1.217; k = min(2; 1+sqrt(200/164)) = 2.0; vRd,c = 0.12*2.0*(0.83*25)^(1/3) = 0.660; vEd,u0 = 2.47; vRd,max = 0.4*0.6*(1-25/250)*16.67 = 3.6.

**TEST BM-1 (DERIVED). Rectangular beam.** b = 200, h = 400, d = 360, C25/30, A500, MEd = 60 kNm, VEd = 60 kN.
- mu = 0.1389; omega = 1 - sqrt(1-2mu) = 0.1501; x = omega*d/0.8 = 67.6 mm; As = 414 mm2 (3 x 14 = 462); As,min(EC2) = 97 mm2.
- VRd,c: k = 1.745, rho = 0.00642, vRd,c = 0.528 MPa, VRd,c = 38.0 kN < 60: stirrups.
- cot 2.5, z = 324: Asw/s = 170 mm2/m; minimum 0.08*sqrt(fck)/fyk*bw = 160 mm2/m.
- Gravity only: 6 mm 2-leg at 250 (226 mm2/m; s <= 0.75d = 270).
- DCM critical zone: s <= min(100; 144; 225; 112) = 100 mm.

**TEST SLAB-1 (DERIVED, BACKGROUND formulas). Marcus, four simply supported edges.**
kx = lambda^4/(1+lambda^4); nu = 1 - (5/6)*lambda^2/(1+lambda^4); mx = nu*kx*q*lx^2/8; my = nu*(1-kx)*q*ly^2/8.
lx = 4, ly = 5, q = 10 kN/m2: kx = 0.7094, nu = 0.6216, mx = 8.82, my = 5.65 kNm/m.
Sanity: square slab gives m = q l^2/27.4.
**TEST SLAB-2 (DERIVED).** One-way simply supported, l = 3.5, q = 10: m = ql^2/8 = 15.31 kNm/m, v = 17.5 kN/m.

**TEST FT-1 (DERIVED). Eccentric footing.** B = L = 1.5 m, N = 300 kN (including self-weight), M = 30 kNm: e = 0.10 < 0.25; qmax = 186.7, qmin = 80.0 kPa; effective width B' = 1.30, q' = 153.8 kPa.
**TEST FT-2 (DERIVED).** Same, M = 90: e = 0.30 > B/6; c = 0.45; qmax = 296.3 kPa; contact length 1.35 m.

Biaxial exponent third point (BACKGROUND): a = 2.0 at NEd/NRd = 1.0.

### Gaps
- No verified Marcus/Bares coefficient table for edge-continuity cases.
- No complete, house-scale, published eccentric footing or column-footing punching example with clean numbers.
- Footing punching and footing bending for house sizes not covered by a test.

## 5. Soil bearing values and site investigation

### Takeaway
Presumed values are only for preliminary sizing; the engine must label an assumed soil capacity as unverified and require a ground check.

### Cited Findings
- BS 8004 presumed bearing values (kPa; shear-failure safety only, settlement not considered): dense gravel > 600; medium-dense gravel 200-600; loose gravel < 200; compact sand > 300; medium-dense sand 100-300; loose sand < 100; very stiff boulder/hard clay 300-600; stiff clay 150-300; firm clay 75-150; soft clay/silt < 75; very soft clay, peat, made ground: not applicable. [UWE Geocal](https://environment.uwe.ac.uk/geocal/foundations/founbear.htm)
- Low-rise housing: typically no more than one trial pit per dwelling, checked for representativeness with a dynamic penetrometer; foundations commonly < 3 m deep, so investigation need not exceed 5 m in most cases. [NPTC course document on site investigation, p. 6](https://moodle.nptcgroup.ac.uk/pluginfile.php/1033853/mod_resource/content/1/Site%20Investigation%2C%20Simple%20Foundations%20for%20Low%20Rise%20Housing.pdf)

### Inferences
Engine rules (proposal): require soil type and source of qadm as inputs; default no higher than 100 kPa with a printed warning (design judgement, not a code value); refuse automatic footing design for soft clay, very loose sand, peat or fill; recommend at least one trial pit to below foundation level, with water table noted.

### Gaps
- No Mozambique-specific bearing data (dune sands, black clays, high water table) retrieved.
- EC7 investigation depth rules not retrieved.

## 6. Low/moderate seismicity and what remains of weaknesses 2-4

### Takeaway
Weakness (2) is fixed by section 1 rules 1-2; (4) by section 5; (3) was not researched.

### Cited Findings
- DCL is recommended only for low seismicity. [FEUP thesis, p. 15](https://repositorio-aberto.up.pt/bitstream/10216/140452/3/541601.pdf)

### Inferences
- Regression tests for weakness (2): (a) sum of column base reactions equals total load including landing beam reactions; (b) column segment count at a landing = 2; (c) VEd of a split column exceeds that of the unsplit one.

### Gaps
- Low-seismicity threshold values, 3D analysis requirements and wind provisions not retrieved.

## 7. Common errors and collapse causes (Mozambique and Africa)

### Takeaway
The Mozambican cases point at gaps between design and execution (changed reinforcement, unauthorised design changes, poor formwork, low cover, thin slabs) and at weak or missing drawings, with little inspection.

### Cited Findings
- Maputo, ZEN II slab collapse during construction, 17 September 2019, 2 dead: inadequate formwork support, bent props, vibration, possibly excess fresh concrete load; no qualified site staff; slab reinforcement differed from the approved design with no calculation note; materials not tested at LEM. [O País](https://opais.co.mz/houve-negligencia-na-queda-da-laje-da-zen-ii/); no authority had inspected [Carta de Moçambique](https://cartamz.com/sociedade/15348/3471-queda-da-laje-em-maputo-autoridades-nao-fiscalizaram-a-obra/)
- Beira, July 2023, commercial building under construction, 1 dead, 7 injured: preliminary finding was unauthorised departure from the approved structural design. [RTP/Lusa](https://www.rtp.pt/noticias/mundo/investigacao-aponta-negligencia-do-empreiteiro-em-desabamento-de-predio-em-mocambique_n1501618)
- Maxixe, 4-storey building under construction (LEM): thin slabs, insufficient cover, cracked columns and slabs, excessive deflection, one failed column, variable concrete quality; demolition advised. [CLME2017, ref 6694, pp. 215-216](https://paginas.fe.up.pt/clme/2017/Proceedings/data/papers/6694.pdf)
- Maputo, Av. 24 de Julho, 11-storey flat-slab building: bad survey, drawings not matching as-built, live loads below real use, sparse slab detailing, NO detailing for stairs, foundations or lift shafts; out-of-plumb and misplaced columns; deflection and punching cracks. [CLME2017, ref 6670, pp. 213-214](https://paginas.fe.up.pt/clme/2017/Proceedings/data/papers/6670.pdf)
- Macia school gym roof collapse (2015; RC columns, steel trusses): anchor length 150-200 mm insufficient, fixing differed from design, corrosion. [CLME2017, ref 6704, pp. 409-420](https://paginas.fe.up.pt/clme/2017/Proceedings/data/papers/6704.pdf)
- Maputo, 2026 inspection of 11 buildings (with LEM): age, poor maintenance, water infiltration, equipment added without validation. [360 Mozambique](https://360mozambique.com/business/infrastructure/engineering-laboratory-warns-of-deterioration-of-public-and-private-buildings-in-maputo/)
- Nigeria, literature review: an older estimate (Oyewande 1992) attributes about 50% of collapse factors to faulty design, 40% to site faults, 10% to products; most reported collapses were under construction. [PMC7350131](https://pmc.ncbi.nlm.nih.gov/articles/PMC7350131)

### Inferences
Checks and outputs the engine can automate: cover per element shown on every drawing; minimum slab thickness and deflection check; stairs, foundations and landing supports always detailed; declared live load and use printed; bar schedule as the single source (to expose site substitutions); stated concrete class with testing note; formwork/propping note for slabs; anchorage length check for every anchor and starter bar.

### Gaps
- No study specifically auditing small single-family houses in Mozambique was found. The cases above are mostly larger or public buildings.
