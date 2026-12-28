# Stair rules and reinforced-concrete stair detailing (single-family / small residential)

## 1. Does the Mozambican REGEU (Diploma Legislativo n.º 1976, 1960) have article-numbered stair rules?

### Takeaway
**The Mozambican text was not retrieved, so no Mozambican article number or value can be stated.** The closest verified text is the Portuguese RGEU (DL 38382, consolidated; NOT Mozambican law).

### Cited Findings
Portuguese RGEU (NOT Mozambican), current consolidated version:
- Art. 46: minimum flight width in single-family houses 0.80 m ("A largura dos lanços das escadas nas moradias unifamiliares será, no mínimo, de 0,80m.") — [CM Viseu copy](https://www.cm-viseu.pt/fotos/editor2/rgeu.pdf); [CM Vagos copy](https://www.cm-vagos.pt/wire_paper/download/ate_process_legislation/4/T0JQI09FQyNMT0VBUEFFIzE=/MzgzODI=)
- Art. 46: collective housing up to 2 floors or 4 dwellings on the stair: flight >= 0.90 m, landing at dwelling doors >= 1.10 m. More than that: flight >= 1.10 m, landing >= 1.40 m. Flights between walls 1.10 m / 1.20 m respectively. Body over 30 m high: width 1.40 m, landing 1.50 m — [CM Vagos](https://www.cm-vagos.pt/wire_paper/download/ate_process_legislation/4/T0JQI09FQyNMT0VBUEFFIzE=/MzgzODI=)
- Art. 46: collective-housing steps: going (cobertor) >= 0.25 m, riser (espelho) <= 0.193 m. For 3-5 storey buildings without lift: going >= 0.280 m, riser <= 0.175 m; dimensions constant between consecutive floors — [CM Vagos](https://www.cm-vagos.pt/wire_paper/download/ate_process_legislation/4/T0JQI09FQyNMT0VBUEFFIzE=/MzgzODI=)
- Art. 46 was rewritten by DL 650/75 — [CM Vagos](https://www.cm-vagos.pt/wire_paper/download/ate_process_legislation/4/T0JQI09FQyNMT0VBUEFFIzE=/MzgzODI=)
- Art. 45: stairs must be safe, sufficiently wide, well lit, ventilated and comfortable — [Domínio copy](https://www.dominio-lda.com/21-xptd38382.htm)
- **Conflicting version:** the Domínio copy gives for Art. 46: flights >= 0.90 m in residential buildings up to 3 floors with <= 4 dwellings, 1.00 m otherwise; landings not narrower than flights; going >= 0.23 m (excluding nosing); riser 0.14-0.18 m — [Domínio copy](https://www.dominio-lda.com/21-xptd38382.htm); differs from [CM Viseu](https://www.cm-viseu.pt/fotos/editor2/rgeu.pdf) and [CM Vagos](https://www.cm-vagos.pt/wire_paper/download/ate_process_legislation/4/T0JQI09FQyNMT0VBUEFFIzE=/MzgzODI=)
- Art. 65 (room heights, not stair headroom): floor-to-floor >= 2.70 m, clear >= 2.40 m in housing (2.20 m in halls, corridors, bathrooms, stores) — [CM Viseu](https://www.cm-viseu.pt/fotos/editor2/rgeu.pdf)

Mozambican leads found but not readable:
- Maputo municipal "Postura sobre Construções e Edificações", BR III Série n.º 136, 12 July 2018 (site refused automated access; not read) — [link](https://cmmaputo.gov.mz/wp-content/uploads/2025/10/BR_136_III_SERIE_2018.pdf-_-POSTURA-MUNICIPAL-SOBRE-CONSTRUCOES-E-EDIFICACOES-1.pdf). Probably the most important document to obtain: it may carry stair rules for Maputo.

Angola (not read): a search result shows Angola's Decreto n.º 13/07 — [FAOLEX](https://faolex.fao.org/docs/pdf/ang121364.pdf) (fetch failed); an Angola "regulamento de edificações urbanas" (Decreto 01-04) at [Angonet](https://dw.angonet.org/wp-content/uploads/20040109_-_decreto_01-04_regulamento_edificacoes_urbanas.pdf) also failed. No Angolan values obtained.

### Inferences
- The Domínio version may be an older (pre-DL 650/75) wording; if so it would be closer to what a 1960 colonial-era regulation could have copied. Not verified; do not treat as Mozambican.
- Engine default suggestion (design choice, labelled as Portuguese reference): single-family: width >= 0.80 m (RGEU Art. 46); riser <= 0.18 m and going >= 0.25 m as a comfort default. The current RGEU step limits quoted above are stated for collective housing; no step limit specific to single-family houses was found.

### Gaps
- Mozambican REGEU stair articles: not found. User should obtain the BR copy or ask the municipality/Ordem dos Engenheiros.
- **Headroom on stairs (pé-direito livre na escada), guard height, baluster gaps, handrail height, max steps per flight, Blondel formula (2e+c):** no source retrieved. Do not attribute any article to them.

## 2. Structural requirements: REBAP, RSA, Eurocode 2

### Takeaway
A stair flight is designed as a one-way solid slab. REBAP (Arts. 78-108) and EC2 (4.4, 5.3.2.2, 8, 9.3) give implementable numbers; the key kink rule is REBAP Art. 99 (deviation forces). The RSA imposed load for private stairs is reported as 3.0 kN/m2 in secondary sources; the RSA article text itself was not read.

### Cited Findings
Loads and combinations:
- RSA = DL 235/83 (31 May 1983); REBAP = DL 349-C/83 (30 July 1983) — [FEUP CLME paper 6694](https://paginas.fe.up.pt/clme/2017/Proceedings/data/papers/6694.pdf)
- RSA-based: private-use floors 2.0 kN/m2; stairs in private locations 3.0 kN/m2 (no article number given) — [ISEP internship report, 2020](https://recipp.ipp.pt/bitstreams/5c056e33-311e-47ea-ad64-f0d985ef7058/download)
- IST-style exercise: stair imposed load 3.00 kN/m2, finishes 1.5 kN/m2, waist 0.20 m, riser 0.17 m, angle 29.5 deg; landing self-weight 5.0, flight about 7.9 kN/m2; psd = 14.3 (landing) and 18.6 (flight) kN/m2, i.e. factor 1.5 on G and Q — [BAEP II notes, lajes.pdf](https://engucm.wordpress.com/wp-content/uploads/2016/03/lajes.pdf)
- A Tavira IST thesis uses 3 kN/m2 for stairs in its calculation, although another table in it says 2.0 (internal inconsistency) — [IST thesis](https://fenix.tecnico.ulisboa.pt/downloadFile/563345090417127/Dissertacao-Albino%20Silva.pdf)
- A garbled preview of a Mozambican gazette printing RSA Arts. 34-36 exists (apparently I Série, 2007); values could not be read — [Studocu preview](https://www.studocu.com/row/document/universidade-politecnica/mecanica/rsa-artigo-35-e-36-leis-mocambicanas/104187157). Art. 35 appears to be the floor-imposed-load article.

Design span:
- REBAP Art. 87 (applied to slabs by Art. 101): simply supported = min(clear span + 1/3 of each support width ; clear span + d). Encastré = min(distance between support axes ; clear span + d). Continuous = between support axes. Isolated cantilever = free length + d/2 — [REBAP copy](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- EC2 5.3.2.2(1): leff = ln + a1 + a2, ai = min(h/2 ; t/2) (t = support width) — [EN 1992-1-1](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1992.1.1.2004.pdf)

Thickness:
- REBAP Art. 102: min thickness 7 cm for mainly distributed loads (5 cm non-accessible roofs; 10/12 cm concentrated loads; 15 cm slabs on columns); Art. 102.2a: li/h <= 30·eta, li = alpha·l; eta (Art. 89) = 1.4 A235, 1.0 A400, 0.8 A500 — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)

Cover:
- REBAP Art. 78: base 2.0 / 3.0 / 4.0 cm (mild / moderate / very aggressive); minus 0.5 cm for slab-type elements; minus 0.5 cm for B30-B40; minus 1.0 cm above B40; never below 1.5 cm — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- EC2 4.4.1: cnom = cmin + delta_cdev; delta_cdev recommended 10 mm; cmin = max(cmin,b ; cmin,dur(+/- adjustments) ; 10 mm); XC1, class S4: cmin,dur = 15 mm; cmin,b = bar diameter. So interior stair with bars <= 15 mm: cnom = 25 mm — [EN 1992-1-1](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1992.1.1.2004.pdf)

Reinforcement:
- REBAP Arts. 104 + 90: minimum tension ratio 0.25% (A235), 0.15% (A400), 0.12% (A500); max 4% — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- REBAP Art. 105: main bar spacing <= 1.5h and <= 35 cm (also linked to beam limits of Art. 91) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- REBAP Art. 108: distribution bars spacing <= 35 cm; area >= 20% of main steel; continuous supports need top steel extending >= span/4 — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- REBAP Art. 106: at least half the maximum span steel goes to the supports; shift al = 1.5d without shear steel — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- EC2 9.2.1.1: As,min = 0.26·(fctm/fyk)·bt·d >= 0.0013·bt·d; 9.3.1.1(2) secondary >= 20% of main; 9.3.1.1(3) smax main = 3h <= 400 mm, secondary 3.5h <= 450 mm (near max moment/point loads: 2h <= 250 and 3h <= 400) — [EN 1992-1-1](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1992.1.1.2004.pdf) (recommended values; National Annexes may differ)
- EC2 9.3.1.2: half of the span steel continues to a simple support; with partial fixity, top steel >= 25% of the adjacent span max moment (15% at end support), extending >= 0.2·span from the support face — [EN 1992-1-1](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1992.1.1.2004.pdf)
- Portuguese practice note: main spacing generally <= 25 cm; bar chairs 0.50 m (phi <= 12) or 0.70 m — [lajes.pdf](https://engucm.wordpress.com/wp-content/uploads/2016/03/lajes.pdf)

Anchorage and laps:
- REBAP Arts. 80-81: fbd = 0.3·fcd (normal bond bars) or 2.25·fctd (high bond); lb = (phi/4)(fsyd/fbd); lb,net = alpha1·lb·As,cal/As,ef; alpha1 = 0.7 curved in tension, else 1.0; min 10 phi, 100 mm, 0.3 lb (tension) / 0.6 lb (compression) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- REBAP Art. 84: lap = alpha2·lb,net >= 15 phi and 20 cm (alpha2 table not obtained) — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)
- EC2 8.4: fbd = 2.25·eta1·eta2·fctd (eta1 = 1.0 good, 0.7 otherwise; eta2 = 1.0 up to phi 32); lb,rqd = (phi/4)(sigma_sd/fbd) (formula from standard knowledge, not in extraction); lbd = alpha1..alpha5·lb,rqd; lb,min(tension) = max(0.3 lb,rqd ; 10 phi ; 100 mm) — [EN 1992-1-1](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1992.1.1.2004.pdf)
- EC2 Table 8.1N mandrel: 4 phi (phi <= 16), 7 phi (phi > 16) — [EN 1992-1-1](https://www.phd.eng.br/wp-content/uploads/2015/12/en.1992.1.1.2004.pdf)

Kink flight/landing:
- REBAP Art. 99 ("Armadura para absorção de forças de desvio"): outward deviation forces where internal tension/compression changes direction (typically re-entrant corners in tension, salient corners in compression) must be resisted by reinforcement; in the tension case this may be done by crossing the main tension bars in the change-of-direction zone and extending them past it — [REBAP](https://detrolhaaengenheiro.wordpress.com/wp-content/uploads/2007/09/rebap.pdf)

Self-weight (implementation warning):
- The Portuguese exercise's 7.9 kN/m2 for a 0.20 m waist, 0.17 m riser, 29.5 deg flight matches g = 25·t/cos(theta) + 25·R/2 (per plan m2) — [lajes.pdf](https://engucm.wordpress.com/wp-content/uploads/2016/03/lajes.pdf)
- A popular web example (Structville) MULTIPLIES the waist weight by cos(theta) (5.0 to 4.12 kN/m2). This is geometrically wrong for load per plan area and unconservative; do not copy it — [Structville](https://structville.com/2016/08/design-of-reinforced-concrete-staircase-according-to-eurocode-2.html)

### Inferences (for the engine)
- g_flight,plan = gamma_c·(t/cos(theta) + R/2) + finishes; g_landing = gamma_c·t + finishes; gamma_c = 25 kN/m3; theta = atan(R/G).
- Pd = 1.5G + 1.5Q (RSA/REBAP practice, per the exercise) or 1.35G + 1.5Q (EC2/EC0, as in Structville). Keep one code family per project, do not mix.
- 1 m strip, loads on horizontal projection, M = from piecewise-loaded simply supported span (flight + landings); add top steel at supports for partial fixity. Exercise results for scale: span 1.40+2.70+1.40 m, h 0.20 m, C20/25, A400: MEd 66 kNm/m, phi16//0.15, distribution phi8//0.20, support phi8//0.15, VRd,c about 102.8 > 45 kN/m ([lajes.pdf](https://engucm.wordpress.com/wp-content/uploads/2016/03/lajes.pdf)). Good regression test.
- Engine conservative defaults (design choices): h >= 0.12-0.15 m; s_main <= min(1.5h, 0.25 m); s_dist <= min(0.25-0.35 m); cover 2.5 cm interior (EC2), higher for external/coastal exposure (exposure class for Mozambican coast must be chosen by the engineer).
- Kink rule to draw: at the re-entrant (inside) corner on the tension face never bend one bar around the corner; use two bars that cross, each continued to the opposite face and anchored >= lb,net / lbd beyond the intersection.

### Gaps
- RSA article text for stair imposed load (believed to be Art. 35) not read; values are secondary. psi coefficients for stairs not retrieved.
- REBAP Quadro X (mandrels), Quadro XII (alpha2), and exact expression of Art. 102.2b were not legible.
- Legal status of RSA/REBAP/Eurocodes in Mozambique was not confirmed from an official text.
- EC2 is the 2004 first-generation text; the second generation (EN 1992-1-1:2023) was not checked.

## 3. What a Portuguese-language stair detail sheet (pormenor de escada) and calculation should contain

### Takeaway
No normative list was retrieved; the sources show a corte-tipo per flight, support anchorage details, and reinforcement identified by position with diameter//spacing. The list below is mostly professional inference.

### Cited Findings
- A Portuguese report shows: a stair corte-tipo, a ground-floor stair detail, support anchorage details, a table of reinforcement by reference (main and distribution bars bottom; top bars at two locations, notation like Ø12//0,125 and Ø8//0,15), and a note that the number of steps is indicative and must be checked against architecture — [ISEP report](https://recipp.ipp.pt/bitstreams/5c056e33-311e-47ea-ad64-f0d985ef7058/download)
- Stair slabs were excluded from the CYPECAD global model and calculated by hand in that project — [ISEP report](https://recipp.ipp.pt/bitstreams/5c056e33-311e-47ea-ad64-f0d985ef7058/download)
- Portaria 701-H/2008 (Portuguese project content rules) exists but its text could not be rendered — [DR](https://diariodarepublica.pt/dr/detalhe/portaria/701-h-2008-575341)

### Inferences (recommended sheet content; standard practice, not a cited norm)
- Plan of each flight and landing (planta) with step numbering, up-arrow ("sobe"), cut lines.
- Longitudinal section(s) (corte A-A), typically 1:20 or 1:25: riser x going ("n x e / m x c"), waist thickness h, total rise and run, levels (cotas), landing thickness, supports (beam, wall, foundation of first flight).
- Cross-section of flight showing distribution bars and cover.
- Numbered bar marks (posições) with diameter, spacing, shape and lengths; anchorage lengths; lap lengths; crossed bars at the kink.
- Quadro de ferros (position, diameter, shape, number, unit length, total length, mass) and concrete volume/formwork area.
- Notes: concrete class, steel grade, cover, codes used (RSA/REBAP or EC2), loads assumed (finishes, sobrecarga), "confirmar dimensões em obra", bar chairs.
- Memória de cálculo: geometry and checks of step rule used (with its source/jurisdiction); materials and exposure; load breakdown G/Q; combination; static model and leff; MEd, VEd; As required, minimum, adopted; spacing checks; shear; deflection (li/h); anchorage; reactions passed to supporting beams/walls.

### Gaps
- No official or university standard describing mandatory contents/scales of a "pormenor de escada" was retrieved. IPL thesis and CYPE detail library were not accessible.
