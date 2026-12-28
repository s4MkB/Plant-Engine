# Structural design of 1-3 storey RC frame houses (Mozambique first) - gaps in the Rust engine, rules and check values

## Priority: what is missing or too simplified in the engine (by safety impact)

### Takeaway
The engine is a gravity pre-sizing tool. The largest safety gaps are: no continuity or frame action (support moments, column moments, interior reactions), beam anchorage cut to 0.35 m, stirrup spacing that ignores the REBAP art. 94 shear bands, and horizontal loads that never reach beams or footings.

### Cited Findings
The findings below come from reading the code in `/home/claude/planta/src` on 2026-12-28 (estrutura.rs, normas.rs, verif.rs, armaduras.rs). Rules they are compared against are cited in later sections.

P1 - can produce unsafe members
1. `armaduras.rs`: beam bar length is `vao + 2.0 * amarracao(n, fi).min(0.35)` (same for foundation beams). REBAP anchorage (art. 81) for A400/B25 is 0.36 m (Ø10), 0.43 m (Ø12), 0.58 m (Ø16), 0.72 m (Ø20). The 0.35 m cap under-anchors every diameter from Ø10 up. Fix: remove the cap and use hooks where the support is too short.
2. `estrutura.rs`: every beam is simply supported (`msd = w*L²/8`), and the top steel is designed for `w*L²/12`. A two-span continuous beam has `-w*L²/8` over the middle support, so the top steel is about one third short there.
3. Same model: column load is `w*L/2` per beam end. The middle support of two equal spans takes `1.25 w*L` instead of `1.0 w*L`, so interior columns and footings can be 25 % under-loaded.
4. Columns receive no moment from unbalanced beam moments (only `v_pilar*H/2 + N*e`). Edge and corner columns are the ones affected.
5. `normas.rs::estribos` (RSA-REBAP): maximum spacing is `min(0.9d, 0.25)` at all shear levels. REBAP art. 94 requires 0.5d (max 25 cm) above `tau2*bw*d/6` and 0.3d (max 20 cm) above `2/3 tau2*bw*d`. For bw = 0.20 m, d = 0.36 m, B25, the first threshold is only 47.9 kN.
6. Horizontal loads: the force is split equally among columns, with no storey-by-storey distribution, torsion, beam-end moments, footing moment or sliding check. Footings are sized with axial load only.
7. Slabs: Rankine-Grashof simply supported strips; no designed hogging moment over shared edges, no corner torsion steel, top steel is a fixed Ø8 at 0.20.
8. Balconies and cantilevers: no 5 kN/m² strip (RSA art. 36), no parapet thrust of 0.5 kN/m (art. 39), no cantilever design found.

P2 - unconservative or unverified numbers
9. Column second-order term: code uses `eta = 0.34*sigma_c*Ac/N` = 0.289 fcd Ac/N. The extract of REBAP art. 63 gives `eta = 0.4 fcd Ac/NSd` (capped at 1). If confirmed, e2 is about 28 % low when eta < 1.
10. Effective length is fixed at 0.8 H (braced assumption). An unbraced RC frame has l0 >= H. Creep eccentricity (art. 63) and biaxial check (arts. 52, 61) are missing.
11. `vrd_c` for footings ignores the slab factor `0.6(1.6-d)` of art. 53 (0.84 at d = 0.20 m, so about 16 % optimistic).
12. Top bars in poor-bond position get the good-bond fbd (REBAP art. 80 distinguishes; Table XI not read).
13. Foundation beams are fixed 20x30 with 4Ø10 and are not designed for wall load or tie force. Lintels, parapets, water-tank support and roof (truss/sheet uplift) are not designed.
14. Seismic coefficient defaults 0.16/0.11/0.05 and wind defaults 1.99/1.13/0.59/0.22 kPa are keyed to Diploma 122/2021 zones, not derived from RSA expressions. The memory should say so.

P3 - completeness
15. No load-combination engine (psi factors, favourable/unfavourable permanent loads, SLS quasi-permanent).
16. Only rsa-rebap and eurocodigo profiles; no ACI, NBR, SANS.

### Inferences
- Order of implementation: (a) remove the anchorage cap and add stirrup bands (hours); (b) continuous-beam solver or 2D frame by direct stiffness with pattern loading; (c) column N-M biaxial check on a real interaction surface; (d) slab coefficient table; (e) lateral frame analysis feeding beams, columns, footings; (f) combinations engine.
- Items 2-4 all disappear if the engine analyses plane frames (one per axis) by the stiffness method.

### Gaps
- I did not build or run the engine; the list is from reading source. Parts of main.rs, memoria.rs, desenhos.rs were not read.

## Which codes apply, and their status

