# CYPECAD / CYPE 3D / StruBIM and ArchiCAD: what a small Rust engine can reproduce (public documentation only)

## CYPECAD: analysis and design pipeline

### Takeaway
CYPECAD is a linear 3D matrix-stiffness model (6 DOF per node, each floor reduced by a rigid diaphragm), with slabs discretised into bars, walls into thick-plate triangles, modal-spectral seismic, an optional P-Delta amplification (gamma-z type), and per-element design from envelopes and bar tables. Its public calculation manual (Spanish, about 627k characters) is the key reference; the software itself is proprietary and only the method description is public.

### Cited Findings
Source for most items: [CYPECAD calculation memory, ccadmc01.pdf](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf) (called "CM" below). The edition cites EH-91 and NCSE-94/02 among its codes, so it may not match the current release. Text was read through a fetch tool that summarises; formulas rendered as images were not readable. About 600k of 627k characters were sampled.

Structural model
- 3D analysis by matrix stiffness methods assembling columns, RC walls, beams and slabs; linear materials; static loads are first order, seismic is modal spectral. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf); [General features](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/)
- 6 DOF per node. Each floor is a rigid plane with 3 DOF (two translations, one rotation). Independent zones of one floor are separate diaphragms; an isolated column is its own zone. — [General features](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/)
- Since v2012.a, beams not touching a slab can be released from the diaphragm (6 DOF per end; designed for N, M, V, T). Walls take the diaphragm only if they touch a slab; if a wall touches a panel anywhere, the whole wall is tied unless the beam is divided. — [Rigid diaphragm](https://info.cype.com/en/product/rigid-diaphragm-at-floor-level-in-cypecad/)
- Columns are vertical bars with nodes at base and each floor; beams are bars on the web mid-plane at centroid height; rigid end offsets account for member size. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Gross concrete stiffness with adjustable coefficients for torsion and axial stiffness (fetch summary reports a default of 2; verify which quantity it applies to and in which direction). — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Inclined beams and bracing keep 6 DOF. Stairs are solved separately and their reactions applied to the main structure as loads (permanent and live cases). — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf); [General features](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/)
- Walls are supports on a series of closely spaced points with stiffness x100 for beams/slabs resting on them; support types fixed, pinned, sliding pinned. Columns on such walls can show negative reactions. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Edge fixity coefficients for beams and slab edges range 0 (pinned) to 1 (fixed). — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Slab discretisation
- Solid slabs: bar mesh of up to 25 cm, statically condensed, with shear deformation. Waffle slabs: mesh at one third of rib spacing, averaged solid/rib stiffness, torsional stiffness taken as twice flexural (verify). Joist and hollow-block slabs: bars about every 40 cm. Walls: 6-node triangular thick-plate elements. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Mats and foundation beams sit on a Winkler bed and belong to the global stiffness matrix. — [General features](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/)

Load cases and combinations
- Self weight (RC 2.5 t/m3) plus superimposed dead and per-floor live loads; special load cases can be added. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Combinations are generated automatically per limit state (concrete, foundations, soil stress, displacements, steel, timber, aluminium), split into non-seismic and seismic situations, using gamma-G, gamma-Q (leading and accompanying) and psi factors. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Portuguese sets listed: concrete REBAP with RSA combinations, or Eurocode 2 (PT) with Eurocode 0; wind RSA or EC1 (PT); seismic "RSA modal spectral" or EC8 (PT). — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Wind
- Generated in X and Y from the code: facade width per floor, height-pressure curve, shape factor, gust factor; applied at each floor's geometric centroid. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Seismic
- Static equivalent forces at floor mass centres, or modal response spectrum with lumped diagonal mass matrix and 3 dynamic DOF per floor; eigen solution, participation factors, CQC with 5 % damping. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Minimum torsional eccentricity (0.05 in the generic method). Code-specific sections give defaults such as 6 modes, 5 % accidental eccentricity and 30 % orthogonal combination. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Options: non-structural element effect, capacity design of columns and beams, base shear correction, user fundamental period, user spectrum; each mode is treated as a load case. — [General features](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/)

