# Código aberto reutilizável para um motor de projecto em Rust (estrutura e betão armado)

Research date: December 2026. Read-only web research; nothing was cloned, installed or run. Maturity figures come from repo/registry pages, some of them cached copies from Oct-Dec 2026. No code was audited.

## 1. Rust crates for 3D frame/shell FEM, sparse linear algebra and modal analysis

### Takeaway
Several Rust structural engines now exist, but the permissively licensed ones are very young (0 stars, few commits) and the most complete one (stabileo) is AGPL-3.0. The safest base is faer (MIT) for linear algebra plus an own element library, using these engines as references and cross-checks.

### Cited Findings
**Structural engines**
- stabileo (lambdaclass): Rust/WASM engine; AGPL-3.0 for engine and interface; direct stiffness frames/trusses; MITC4, MITC9, DKT and SHB8-ANS shells; modal, response spectrum and P-Delta; sparse Cholesky for large models; says it checks against analytical, NAFEMS, ANSYS VM, Code_Aster and textbook cases (BENCHMARKS.md, not read). The page names no RC design codes and no diaphragm — [GitHub](https://github.com/lambdaclass/stabileo)
- stabileo has had an open-tracker issue titled "MITC4 Scordelis–Lo roof plateaus 15% stiff; pinched cylinder error grows with refinement" (issue #810; only the title was read) — [issue 810](https://github.com/lambdaclass/stabileo/issues/810); a later PR is titled as a fix of symmetry boundary conditions and consistent self-weight in that benchmark — [PR 821](https://github.com/lambdaclass/stabileo/pull/821)
- femr (ml-rust): Apache-2.0; 3D Euler-Bernoulli and Timoshenko beam-columns with geometric stiffness, MITC4 shells, 8-node hexahedra; linear static, P-Delta, modal; "design packs" (Eurocode, ACI, AISC, ISO), 3D rebar layouts and bar bending schedules; CPU/CUDA/WebGPU; 54 commits, 0 stars; no inelastic materials or time history; needs Rust 1.95+ — [GitHub](https://github.com/ml-rust/femr)
- femr-design 0.6.2: the docs page mentions EC2 only for punching shear (with ACI 318) and Eurocode load/resistance factors; it does not confirm EC2 beam flexure, shear or column checks; licence not on that page — [docs.rs](https://docs.rs/femr-design/latest/femr_design/)
- aich-fea: MIT OR Apache-2.0; linear static, P-Delta, modal, buckling, response spectrum (SRSS and CQC); 4-node shells; releases, springs, diaphragms, member loads; default beam omits shear deformation and warping; 45 Rust integration tests plus Python comparisons with PyNiteFEA 3.2.0; 42 commits, 0 stars, no releases; has a PROVENANCE.md stating independent implementation following "Matrix Structural Analysis" 2nd ed. — [GitHub](https://github.com/aich-live/aich-fea)
- open-analysis (andrewcoul): Apache-2.0 OR MIT; linear static, tension/compression-only, P-Delta, modal, response spectrum; CLI, Python, WASM, desktop GUI, MCP server; checked against closed-form and PyNite values; 57 commits, 0 stars, early stage — [GitHub](https://github.com/andrewcoul/open-analysis)
- finite_element_method 0.9.12 (Jan 2026): MIT OR Apache-2.0; small set of truss/beam/plate elements; about 5.5K lines — [lib.rs](https://lib.rs/crates/finite_element_method)

**Linear algebra**
- faer: MIT; repo states it has migrated to Codeberg (GitHub is a mirror) — [GitHub](https://github.com/sarah-quinones/faer-rs)
- faer 0.24.4 provides sparse Cholesky (LLT), LU with partial pivoting and QR; the front page mentions no generalized or sparse eigensolver — [docs.rs](https://docs.rs/faer/latest/faer/)
- faer 0.24.0 source has a matrix-free module documented as "krylov-schur eigensolvers"; public function names were not visible — [docs.rs source](https://docs.rs/crate/faer/0.24.0/source/src/operator/mod.rs)
- russell_sparse: MIT wrapper over external UMFPACK and MUMPS, needs OpenBLAS or MKL — [lib.rs](https://lib.rs/crates/russell_sparse)

### Inferences
- Modal analysis of K φ = ω² M φ can be built on faer by shift-invert: factor K (sparse Cholesky) and run Krylov-Schur on L⁻¹ M L⁻ᵀ. For building models with rigid diaphragms and lumped masses (3 dynamic DOF per floor after condensation) a dense eigensolver is enough.
- Avoid russell_sparse for distribution and WASM: the wrapper is MIT, but SuiteSparse/UMFPACK is (from background knowledge, not verified here) GPL, and MUMPS is CeCILL-C.
- AGPL-3.0 (stabileo) would oblige publishing the source of the whole derived product, including when offered as a network service. Use it only as a black-box comparison unless the project is itself AGPL.
- aich-fea and open-analysis have the right feature set and licence, but zero adoption means every routine must be re-verified before reuse.

### Gaps
- Licences of sprs, nalgebra, nalgebra-sparse were not verified.
- No source code was inspected; feature lists are the authors' own claims.
- How stabileo resolved issue 810 is unknown (GitHub fetch was rate limited).

## 2. Non-Rust references worth porting: licences and test cases

### Takeaway
Port-friendly (permissive): PyNite (MIT), concreteproperties (MIT), structuralcodes (Apache-2.0). Copyleft (read/compare only, unless the product is GPL): Frame3DD, XC, anaStruct. OpenSees is not open for commercial redistribution.

### Cited Findings
- PyNite: MIT; P-Delta and modal for frames (modal does not cover plates per 2.0.0 notes); DKMQ quads and 12-term polynomial rectangular plates; textbook-problem test suite in CI — [GitHub](https://github.com/JWock82/PyNite)
- PyNite plates (docs 3.4.0): quads are isoparametric DKMQ for thick and thin plates; rectangular element must be truly rectangular; isoparametric membrane part; local axes depend on node order — [docs](https://pynite.readthedocs.io/en/latest/plate.html)
- PyNite P-Delta passes the AISC 360-16 C2.1 benchmarks with two intermediate nodes; P-Delta is not applied to plates — [docs](https://pynite.readthedocs.io/en/latest/PDelta.html)
- structuralcodes (fib): Apache-2.0; Python library; 190 commits, 300 stars — [GitHub](https://github.com/fib-international/structuralcodes). It computes N-My-Mz interaction domains — [docs](https://fib-international.github.io/structuralcodes/usage/sections/index.html)
- concreteproperties: MIT; gross, cracked and ultimate section properties, moment-curvature, moment interaction and biaxial bending diagrams, stress plots; tests and CI — [GitHub](https://github.com/robbievanleeuwen/concrete-properties)
- OpenSees: educational/non-profit use is "noncommercial purposes only", other entities "internal purposes only"; incorporating it into commercially distributed products needs permission from the University of California — [licence](https://openseesdocumentation.readthedocs.io/en/latest/developer/license.html)
- Frame3DD: GPL-3.0-or-later; static and modal analysis with elastic and geometric stiffness, participation factors, Stodola/subspace iteration and Sturm check; ten example input/output sets (A-J) — [site](https://hpgavin.github.io/frame3dd/); [manual](https://hpgavin.github.io/frame3dd/web/Frame3DD-manual.html)
- XC: GPL-3.0; fibre section models; Eurocode 2/3, ACI 318, EHE, SIA 262 tools marked "in progress"; has a `verif` folder; REBAP not mentioned — [GitHub](https://github.com/xcfem/xc)
- anaStruct 1.7.1: GPL-3.0 (or later); 2D frames/trusses only, geometric non-linearity, load combinations, steel section database — [PyPI](https://pypi.org/project/anastruct/)

### Inferences
**Overall ranking (reuse value for this project)**

| # | Source | Licence | Language | Maturity | Reuse | Algorithm |
|---|--------|---------|----------|----------|-------|-----------|
| 1 | faer | MIT | Rust | established | dependency: sparse solve, eigen | sparse LLT/LU/QR, Krylov-Schur |
| 2 | structuralcodes | Apache-2.0 | Python | active, fib | port: materials, RC section integrators, N-My-Mz | Marin and fibre |
| 3 | PyNite | MIT | Python | established | port: frame element, DKMQ plate, P-Delta, test cases | direct stiffness, Kg |
| 4 | concreteproperties | MIT | Python | maintained | port/oracle: biaxial and M-curvature | section analysis (method not stated on page) |
| 5 | aich-fea | MIT/Apache | Rust | very young | copy selectively after verification: diaphragm, CQC, P-Delta | direct stiffness |
| 6 | open-analysis | MIT/Apache | Rust | very young | same; architecture reference | direct stiffness |
| 7 | femr | Apache-2.0 | Rust | very young | MITC4, rebar layout and bar schedules | MITC4, Timoshenko beam |
| 8 | krilla, svg2pdf, dxf, ifc-lite, truck, acadrust | permissive / MPL | Rust | see Q4 | drawing and exchange | - |
| 9 | Frame3DD | GPL-3+ | C | long-standing | oracle only: modal, geometric stiffness | subspace iteration |
| 10 | XC | GPL-3 | C++/Python | long-standing | oracle only: RC fibre, code checks | fibre sections |
| 11 | stabileo | AGPL-3 | Rust | active | oracle only; benchmark list | MITC4/DKT |
| 12 | anaStruct | GPL-3+ | Python | established, 2D | oracle only | 2D stiffness |
| 13 | OpenSees | restricted UC licence | C++/Tcl | very mature | oracle only for internal verification (check terms) | many |

- "Porting" (translating) GPL code creates a derivative work, so rewriting from the published papers is the clean route for those algorithms. This is general licensing reasoning, not legal advice.
- MIT/Apache ports must keep the copyright notices.

### Gaps
- "OSA" (Open Structural Analyser or similar) could not be identified by search.
- No source found for an open-source implementation of REBAP or RSA; searches returned commercial pages (e.g. [CYPE REBAP](https://info.cype.com/en/codes/rebap), [CYPE RSA](https://info.cype.com/en/codes/rsa)). Code-specific checks will probably have to be written from the decree texts.
- Licences of XC's and Frame3DD's bundled test cases were not checked separately.

## 3. Algorithms: frame with rigid diaphragm, slab element, P-Delta, response spectrum, biaxial columns

### Takeaway
A sound stack is: 12-DOF frame element, master-slave diaphragm transformation, DKMQ or MITC4 slab/shell, geometric-stiffness P-Delta, modal + CQC, and a fibre integrator cross-checked by Marin's exact polygon integration.

### Cited Findings
- Rigid diaphragm: one multi-point constraint per slave node ties in-plane ux, uy and rz to a retained node using small-rotation terms from the offsets ΔX, ΔY; enforced e.g. by a transformation constraint handler — [OpenSees docs](https://opensees.github.io/OpenSeesDocumentation/user/manual/model/mp_constraint/rigidDiaphragm.html)
- A diaphragm is rigid in plane and leaves out-of-plane DOF (UZ, RX, RY) flexible; loads can be applied at a centre-of-mass joint whose out-of-plane stiffness is zero and can trigger zero-stiffness warnings — [CSI wiki](https://web.wiki.csiamerica.com/wiki/spaces/kb/pages/2005305/Diaphragm+constraint)
- MITC4 original formulation (Dvorkin & Bathe mixed interpolation of transverse shear) — [MIT paper](https://web.mit.edu/kjb/www/Publications_Prior_to_1998/A_Four-Node_Plate_Bending_Element_Based_on_Mindlin_Reissner_Plate_Theory_and_a_Mixed_Interpolation.pdf)
- DKMQ24 shell with improved membrane behaviour — [arXiv 1906.06136](https://ar5iv.arxiv.org/html/1906.06136)
- P-Delta: (a) iterate on displaced geometry, or (b) add Kg to Ke using member axial loads; PyNite does a linear run for axial forces, then a Kg run, and repeats if tension/compression-only members change state; 2-3 intermediate nodes per member recommended for P-delta — [PyNite docs](https://pynite.readthedocs.io/en/latest/PDelta.html)
- Modal quantities: modal mass m_i = φiᵀMφi; participation Γij = φiᵀM r_j / m_i; effective mass = (φiᵀM r_j)² / m_i; effective masses summed over all modes equal the total unrestrained mass — [Oasys GSA](https://docs.oasys-software.com/structural/gsa/references-theory/participation-factor-and-effective-mass)
- CQC, constant damping ζ, r = ωj/ωi: ρij = 8ζ²(1+r) r^(3/2) / [(1−r²)² + 4ζ² r (1+r)²]; ρ = 1 at r = 1; CQC reduces to SRSS for well-separated modes; 5% damping example gives ρ = 0.998 for 13.87 vs 13.93 rad/s (formula text was OCR-garbled in the source) — [NRC ML060870067](https://www.nrc.gov/docs/ML0608/ML060870067.pdf)
- SRSS is reasonable only when frequencies are well separated — [Abaqus theory](https://abaqus-docs.mit.edu/2017/English/SIMACAETHERefMap/simathe-c-responsespect.htm)
- Fibre integrator: triangulate the section once, one fibre per triangle centroid, strain ε = ε0 + χy·z − χz·y, stress from the constitutive law, sum for N, My, Mz — [structuralcodes theory](https://fib-international.github.io/structuralcodes/theory/section_integrator.html)
- Marin integrator: exact for polynomial stress laws on polygons with holes, via area moments ∫y^m z^n dA computed from vertices; non-polynomial laws are split into polynomial branches, curves become polygons (no longer exact); biaxial handled by rotating the section; source J. Marín, Computers & Structures 18(2), 343-349, 1984 — [structuralcodes theory](https://fib-international.github.io/structuralcodes/theory/section_integrator.html)

### Inferences
- Diaphragm by transformation: with master (xm, ym), slave ux = Ux − (y−ym)Θz, uy = Uy + (x−xm)Θz, rz = Θz; then K' = TᵀKT, M' = TᵀMT, F' = TᵀF. Preferred over penalty springs (no ill-conditioning). Slabs that must transfer in-plane forces or irregular plans need a semi-rigid (meshed) diaphragm.
- For slab-only bending, 3 DOF per node (w, θx, θy) with DKMQ or MITC4 is enough; a full building model needs membrane and drilling DOF treatment, otherwise coplanar nodes make K singular.
- DKQ (Batoz & Tahar) is thin-plate only; DKMQ/MITC4 cover thick foundation slabs too. MITC4 needs care on curved-shell tests (see the stabileo issue).
- Column check under biaxial bending: for each neutral-axis angle and depth, integrate the ultimate strain state to get (N, My, Mz) points; then check the demand by scaling along the load ray. Implement fibre first, Marin second, and require the two to agree.
- Response spectrum results are unsigned; combine modes per response quantity (never combine displacements first and then derive forces).

### Gaps
- The explicit 12×12 frame stiffness and geometric stiffness matrices were not transcribed from a fetched source; take them from a matrix structural analysis text or PyNite source (MIT).
- The DKQ paper (Batoz & Tahar) was not retrieved.
- Code-specific spectra, combination rules and material laws (RSA/REBAP, Eurocode 8) are outside these notes.

## 4. Rust / open libraries for IFC, DXF, PDF, SVG, CAD

### Takeaway
There is a usable permissive or weak-copyleft Rust stack: dxf (MIT) or acadrust (MPL-2.0) for CAD files, krilla/svg2pdf/printpdf for PDF, ifc-lite (MPL-2.0) for IFC, truck (Apache-2.0) for B-rep geometry.

### Cited Findings
- dxf (IxMilia dxf-rs) 0.6.1: MIT — [Cargo.toml](https://docs.rs/crate/dxf/0.6.1/source/Cargo.toml); about 863 downloads/month — [lib.rs](https://lib.rs/crates/dxf)
- acadrust 0.6.9: MPL-2.0; ASCII/binary DXF and native binary DWG read and write, AC1009-AC1032; 3,261 commits, 211 stars; see its THIRD_PARTY_NOTICES for DWG code provenance — [GitHub](https://github.com/hakanaktt/acadrust)
- krilla: MIT OR Apache-2.0; paths, text/fonts, images, tagged PDF, some PDF/A and PDF/UA; no text layout, tables or pagination; SVG via krilla-svg; extensive visual tests — [GitHub](https://github.com/LaurenzV/krilla)
- svg2pdf 0.13.0: MIT OR Apache-2.0 — [docs.rs](https://docs.rs/crate/svg2pdf/latest)
- printpdf 0.8.2: MIT — [Cargo.toml](https://docs.rs/crate/printpdf/0.8.2/source/Cargo.toml) (docs.rs search results show newer versions, up to 0.12.4 — [docs.rs](https://docs.rs/crate/printpdf/latest))
- ifc-lite-core: MPL-2.0; STEP/IFC parsing incl. IFC4X3, IFC5 (IFCX), BCF, IDS, and 2D sections/plans/elevations as SVG listed among the project features; lib.rs copy shows 1.7.0 (Feb 2026) — [lib.rs](https://lib.rs/crates/ifc-lite-core); crates.io lists a 1.11.0 — [crates.io](https://crates.io/crates/ifc-lite-core/1.11.0); repo — [GitHub](https://github.com/ltplus-ag/ifc-lite)
- truck: Apache-2.0; B-rep + NURBS, boolean operations, meshing, STEP I/O crate, wgpu rendering; about 1.7k stars — [GitHub](https://github.com/ricosjp/truck)

### Inferences
- Suggested pipeline: own 2D drawing model (lines, hatches, dimensions, text) with two back ends, DXF (dxf or acadrust) and SVG, then SVG/krilla to PDF for sheets.
- MPL-2.0 is file-level copyleft: it can be linked into a proprietary product; only modifications to MPL files must be published.
- truck's maturity for robust booleans is not demonstrated by the page; for walls, openings and slabs, 2D polygon extrusion is likely sufficient at first.

### Gaps
- Licence of the `svg` crate and of ruststep were not verified.
- No Rust library for automatic dimensioning or reinforcement detailing drawings was found (femr claims rebar layouts and bar schedules).

## 5. Published benchmarks with known answers

### Takeaway
Use closed-form beam/plate results first, then the standard shell obstacle course and NAFEMS LE cases; keep the reference values in the test suite.

### Cited Findings
- Square plate, uniform load q, side a, ν = 0.3, centre. Simply supported: w = 0.00406235 qa⁴/D, Mx = My = 0.0478864 qa². Clamped: w = 0.00126532 qa⁴/D, Mx = My = 0.0229051 qa² — [arXiv 1001.3016](https://arxiv.org/pdf/1001.3016)
- A published check argues two values in Timoshenko's table for a simply supported rectangular plate (b/a = 0.5) are wrong: moment ratio 12.11 should be about 10.18, and My 0.0102 is probably 0.0120 — [StructureMag, Ramsay](https://www.structuremag.org/wp-content/uploads/2016/06/C-StrucPract-Ramsay-July161.pdf)
- NAFEMS LE1 elliptic membrane: σyy at point D = 92.7 MPa; E = 210 GPa, ν = 0.3, 10 MPa outward pressure on edge BC; from NAFEMS "The Standard NAFEMS Benchmarks" rev. 3 (1990) — [Abaqus benchmarks](https://abaqus-docs.mit.edu/2017/English/SIMACAEBMKRefMap/simabmk-c-le1.htm)
- Scordelis-Lo roof: L = 50, R = 25, angle 40°, t = 0.25, E = 4.32e8, ν = 0, self-weight 360 per unit volume (= 90 per unit area); free-edge midpoint deflection 0.3024 — [Bathe group paper](https://web.mit.edu/kjb/www/Principal_Publications/Performance_of_the_MITC3+_and_MITC4+_shell_elements_in_widely_used_benchmark_problems.pdf); [Altair](https://help.altair.com/hwsolvers/os/topics/solvers/os/scordelis_lo_roof_verification_r.htm)
- Pinched cylinder: L = 600, R = 300, t = 3, E = 3e6, ν = 0.3, P = 1; deflection under load 1.8248e-5 — [Bathe group paper](https://web.mit.edu/kjb/www/Principal_Publications/Performance_of_the_MITC3+_and_MITC4+_shell_elements_in_widely_used_benchmark_problems.pdf)
- Clamped hyperbolic paraboloid z = y² − x², E = 2e11, ν = 0.3: free-edge deflection 2.8780e-4 (t/L = 1/1000), 2.3856e-4 (t/L = 1/10000) (exponent signs restored from garbled extraction; verify in PDF) — [Bathe group paper](https://web.mit.edu/kjb/www/Principal_Publications/Performance_of_the_MITC3+_and_MITC4+_shell_elements_in_widely_used_benchmark_problems.pdf)
- Ready-made frame cases: PyNite textbook suite — [PyNite](https://github.com/JWock82/PyNite); Frame3DD examples A-J — [Frame3DD](https://hpgavin.github.io/frame3dd/); AISC 360-16 C2.1 P-Delta cases — [PyNite docs](https://pynite.readthedocs.io/en/latest/PDelta.html)

### Inferences
- D = E t³ / [12(1−ν²)].
- Elementary checks to add (standard beam theory, not sourced here): cantilever tip load δ = PL³/3EI, θ = PL²/2EI; cantilever UDL δ = wL⁴/8EI; simply supported UDL δ = 5wL⁴/384EI; cantilever first frequency ω = 1.875² √(EI/mL⁴); Euler load π²EI/(KL)².
- Additional project tests: patch test for plates/shells; rigid-body modes (exactly 6 zero eigenvalues per free element); equilibrium of reactions; symmetric/asymmetric diaphragm building for torsion; RC section results compared with structuralcodes/concreteproperties.
- Thin-plate (Kirchhoff) values need a thin mesh model (e.g. t/a ≤ 1/100) when tested with Mindlin-type elements.

### Gaps
- NAFEMS LE10 and FV (free vibration) target values were not retrieved from a fetched source.
- No published RC biaxial-column benchmark with exact answers was retrieved.