### Takeaway
RSA and REBAP are still the usual reference in Mozambique but were revoked in Portugal; no Mozambican decree adopting them was found. Present them as a technical reference.

### Cited Findings
- Portugal's DL 95/2019 revoked RSA and REBAP, with a transition allowing their use until 17 September 2022 - [IST dissertation](https://fenix.tecnico.ulisboa.pt/downloadFile/563345090420289/Dissertacao%20de%20Mestrado%20-%2052009.pdf)
- Mozambique regulations listed by a Safer Schools document: RC regulation Decreto 47723 (1967), loads Decreto 44041 (1961), steel 1965, REGEU 1960; a building code still to be written - [capacity4dev](https://capacity4dev.europa.eu/media/79379/download/1b4b32c3-bc26-4c4f-878e-ba9c22f21dac_en) (taken from the earlier project notes)

### Inferences
- The calculation memory should state: family chosen, that it is not a Mozambican legal requirement, and that an engineer must sign.

### Gaps
- No post-2024 Mozambican structural code or INNOQ adoption of Eurocodes found in one search. This is not proof that none exists.

## RSA: combinations and gravity actions (primary text read)

### Takeaway
RSA gives gamma = 1.5 (1.0 favourable permanent), a separate seismic combination, and explicit imposed loads for roofs, floors, balconies, stairs and parapets.

### Cited Findings
All from the official text of [DL 235/83](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672) unless noted.
- Art. 9.3: gamma_g = 1.5 unfavourable, 1.0 otherwise; gamma_q = 1.5. Favourable variable actions are left out.
- Art. 9 worked commentary, for a use of type 35.1.1 c): psi0Q = 0.7, psi2Q = 0.4, psi0W = 0.6; `Sd = 1.5G + 1.5(Q + 0.6W)`; `Sd = 1.5G + 1.5(W + 0.7Q)`; `Sd = G + 1.5E + 0.4Q`; accidental `Sd = G + Fa + 0.4Q`. The general formulas in 9.2 are images and were not read.
- Art. 12: SLS uses gamma = 1; rare, frequent and quasi-permanent combinations.
- Art. 14: steel 77, plain concrete 24, reinforced concrete 25 kN/m³.
- Art. 15: movable partitions on slabs that spread load = 40 % of the weight of a 1 m wall strip of full height, per m² (dwellings).
- Art. 34.2: ordinary (sloped) roofs 0.3 kN/m² plus a separate 1.0 kN point load for secondary members; non-accessible terraces 1.0; accessible terraces 2.0 kN/m². Art. 34.3: reduced values generally zero.
- Art. 35.1.1 a): dwellings 2.0 kN/m² in general; 1.5 kN/m² where the layout is fixed and rooms are up to about 20 m². Art. 35.1.2 d): private car garage 4.0 kN/m².
- Art. 36: balconies 5.0 kN/m² on a 1 m strip next to the parapet, elsewhere the adjoining room value.
- Art. 37.1: stairs and access areas at least 3.0 kN/m² (private), 5.0 (public); exception for halls and corridors inside dwellings.
- Art. 39: horizontal load at the top of guards/parapets 0.5 kN/m (private), 1.0 (public).
- Art. 24.3: wind psi0 = 0.4 (0.6 for some non-dwelling uses with imposed load leading), psi1 = 0.2, psi2 = 0.
- Art. 29.3: reduced values of the seismic action are zero.

### Inferences
- For dwellings the wind psi0 is 0.4 (art. 24.3), not the 0.6 of the art. 9 example.

### Gaps
- Quadro III (psi values for dwelling floors) is an image in the official PDF, which has no text layer. Unverified recollection: psi0/psi1/psi2 = 0.4/0.3/0.2. Do not hard-code without reading the page image.

## RSA wind, and Mozambican wind zones

### Takeaway
The RSA pressure profile can be coded directly from art. 24 expressions; Mozambique's cyclone zones (Diploma 122/2021) are much more severe and should override it where relevant.