Second order (P-Delta)
- Optional and must be switched on. First-order results are amplified using a global stability index gamma-z computed from overturning and P-Delta moments, per wind/seismic direction; a user displacement multiplier applies (default 1.00; manual examples about 1.59 Brazilian practice, 2.00 CEB-FIP). Guidance: above about 1.2 stiffen the structure; below about 1.1 negligible. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- The program does not check storey drift or displacement limits automatically; the user reads the column distortion listing. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Beam design
- At least 14 check points per span, on moment envelopes with redistribution and minimum moments; supports redistribution typically up to about 15 % (25 % joist slabs); diagrams rounded at support faces. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Reinforcement chosen from editable bar tables; positive steel split into three groups with a minimum continuous share (a third or a quarter); if no table entry fits, phi25 is used and flagged. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Torsion: extra corner and face bars when existing ones are insufficient, torsion stirrups added to shear stirrups, strut check under combined V+T. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Crack width (CEB-FIP formula): k1=0.4 ribbed bars, k2=0.125 bending, k3=0.5; spacing capped at 15 phi; effective tension area over 1/4 of depth. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Column design
- Designed from the top floor down. Biaxial bending plus axial force; parabola-rectangle diagram (rectangular block for simple bending); bar-table layouts tried in increasing steel ratio, symmetric 2-face or 4-face, or with a percentage-difference option; includes accidental and buckling eccentricity. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Buckling factor alpha default 1 (lo = alpha x l); free height = storey height minus deepest beam or slab; for a column unrestrained over several storeys the largest alpha applies to the total length. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Walls: default compliance factor 90 %; informational message when length exceeds 5 x thickness. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Slabs, punching, shear
- Solid slabs: design moments from nodal envelopes by Wood's method (includes twisting moment), steel per metre, minimum geometric ratios top, bottom and total. Waffle: steel in ribs, solid zones over columns, shear checked every 0.75d. One-way joists: each joist in simple bending with minimum negative moments. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Punching checked on a perimeter at 0.5d, shear at 0.75d; vertical steel where stress exceeds the unreinforced limit, spacing not above 0.75d; "INSUF" plus red line when the limit is exceeded. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Flat-slab solid head: 1/6 of distance to nearest column, bounded to 2.5 to 5 times slab depth. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Deflection
- Double integration of curvatures with gross, transformed and cracked inertia; creep/shrinkage by time factor xi (0.5 at 2 weeks, 0.7 at 1 month, 1.2 at 6 months, 1.4 at 1 year, 2.0 at 5 years or more). Active deflection = alpha-g x f_G + alpha-q x f_Q; limits absolute or L/xxx. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Manual's rough multipliers on elastic deflection: solid slab about 2.0 active / 3.0 total; waffle about 1.75 / 2.5; default amplification 2.5. Joist and composite slabs use Branson at 15 points. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Code limits quoted: EC2 L/250 total and L/500 active. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

Foundations
- Footings: trapezoidal (planar) soil pressure, no tension, resultant inside the base; mean stress not above allowable, edge stress up to +25 %; Winkler p = K y for mats/beams; default compliance 90 %. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Flexure section at 0.15 of column width inside the face; shear section at one effective depth; rigid-footing assumption with a warning when cantilever/depth exceeds 2; top steel added if partial uplift. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Oblique compression at column: N multiplied by 1.15 interior, 1.4 edge, 1.5 corner. Minimum practical bar spacing 10 cm. Crack limit 0.3 mm. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Checks listed: overturning, soil stress, minimum depth and diameter, geometric and mechanical ratios, maximum ratio, spacing, anchorage, crack width. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Tie beams: pinned bars; axial force = a x N (a at least 0.05); compaction load 10 kN/m with pl2/12; grade beams width at least span/20 and depth at least span/12. Pile caps: 1 to 6 piles plus strut-and-tie tool; default pile spacing 1.00 m. Also anchor plates, corbels, plain concrete footings. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)