### Cited Findings
- Art. 20: two zones, A (general) and B (5 km coastal strip, altitude above 600 m, islands); zone B pressure = 1.2 x zone A (art. 24.1). Art. 21: terrain type I (urban with medium/large buildings), type II (all others) - [DL 235/83](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672)
- Art. 24: `w = 0.613 v²` (N/m², m/s); gust speed type I `v = 18(h/10)^0.28 + 14`, type II `v = 25(h/10)^0.20 + 14`; constant below 15 m (type I) and 10 m (type II) - [same](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672)
- Art. 22.3 and 24.2: factor 1.3 on pressure only for structures equally exposed in any direction with proportional resistance - [same](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672)
- Internal pressure coefficients quoted from RSA: +0.2 or -0.3 depending on facade permeability; 0.75 x external value for a dominant opening - [Évora thesis](http://rdpc.uevora.pt/bitstream/10174/15463/1/TESE%20-%20Luisa%20Brady.pdf)
- Diploma Ministerial 122/2021 (schools): wind zone I 43-57 m/s, II 31-43, III 19-31, IV < 19 m/s - [FAOLEX](https://faolex.fao.org/docs/pdf/moz206228.pdf) (earlier project notes)

### Inferences
- At h <= 10 m: type I w = 0.715 kN/m², type II w = 0.932 kN/m² (computed from art. 24). Zone B: x1.2.
- The engine's `1.3` in the wind force acts as an overall force coefficient; it is not the art. 24.2 factor and should be named as an assumption.
- 0.613 x 57² = 1.99 kPa, which is where the engine's zone I default comes from.

### Gaps
- External pressure and shape coefficients of RSA Annex I are figures/tables I did not read.
- No mapping of Mozambican districts to zones was obtained (maps are images).

## RSA seismic action and Mozambique hazard

### Takeaway
The RSA static method is simple enough for the engine (beta = beta0 alpha / eta, limits 0.04 alpha to 0.16 alpha), but there is no official mapping from Mozambican zones to alpha; it has to be a declared engineering choice.

### Cited Findings
RSA, [DL 235/83](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672):
- Art. 29: soil type I (rock, stiff cohesive), II (very stiff to medium cohesive, compact granular), III (soft cohesive, loose granular).
- Art. 30.4 conditions for the static method: no disproportionate mass/stiffness in plan, no large changes in height, orthogonal and not too flexible frame, rigid floor diaphragms. Art. 30.5: otherwise, with some ductility, forces = 0.22 alpha x load.
- Art. 30.6: global instability may be ignored if first-order inter-storey drift < 1.5 % of storey height.
- Art. 31.2: `beta = beta0 * alpha / eta`, not less than 0.04 alpha, need not exceed 0.16 alpha with some ductility. `f = 12/n` (frames), `16/n` (frame-wall), `6b/h` (walls).
- Art. 32.2: forces at floor levels (roughly triangular, maximum at top), applied with eccentricities; for symmetric regular structures, multiply effects by `1 + 0.6x/a`.

Secondary sources:
- alpha: zone A 1.0, B 0.7, C 0.5, D 0.3; beta0: type I 0.17√f (0.40 for f >= 5.6 Hz), type II 0.20√f (0.40 for f >= 4.0), type III 0.23√f (0.32 for f >= 2.0) - [IST dissertation](https://fenix.tecnico.ulisboa.pt/downloadFile/563345090418549/dissertacao_ricardo_VF.pdf)
- REBAP art. 33 behaviour coefficient eta: frames 2.5 (normal ductility) / 3.5 (improved); frame-wall 2.0/2.5; walls 1.5/2.0 - [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)

Mozambique:
- Diploma 122/2021: zone I (MM VIII) 0.163-0.244 g, II (MM VII) 0.040-0.163 g, III (MM VI) <= 0.040 g - [FAOLEX](https://faolex.fao.org/docs/pdf/moz206228.pdf)
- A 2010 paper (Samboco, National Directorate of Geology) records the M7.5 Machaze earthquake of 23 February 2006; its 475-year map tops out near 0.12 g while its abstract mentions more than 250 gal in the northern rift (internal inconsistency) - [SBGf paper](https://sbgf.org.br/mysbgf/eventos/expanded_abstracts/IV_SimBGf/SISMICIDADE%20DE%20MO%c3%87AMBIQUE.pdf)
- GEM country profile hazard/risk products are CC BY-NC-SA 4.0; commercial use needs a licence - [GEM profile](https://downloads.openquake.org/countryprofiles/v2023.0.0/Africa/mozambique.pdf)

### Inferences
- For n = 1 or 2 storeys f = 12 or 6 Hz, so beta0 = 0.40 (types I, II) or 0.32 (III). Frames with eta = 2.5: beta = 0.16 alpha (I, II), 0.128 alpha (III). For n = 3, f = 4 Hz: still 0.40 (II), 0.34 (I = 0.17*2), 0.32 (III).
- The engine's 0.16/0.11/0.05 is numerically 0.16 x alpha for alpha = 1.0/0.7/0.3.
- Seismic weight per RSA is G + psi2 Q (art. 30.2/31.1); the engine uses full service load, which is conservative.

### Gaps
- Quadro I and II were not read from the official page images (values are from a secondary source).
- The formula for F_ki (art. 32.2) is an image; not verified. The common triangular form is F_i = beta h_i G_i (ΣG / ΣG h).
- No district-level PGA table for Mozambique. A 2025 UEM monograph on seismicity exists ([link](http://monografias.uem.mz/bitstream/123456789/5126/1/2025%20-%20Ferreira,%20Erik%20Leonel%20da%20Costa.pdf)) but could not be fetched.

## REBAP rules for materials, shear, punching, buckling, cracking, detailing

### Takeaway
Most numbers the engine needs are in arts. 13-25 and 52-123; tables XI-XV are images and stay unverified.

### Cited Findings
All from [REBAP (unofficial copy)](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf), read through an extraction tool; verify figures against the Diário da República before release.
- B25: fcd = 13.3, fctd = 1.07, fctm = 2.2 MPa, Ec28 = 29 GPa; B20 10.7/0.93; B30 16.7/1.20. Es = 200 GPa, gamma_s = 1.15.
- Art. 52: concrete strain 3.5‰ (2‰ pure compression), steel 10‰. Biaxial: `(Mx/MRxo)^a + (My/MRyo)^a <= 1`, a = 1.2 for rectangular sections with equal steel on 4 faces, 1.0 conservative.
- Art. 53: `VRd = Vcd + Vwd`, `Vcd = tau1 bw d`, tau1 = 0.6 fctd; slabs without stirrups x 0.6(1.6-d) >= 0.6; `Vwd = 0.9 d (Asw/s) fsyd (1+cot a) sin a`; max `tau2 bw d`, tau2 = 0.3 fcd; in compression Vcd x (1 + MSd/Mo) <= 2.
- Art. 54: punching `VRd = eta tau1 d u`, eta = 1.6-d >= 1, u at d/2.
- Art. 61: biaxial buckling `M'x/MRxo + M'y/MRyo <= 1`, M' = MSd + NSd(ea + e2 + ec). Buckling check waived if lambda <= 35 (sway) or <= 50 - 15 Mb/Ma (non-sway), or large eccentricity M/N >= 3.5h (lambda <= 70).
- Art. 62: non-sway design moment = max(0.6 Ma + 0.4 Mb; 0.4 Ma).
- Art. 63: ea = l0/300 >= 2 cm; e2 = (1/r) l0²/10; creep eccentricity may be ignored if M/N >= 2h and lambda <= 70; creep coefficient 2.5.
- Art. 64: lambda <= 140.
- Art. 70: wk = 1.7 wm = 1.7 srm esm; deemed satisfied for beams/slabs in mild or moderate environment if spacing rules of arts. 91 and 105 are met (70.3).
- Art. 72: deflection span/400 under frequent combinations, 1.5 cm where partitions are affected.
- Art. 77: clear bar spacing >= largest diameter and >= 2 cm.
- Art. 78: cover 2.0/3.0/4.0 cm by aggressiveness (< B30, non-laminar); -0.5 cm slabs; never < 1.5 cm or < diameter.
- Art. 80-81: fbd = 2.25 fctd (high bond); lb = (Ø/4)(fsyd/fbd); lb,net = a1 lb As,req/As,prov, a1 = 0.7 curved in tension; >= 10Ø, 100 mm, 0.3 lb (tension), 0.6 lb (compression).
- Art. 84: tension lap = a2 lb,net >= 15Ø and 20 cm (a2 from Table XII, not read); compression lap = lb. High-bond bars < 16 mm may all lap at one section; >= 16 mm half.
- Art. 89: li/h <= 20 eta, li = alpha l; alpha 0.8 end span, 0.6 interior (similar spans); eta = 1.4/1.0/0.8 for A235/A400/A500.
- Art. 90: beam tension steel >= 0.25/0.15/0.12 % of bt d (A235/A400/A500); max 4 %.
- Art. 92-94: moment-curve shift al = d (vertical stirrups); at least 1/4 of span steel reaches supports; stirrup rho_w >= 0.16/0.10/0.08 %; spacing 0.9d (max 30) if V <= tau2 bw d/6, 0.5d (max 25) up to 2/3 tau2 bw d, 0.3d (max 20) above.
- Art. 102: slab minimum 5 (non-accessible roof), 7, 10, 12, 15 cm (on columns); li/h <= 30 eta.
- Art. 105-109: main bar spacing <= 1.5h and 35 cm; at least 1/2 of span steel to supports; distribution 20 %; free edges need 2 bars plus transverse steel.
- Art. 120-122: column >= 20 cm; rho 0.6 % (A400/A500) or 0.8 % (A235) to 8 %; bars >= 10 mm (12 for A235), spacing <= 30 cm; ties <= min(12Ø, least side, 30 cm).
- Arts. 143-145 (improved ductility only): beam bw >= 20 cm and >= h/4, l/h >= 4; column >= 30 cm, NSd <= 0.6 fcd Ac, lambda <= 70, rho <= 6 %, ties Ø8 at 10 cm at ends; joint ties <= 10 cm.

### Inferences
- Use normal ductility (eta = 2.5) for houses with 20-25 cm columns; eta = 3.5 is only legitimate if arts. 143-145 are all met, which needs 30 cm columns.

### Gaps
- Quadros XI (fbd), XII (lap a2), XIII/XV (alpha), XIV (bar spacing), XVII and Anexo I (creep) not read. Arts. 74-76.2 and the art. 89.3 / 102.2 b) partition formulas not legible.

## Continuous beams, frames and two-way continuous slabs

### Takeaway
Use a stiffness-method solver for beams/frames; use BS 8110 Table 3.14 (nine panel types) for two-way restrained slabs, labelled as a BS method.

### Cited Findings
- BS 8110-1:1997 Table 3.5 (continuous beams, F = total factored load per span): end span +0.09Fl, first interior support -0.11Fl, interior span +0.07Fl, interior support -0.08Fl; shears 0.45F end, 0.6F first interior, 0.55F interior. Conditions: Qk <= Gk, roughly uniform load, three or more spans, spans within 15 % - [BS 8110 copy](https://itigalgamuwa.lk/wp-content/uploads/2024/02/BS-8110-PART1-1997.pdf)
- Table 3.14, `M = coef x n x lx²` per unit width. Short-span coefficients for ly/lx = 1.0, 1.1, 1.2, 1.3, 1.4, 1.5, 1.75, 2.0, then long-span value (neg = at continuous edge, pos = midspan) - [same](https://itigalgamuwa.lk/wp-content/uploads/2024/02/BS-8110-PART1-1997.pdf):

| Panel | M | 1.0 | 1.1 | 1.2 | 1.3 | 1.4 | 1.5 | 1.75 | 2.0 | long |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 interior | neg | .031 | .037 | .042 | .046 | .050 | .053 | .059 | .063 | .032 |
| 1 interior | pos | .024 | .028 | .032 | .035 | .037 | .040 | .044 | .048 | .024 |
| 2 one short edge disc. | neg | .039 | .044 | .048 | .052 | .055 | .058 | .063 | .067 | .037 |
| 2 | pos | .029 | .033 | .036 | .039 | .041 | .043 | .047 | .050 | .028 |
| 3 one long edge disc. | neg | .039 | .049 | .056 | .062 | .068 | .073 | .082 | .089 | .037 |
| 3 | pos | .030 | .036 | .042 | .047 | .051 | .055 | .062 | .067 | .028 |
| 4 two adjacent disc. | neg | .047 | .056 | .063 | .069 | .074 | .078 | .087 | .093 | .045 |
| 4 | pos | .036 | .042 | .047 | .051 | .055 | .059 | .065 | .070 | .034 |
| 5 two short disc. | neg | .046 | .050 | .054 | .057 | .060 | .062 | .067 | .070 | - |
| 5 | pos | .034 | .038 | .040 | .043 | .045 | .047 | .050 | .053 | .034 |
| 6 two long disc. | neg | - | - | - | - | - | - | - | - | .045 |
| 6 | pos | .034 | .046 | .056 | .065 | .072 | .078 | .091 | .100 | .034 |
| 7 three disc., one long cont. | neg | .057 | .065 | .071 | .076 | .081 | .084 | .092 | .098 | - |
| 7 | pos | .043 | .048 | .053 | .057 | .060 | .063 | .069 | .074 | .044 |
| 8 three disc., one short cont. | neg | - | - | - | - | - | - | - | - | .058 |
| 8 | pos | .042 | .054 | .063 | .071 | .078 | .084 | .096 | .105 | .044 |
| 9 four disc. | pos | .055 | .065 | .074 | .081 | .087 | .092 | .103 | .111 | .056 |

- Table 3.13 (simply supported, corners free to lift), ly/lx 1.0..2.0: asx .062 .074 .084 .093 .099 .104 .113 .118; asy .062 .061 .059 .055 .051 .046 .037 .029 - [same](https://itigalgamuwa.lk/wp-content/uploads/2024/02/BS-8110-PART1-1997.pdf)
- Torsion steel (3.5.3.5): at corners with both edges discontinuous, top and bottom mesh, each layer 3/4 of max midspan steel, extending lx/5; half that with one edge continuous; none with both continuous - [same](https://itigalgamuwa.lk/wp-content/uploads/2024/02/BS-8110-PART1-1997.pdf)
- Table 3.15 shear coefficients also available on the same page.

### Inferences
- The coefficients are dimensionless elastic/yield-line values; used with RSA loads they are a method choice, not a REBAP rule. State it in the memory.
- Continuous beams: direct stiffness (2 DOF per node) with alternate-span loading (each span loaded/unloaded, permanent at 1.5 or 1.0) is more general than Table 3.5 and small to write in Rust.

### Gaps
- Marcus/Bares tables were not read.

## Eurocode, ACI/ASCE, NBR, SANS differences

### Takeaway
Eurocode detailing is well enough sourced to implement; ACI, NBR and SANS are only partly sourced and should stay disabled until their texts are read.

### Cited Findings
Eurocode 2 (1st generation):
- Beam As,min = max(0.26 fctm/fyk bt d; 0.0013 bt d), As,max = 0.04 Ac; column As,min = max(0.10 NEd/fyd; 0.002 Ac), max 0.04 Ac; links >= max(6 mm; Ø/4) at <= min(20Ø; least side; 400 mm), x0.6 near beams/slabs - [EC2 worked example](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf)
- Slenderness limit `lim = 20 A B C / sqrt(n)`, defaults A 0.7, B 1.1, C 0.7; imperfection theta0 = 1/200; e0 = max(0.6 e02 + 0.4 e01; 0.4 e02) - [same](https://law.resource.org/pub/eu/eurocode/guidance/1110_WS_EC2.pdf)
- fbd = 2.25 eta1 eta2 fctd (eta1 = 0.7 poor bond); lb,rqd = (Ø/4)(sigma_sd/fbd); lb,min = max(0.3 lb; 10Ø; 100 mm) in tension; l0 = a1 a2 a3 a5 a6 lb,rqd >= max(0.3 a6 lb; 15Ø; 200 mm), a6 = sqrt(rho_l/25) within 1.0-1.5. C25/30 B500 good bond: anchorage 41Ø, lap 61Ø (conservative) - [eurocodeapplied](https://cdn.eurocodeapplied.com/design/en1992/anchorage-and-lap-length-table)

ACI 318 / ASCE 7:
- Column steel 1-8 %, >= 4 bars (square); ties <= min(16 db; 48 dtie; least side); phi: flexure 0.90, shear 0.75, tied column 0.65; Pu,max = phi 0.80[0.85f'c(Ag-As)+fy As]; combinations 1.4D; 1.2D+1.6L+0.5Lr; 1.2D+1.6Lr+(L or 0.5W); 1.2D+1.0W+L+0.5Lr; 1.2D+1.0E+L+0.2S; 0.9D+1.0W; 0.9D+1.0E - [Univ. Michigan notes](https://structures.tcaup.umich.edu/lectures/2024/Lec20/20_324w24_ConcreteColumns_Notes.pdf)
- ACI 318-19 slab As,min = 0.0018 Ag; new size-effect factor in shear (expression not read) - [ICC overview](https://www.iccsafe.org/wp-content/uploads/An-Overview-of-Changes-from-ACI-318-14-to-ACI-318-19.pdf)

NBR:
- Column >= 19 cm (14-18 cm allowed with gamma_n; 1.20 at 15 cm), area >= 360 cm²; solid slab minimum 7 cm roof, 8 cm floor, 10 cm cantilever; rho_min 0.150 % for fck 20-30 (CA-50); class II cover 2.5 slabs, 3.0 beams/columns; residential imposed load 1.5 kN/m² (NBR 6120 as used there) - [UFU thesis](https://repositorio.ufu.br/bitstream/123456789/29585/1/ProjetoEstruturalEdificacao.pdf) (cites an edition that may predate 6118:2023 and the current 6120)

SANS 10160:
- STR 1.2Gk + 1.6Qk,1 + Σ psi 1.6Qk,i; STR-P 1.35Gk + 1.0Qk - [paper on core.ac.uk](https://core.ac.uk/download/245881313.pdf)

### Inferences
- Keep the engine's "one family per project" rule; do not offer ACI/NBR/SANS profiles with these partial sets.

### Gaps
- ACI 318-25 / ASCE 7-22 text, NBR 6123/8681/6122, SANS 10100-1 and 10160-3/-4 values were not read. EC8 and second-generation Eurocodes not researched.

## Soil bearing, footings, foundation beams, lintels, parapets, water tank, roof

### Takeaway
Bearing pressure must come from investigation; offer presumed values only as flagged defaults and an EC7 Annex D calculator when parameters exist. The minor elements can be designed with statics plus RSA loads.

### Cited Findings
- BS 8004 presumed values (preliminary, settlement ignored), kPa: dense gravel > 600; medium gravel 200-600; loose gravel < 200; compact sand > 300; medium sand 100-300; loose sand < 100; hard clay 300-600; stiff 150-300; firm 75-150; soft < 75; fill/peat not applicable. Safety factor 2.5-3 on ultimate - [UWE GeoCalc](https://environment.uwe.ac.uk/geocal/foundations/founbear.htm)
- EC7 Annex D factors: Nq = e^(pi tan phi) tan²(45+phi/2); Nc = (Nq-1) cot phi; Ngamma = 2(Nq-1) tan phi; sq = 1+(B'/L') sin phi; sgamma = 1-0.3B'/L'; sc = (sq Nq-1)/(Nq-1); q = c Nc sc + q' Nq sq + 0.5 gamma B' Ngamma sgamma (with inclination and base factors) - [Dlubal KB 001910](https://www.dlubal.com/en/support-and-learning/support/knowledge-base/001910)
- Parapet thrust 0.5 kN/m (art. 39); roof loads art. 34; stairs art. 37 - [DL 235/83](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672)
- Lintel and ring-beam practice from guides (Malawi): lintel bearing >= 200 mm; ring beam about 150 mm high with 4Ø12 and Ø6 at 150 mm - [Malawi Safer House Guidelines](https://s3.eu-west-1.amazonaws.com/sheltercluster.org/public/docs/mlhud-malawi_safer-house-construction-guidelines-unlocked.pdf) (earlier project notes)

### Inferences
- Footing: check service pressure with N + M (e = M/N, B' = B - 2e), then ULS flexure, one-way shear with slab factor, punching, anchorage of starters, sliding.
- Foundation beam: wall load + self weight + a tie axial force; the tie value (EC8-5 style) was not read.
- Lintel: simply supported, masonry load by a 45/60 degree triangle plus any slab/roof reaction; min bearing 20 cm.
- Parapet: cantilever, M = 0.5 x h (kNm/m) characteristic, plus wind; anchor into the slab.
- Water tank: 1 m³ of water = 9.81 kN; a 1000 L tank on a slab is a concentrated load of about 10 kN plus support; treat as permanent, check punching/local bending, add its mass to the seismic weight.
- Roof: wind uplift on light sheeting usually exceeds self weight; check ties and ring beam with 1.0G + 1.5W.
- The engine's presumed `areia_solta = 50`, `areia_media = 100` are at or below the BS 8004 ranges (safe side).

### Gaps
- No Mozambican bearing-pressure data or SPT correlation was verified. Red coastal sands may be collapsible (see earlier notes): require investigation.

## Calculation memory and structural drawing set

### Takeaway
Portaria 255/2023 gives a usable checklist (Portuguese rule, not Mozambican).

### Cited Findings
- Art. 19 n.4 of its Annex I, structural execution project: memória justifying foundation type and structural system; calculations enough to define every element and justify solutions; plans and sections locating and dimensioning beams, columns, slabs with thickness, walls, slab openings, sections of all elements, top levels, penetrations for pipes/ducts, column start/end levels, construction joints, connections to infill walls, ground slabs with thickness, strength and joints; details of all elements at 1:50, 1:20, 1:10 or larger; plus quantities and cost estimate (art. 7) - [Portaria 255/2023](https://files.diariodarepublica.pt/1s/2023/08/15200/0001800108.pdf)

### Inferences
- Memory contents: project and site data; code family and status; materials, cover, exposure; soil assumption and its source; actions with article numbers; combinations; model and hypotheses; per element input, formula, numeric substitution, result, utilisation ratio, pass/fail; quantities; list of what was not verified; signature block.
- Drawing set: foundation plan with column setting-out and axes; footing and foundation-beam details; column schedule with starters and splices; floor/roof formwork plans; slab bottom and top reinforcement plans; beam elevations with bar lengths, hooks and stirrup zones; stair; lintels/ring beam/parapet/tank details; bar bending schedule; notes (B class, steel, cover, lap and anchorage table).

### Gaps
- Stair detail: the engine writes a stair into the bar schedule, but in the part of `armaduras.rs::pormenores` I read there is no stair drawing (beams, columns, footings only). The user asked for it.
- No Mozambican list of required structural drawings was found (Decreto 2/2004 text not obtained).

## Open-source code worth reusing

### Takeaway
The best Rust candidates under permissive licences are aich-fea and fe-engine, both very young; writing a small frame solver on faer or nalgebra and validating it against them or PyNite is the lower-risk path.

### Cited Findings
| Project | Language | Licence as stated | Notes |
|---|---|---|---|
| [aich-fea](https://github.com/aich-live/aich-fea) | Rust | MIT OR Apache-2.0 | 3D frames and shells; linear, P-delta, modal, buckling, spectrum; 45 Rust tests, compared with PyNiteFEA; 42 commits, 0 stars |
| [fe-engine](https://github.com/krank56/fe-engine) | Rust | MIT | 3D beam and 2D frame, sparse Cholesky; 31 commits, 3 stars; self-reported "stable" |
| [finite_element_method](https://lib.rs/crates/finite_element_method) | Rust | MIT OR Apache-2.0 | truss/beam/plate; says it is educational and incomplete; 0.9.12, Jan 2026 |
| [stabileo](https://github.com/lambdaclass/stabileo) | Rust/WASM | AGPL-3.0 | 2D/3D frames, strong validation (NAFEMS, Code_Aster); plates/shells listed as in development. AGPL would force the engine's source to be released, including for network use |
| [faer](https://github.com/sarah-quinones/faer-rs) | Rust | MIT | linear algebra (GitHub is now a mirror of Codeberg) |
| [PyNite](https://github.com/JWock82/PyNite) | Python | MIT | 3D frames, P-delta, modal, combinations, plates; good test oracle |
| [concreteproperties](https://pypi.org/project/concreteproperties/) | Python | MIT | interaction and biaxial diagrams ([features](https://github.com/robbievanleeuwen/concrete-properties)); 0.8.0, Jul 2026; oracle for column tests |
| [structuralcodes](https://github.com/fib-international/structuralcodes) | Python | Apache-2.0 | fib library of code formulas |
| [xc](https://github.com/xcfem/xc) | C++ | GPL-3.0 | FEA with RC checks for EC2, ACI 318 |
| [interaction-diagram](https://github.com/onurkoc/interaction-diagram) | JavaScript | not checked | M-N for EC2/SIA rectangles |

### Inferences
- For the interaction surface, a fibre integration of a rectangle with discrete bars in Rust (parabola-rectangle, strain limits of REBAP art. 52) is a few hundred lines and needs no dependency.
- Read the LICENSE file of any crate before vendoring.

### Gaps
- No mature Rust RC design crate turned up. RustyFEM (github.com/gitterkorso/RustyFEM) could not be read (rate limit).

## Check values for unit tests

### Takeaway
These are hand/script calculations from the cited formulas (not published worked examples), units kN, m unless stated.

### Cited Findings
Formulas come from the sources cited above ([REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf), [RSA](https://diariodarepublica.pt/dr/detalhe/decreto-lei/235-1983-451672), [BS 8110](https://itigalgamuwa.lk/wp-content/uploads/2024/02/BS-8110-PART1-1997.pdf)); the numbers are my computation.

### Inferences
| Test | Input | Expected |
|---|---|---|
| Flexure REBAP B25/A400 (rect. block 0.85fcd) | M=40, b=0.20, d=0.36 | As = 3.45 cm² |
| Flexure EC2 C25/30 B500 | same | As = 2.71 cm² |
| Slab strip | M=10, b=1, d=0.09, B25/A400 | As = 3.39 cm²/m |
| Vcd art. 53 | bw=0.20, d=0.36 | 46.2 kN; tau2 bw d = 287.3; /6 = 47.9 |
| Stirrups 2Ø6 | V=60 kN, same beam | strength s = 463 mm; rho_min s = 283 mm; art. 94 governs: 180 mm |
| Stirrups 2Ø6 | V=100 kN | s = 119 mm |
| lb REBAP A400/B25 | Ø8/10/12/16/20 | 289 / 361 / 434 / 578 / 723 mm |
| lb,rqd EC2 B500/C25 | Ø12 | 483 mm (40.3Ø) |
| Wind RSA zone A, h<=10 | type II | v = 39.0 m/s, w = 0.932 kN/m²; type I 0.715; h=20 type II 1.119 |
| beta seismic | eta 2.5, soil II, n=2 | alpha 1.0/0.7/0.5/0.3 -> 0.160/0.112/0.080/0.048 |
| Seismic distribution (triangular form, unverified) | beta=.16, G=800 at 3 m, 600 at 6 m | F1 = 89.6, F2 = 134.4, sum 224 |
| Continuous beam 2 equal spans | w=20, L=4 | M_B = -40; M+ = 22.5; R_A = 30; R_B = 100 |
| Continuous beam 3 equal spans | w=20, L=4 | M_B = -32; end span M+ = 25.6; mid span 8.0; R = 32, 88 |
| Column art. 63 | 20x20, l0=3 m, N=320, B25 | lambda = 52.0; ea = 20 mm; eta = 0.665; e2 = 15.0 mm; As,min = 2.40 cm² |
| Biaxial art. 52 | Mx/MRx=0.4, My/MRy=0.48 | a=1.2: 0.747; linear: 0.88 |
| BS 3.14 square 4x4, n=10 | interior | -4.96 / +3.84 kNm/m |
| BS 3.14 square, two adjacent disc. | | -7.52 / +5.76 |
| BS 3.13 square simply supported | | 9.92 (Rankine-Grashof gives 10.0) |
| EC7 factors | phi=30 | Nq=18.40, Nc=30.14, Ngamma=20.09 |
| EC7 drained square | B=1.2, D=1, gamma=18, c=0, no H | q = 649 kPa |
| EC2 slenderness limit | defaults, n=0.2/0.4/0.88 | 24.1 / 17.0 / 11.5 |

### Gaps
- No third-party worked example was reproduced end to end; before release, cross-check columns with concreteproperties and frames with PyNite.