CYPE 3D
- Bar-structure program with linear and/or nonlinear (OpenSees engine) analysis, linear buckling giving critical load factors per combination (used to assign buckling coefficients), and element checks coloured pass/fail/warning with demand ratios and detailed ULS reports. — [CYPE 3D Analysis tab](https://info.cype.com/en/product/cype-3d-analysis/)

### Inferences
- Minimum engine core: (1) 3D frame element with rigid end offsets and torsion/axial modifiers; (2) rigid-diaphragm constraint per floor zone (master node, ux, uy, rz); (3) slab as grillage (about 25 cm) or plate elements with condensation; (4) load cases and combination generator driven by data tables (RSA/REBAP and EC0); (5) envelopes sampled at 14 or more points per span; (6) modal analysis on 3 DOF per floor with CQC; (7) gamma-z = 1 / (1 - M_PDelta / M_overturning) (standard definition, from general knowledge; the manual's formula image was not readable); (8) biaxial N-M-M fibre or parabola-rectangle section integrator, reused for columns and walls; (9) bar tables as editable data.
- Every check should carry a code-article reference and a demand/capacity ratio, mirroring CYPE's report style.
- CYPE's numbers mix codes (EH-91, ACI, NBR, EC2). For Mozambique the engine must take REBAP/RSA or Eurocode values from the codes themselves, not from these defaults.

### Gaps
- No formulas for Wood's method, punching resistance, CQC, gamma-z or lambda (creep) could be read (images or truncation). Take them from the codes or textbooks.
- The manual's R.E.B.A.P. implementation section exists in the table of contents but its values were not extracted; it is worth reading directly (offsets 300000-400000 region of the same PDF).
- No official CYPE description of the slab mesh condensation algorithm or solver was found.
- StruBIM: no specific documentation retrieved.

## Deliverables and checks a simpler engine typically lacks

### Takeaway
The gap is mainly breadth: automatic combinations, second order, modal seismic, punching/torsion/crack/deflection/fire checks, foundations with their linking beams, and a full set of reports with code references and construction drawings.

### Cited Findings
- Checks: ULS and SLS for beams (incl. torsion), column ULS via a column editor, punching in flat/waffle/mat slabs, shear/uplift/equilibrium in foundations, footings, pile caps, tie beams, baseplates, wall opening reinforcement, fire resistance. — [General features](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/)
- Reports: detailed ULS check reports citing code articles, wind justification, project data, combinations, foundations, envelopes, reinforcement, quantities, ratios, wind loads, seismic participation coefficients, second-order effects. — [General features](https://info.cype.com/en/product/cypecad-general-features-of-cypecad/)
- Report formats PDF, DOCX, TXT, HTML, RTF; drawing formats DWG, DXF, PDF. — [Documents and exporting](https://info.cype.com/en/product/cypecad-documents-and-exporting/)
- Drawings: column detailing, floor plans, frame (beam) drawings, setting-out, column schedule, loads to foundations, load plan, corbels, contour plots, wall elevations, stairs, 3D structures. — [Documents and exporting](https://info.cype.com/en/product/cypecad-documents-and-exporting/)
- IFC export is offered through BIMserver.center sharing (one file or one per floor). — [Documents and exporting](https://info.cype.com/en/product/cypecad-documents-and-exporting/)
- Warnings/errors documented: "INSUF" (shear/punching); "Ee" excessive slenderness; "Ce" steel ratio limit; "ARMADO MANUAL" (bars do not fit, or Brazilian code slenderness above 140); "Seccion insuficiente"; excessive stirrups; beam resultant outside width (equilibrium); soil stress exceeded list; pile tension at 10 % or more of max compression; short grade beam under 25 cm; overlapping shear sections near close supports; Spanish-code slenderness warning above 70; wide-wall message. — [CM](https://downloads2.cype.com/documentos_es/manuales/ccadmc01.pdf)
- Beams with failed checks are highlighted red with frame/span reference and a warnings table; "No errors" otherwise. — [Beam errors](https://info.cype.com/en/subject/cypecad-beam-errors/)

Validation data (academic, limited strength)
- Undergraduate paper, 3-level RC building, CYPECAD student 2023 vs spreadsheet + Ftool, longitudinal steel totals in cm2 (manual / CYPECAD): columns ground 135.45/129.8, 1st 130.73/130, 2nd 108.58/109.7; beams ground 95.9/78.4 (-18 %), 1st 68.55/69.3, 2nd 72.11/71.3; slabs within about 3 %. The beam table lacked a header (column order assumed). Brazilian codes assumed (not confirmed in the extract). — [UEMASUL](https://repositorio.uemasul.edu.br/bitstreams/b398c991-8907-418c-bb99-83bc45d26aee/download)
- A 2023 UFPB thesis compares Eberick, TQS and CYPECAD (column loads, beam diagrams, steel, slab deflections; inputs C30, 15 cm slab, 20x45 beams); its result tables were beyond the portion read. — [UFPB](https://repositorio.ufpb.br/jspui/bitstream/123456789/35887/1/Compara%c3%a7%c3%a3o%20de%20programas%20computacionais%20de%20c%c3%a1lculo%20estrutural%20para%20dimensionamento%20de%20estruturas%20de%20concreto%20armado%20reticuladas.pdf)
- Unread lead: thesis on column design in CYPECAD. — [listing](https://repositorioslatinoamericanos.uchile.cl/handle/2250/9156278?show=full)

### Inferences
- Priority list for a small engine: combinations; envelopes; column biaxial + slenderness; beam flexure/shear/torsion/crack/deflection with anchorage and bar curtailment; punching; footings + tie beams; drift and second-order report; column schedule, beam elevations, foundation plan, bar bending list, quantities.
- "Short column" (e.g. from stair landing beams or partial-height masonry) and "disproportion" (column/beam stiffness or size imbalance, plan irregularity) should be explicit model-checking rules in the Rust engine, defined from EC8/RSA criteria; they cannot be attributed to CYPE from what was found.
- Regression tests should rest on hand-solved textbook cases; the student comparisons are too weak to serve as acceptance references.

### Gaps
- No CYPE documentation found for a "short column" or "disproportion" warning.
- No Portuguese (REBAP) CYPECAD-vs-hand-calculation study was retrieved; no comparison of column axial loads or footing sizes with numbers.

## ArchiCAD: features worth replicating; GDL and libraries

### Takeaway
Replicate the single-model-many-views idea (stories, layers, derived sections/elevations, schedules, parametric objects, IFC). GDL is publicly documented but copyrighted by Graphisoft, and the EULA restricts using Archicad content outside Archicad, so use openly licensed assets instead.

### Cited Findings
- Section, Elevation and Interior Elevation views have a vertical range covering whole or partial stories, with optional story level lines. — [Archicad 30 Help](https://help.graphisoft.com/AC/30/INT/Topics/050_ViewsVB/050_ViewsVB-8.html)
- Libraries are folders of editable parametric objects (GDL) used by Door, Window, Stair, Railing, Curtain Wall and Object tools; parts use .gsm; an Embedded Library stores project-specific items inside the project. — [Archicad Basic Concepts - Libraries](https://support.graphisoft.com/hc/en-us/articles/52110708202257-Archicad-Basic-Concepts-Libraries)
- A library part has a GUID, a subtype (inherits parameters), typed parameters with defaults (A, B, ZZYZX = size), scripts, optional static 2D symbol, 3D model, preview PNG, keywords, and callable macros. — [GDL basics](https://gdl.graphisoft.com/gdl-basics/components-of-a-libpart/)
- The GDL Reference Guide is public (includes parameter, UI, properties, 2D and 3D script sections) but is marked all rights reserved, forbidding reproduction or paraphrase without written permission. — [GDL Reference Guide AC27](https://help.graphisoft.com/AC/27/INT/GDL.pdf)
- The Archicad EULA forbids redistribution, reverse engineering and derivative works, limits bundled "Goodies" to use with a host application and forbids their redistribution, allows software elements only as integral parts of the software, and subjects BIM Components downloads to separate terms. Libraries are not named explicitly in the portion read. — [Archicad EULA](https://graphisoft.com/legal/license-agreements/archicad-eula)
- IfcOpenShell is LGPL-3.0-or-later; Bonsai (Blender BIM add-on) is GPL-3.0-or-later. — [IfcOpenShell GitHub](https://github.com/IfcOpenShell/IfcOpenShell)
- Poly Haven models, textures and HDRIs are CC0, redistributable even inside sold products; its terms bar scraping without permission. — [Poly Haven license](https://polyhaven.com/license)
- Sweet Home 3D is GPL-2.0+; its default and site catalogues may be redistributed including commercially, with attribution for Free Art License or CC-BY models; third-party site models need individual checking. — [Sweet Home 3D license](https://www.sweethome3d.com/license/)
- OSArch discussion lists sites with IFC objects (National BIM Library, Hilti, BIMstore, BIM&Co, MEPcontent, Bimetica) without stating their licences; Homemaker add-on assets are CC BY 4.0. — [OSArch](https://community.osarch.org/discussion/685)

### Inferences
- Feature set to replicate: stories with elevations; layers and layer combinations (view filters); walls/slabs/openings as typed objects; section and elevation by cutting the model with a plane and hidden-line removal; schedules as queries over element properties; parametric objects defined in a new, own data format (parameters + 2D and 3D generators); IFC export (IfcBuildingStorey, IfcWall, IfcColumn, IfcBeam, IfcSlab, IfcFooting, reinforcement). This list is partly from general knowledge of BIM, not from the pages fetched.
- Do not import .gsm libraries or translate the GDL guide. Design an original object format.
- For Rust: GPL code (Bonsai, Sweet Home 3D) would impose GPL on derived work; study behaviour or keep processes separate. LGPL IfcOpenShell is C++/Python, so writing IFC STEP text directly in Rust is the lighter route. The IFC schema is published by buildingSMART (not checked here).

### Gaps
- Official help on layers, stories settings, interactive schedules and IFC translators was not retrieved (one page refused by robots rules; others not fetched). Candidate: [Interactive Schedule scheme settings](https://help.graphisoft.com/AC/24/INT/_AC24_Help/130_UserInterfaceDialogBoxes/130_UserInterfaceDialogBoxes-68.htm).
- Licence of individual manufacturer BIM objects is unverified.

## Licensing confirmation

### Takeaway
CYPE and Archicad are proprietary; only published documentation was used. No leaked, cracked or pirated material was sought, and no code was downloaded or run.

### Cited Findings
- Archicad's EULA bars decompiling, disassembly, reverse engineering and attempts to discover source code or underlying algorithms. — [Archicad EULA](https://graphisoft.com/legal/license-agreements/archicad-eula)
- The GDL guide is all rights reserved. — [GDL Reference Guide](https://help.graphisoft.com/AC/27/INT/GDL.pdf)

### Inferences
- CYPECAD source code is not publicly available; the request to "find the source code of CypeCAD and see how it calculates" can only be met through its calculation manual and product pages. The engine should be a clean-room implementation from codes (REBAP, RSA, Eurocodes) and textbooks.
- Search results surfaced Scribd uploads of CYPE and GDL manuals; these were deliberately not used.

### Gaps
- CYPE's own EULA was not retrieved.
