# Repositórios open-source reutilizáveis para um motor residencial em Rust (verificado 2026-12-28)

## Which repositories (at least 40) are reusable, grouped by area?

### Takeaway
104 real repositories are listed below (61 primarily Rust). The drawing/output side (DXF, PDF, SVG, XLSX, 2D geometry, maps) is well covered by permissive Rust crates; RC design, electrical and plumbing sizing exist only as very new, unproven permissive crates or as GPL/AGPL/Python code; nothing reusable was found for septic tank design.

### Cited Findings
Method: README and LICENSE files read from raw.githubusercontent.com; versions, dates, downloads and crate licences from the crates.io API; some pages via WebFetch. "Lang not checked" and "maturity not checked" mean just that. The URL in each row is the source.

#### 1. Floor plans, house generators, BIM editors

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [ChanMeng666/archlang](https://github.com/ChanMeng666/archlang) | TypeScript (Node>=18) | MIT (LICENSE file) | v1.81.1 on npm; single maintainer; 33 stars (page copy 2026-11-08) | Text DSL to SVG/DXF/PDF/PNG with lint; companion 3D package | Yes |
| [bytesCaleb/archlang-mep](https://github.com/bytesCaleb/archlang-mep) | not checked | MIT (npm metadata) | 0.2.2; says preliminary, not a design; NZ rules | Electrical/plumbing sheets, set-out schedules, take-off XLSX from .arch; model for our MEP layer | Yes |
| [AchyErrorJ/LegibleStudios](https://github.com/AchyErrorJ/LegibleStudios) | Rust workspace | none found (no LICENSE file under usual names, nothing in README lines checked) | README: ~620 tests; Ontario code only | Closest analogue: house JSON to plans, elevations, sections, foundation, details, schedules, IFC, DXF, PDF. Study only | No (no licence = all rights reserved) |
| [laanlabs/openPlan3D](https://github.com/laanlabs/openPlan3D) | web (JS/TS; not checked) | MIT | live app; maturity not otherwise checked | 2D editor + 3D view; ArchLang has an importer for its JSON | Yes |
| [pascalorg/editor](https://github.com/pascalorg/editor) | web (not checked) | MIT for code; some bundled assets licensed separately | maturity not checked | 3D building editor, MCP interface for agents | Yes (check assets) |
| [cvdlab/react-planner](https://github.com/cvdlab/react-planner) | JavaScript/React | MIT | maturity not checked | 2D to 3D planner catalogue ideas | Yes |
| [furnishup/blueprint3d](https://github.com/furnishup/blueprint3d) | JS/three.js | MIT | old; not checked | 2D floorplan to 3D interior | Yes |
| [nobuyuki83/floor_plan](https://github.com/nobuyuki83/floor_plan) | not checked | MIT | research code (Pacific Graphics 2024) | Voronoi room layout optimisation | Yes |
| [secorolab/FloorPlan-DSL](https://github.com/secorolab/FloorPlan-DSL) | not checked | MIT (LICENSE file; README not retrieved) | not checked | DSL design ideas | Yes |
| [monfa-red/lini](https://github.com/monfa-red/lini) | Rust | MIT | 1.2.0, updated 2026-12-11 | Text-to-SVG language covering engineering drawings/schematics (possible for schematic sheets; not verified for plans) | Yes |
| [ennauata/houseganpp](https://github.com/ennauata/houseganpp) | Python | GPL-3 | research (CVPR 2021); trained on RPLAN | Layout generation ideas | No (unless opening code) |
| [aminshabani/house_diffusion](https://github.com/aminshabani/house_diffusion) | Python | Custom: commercial use NOT allowed (GPL-3 for research) | research | None for product | No |
| [LengSicong/Tell2Design](https://github.com/LengSicong/Tell2Design) | Python | code Apache-2.0; dataset CC BY-NC 4.0 | research (ACL 2023) | Text-to-floorplan prompting; not the dataset | Code yes, data no |
| [CubiCasa/CubiCasa5k](https://github.com/CubiCasa/CubiCasa5k) | Python | CC BY-NC 4.0 | research | None for product | No |
| [HanHan55/Graph2plan](https://github.com/HanHan55/Graph2plan) | not checked | none found | research (2020) | Graph-constrained layout idea only | No |

#### 2. CAD, DXF, geometry kernels

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [ixmilia/dxf-rs](https://github.com/ixmilia/dxf-rs) | Rust | MIT | crate `dxf` 0.6.2, 2026-10-03, ~508k downloads | Write DXF (layers, lines, arcs, text, blocks) | Yes |
| [hakanaktt/acadrust](https://github.com/hakanaktt/acadrust) | Rust | MPL-2.0 | 0.7.0, 2026-12-27, ~417k downloads | DXF + DWG R12-2018+ read/write | Yes, file-level copyleft |
| [Cognivyn/cad-bridge](https://github.com/Cognivyn/cad-bridge) | Rust | MIT OR Apache-2.0 | 0.1.0, 2026-12-18, new | DWG to DXF conversion | Yes |
| [mozman/ezdxf](https://github.com/mozman/ezdxf) | Python | MIT | widely used (not quantified) | Reference for dimension styles/blocks; test-time DXF audit | Yes |
| [LibreCAD/libdxfrw](https://github.com/LibreCAD/libdxfrw) | C++17 | GPL-2.0-or-later | maintained with LibreCAD | - | No (unless opening code) |
| [storytold/cadcraft](https://github.com/storytold/cadcraft) | Rust | MIT OR Apache-2.0 | described as pre-alpha | DXF drawing app: dimensions, hatches, blocks | Yes (assets have own licences) |
| [MattFerraro/CADmium](https://github.com/MattFerraro/CADmium) | Rust/web | Elastic License 2.0 | README: repo inactive | - | Restricted; avoid |
| [hannobraun/fornjot](https://github.com/hannobraun/fornjot) | Rust | 0BSD | README: project shut down | - | Yes (dead) |
| [ricosjp/truck](https://github.com/ricosjp/truck) | Rust | Apache-2.0 | truck-modeling 0.6.0, crate last updated 2024-09-20 | B-rep solids, STEP via truck-stepio | Yes |
| [bschwind/opencascade-rs](https://github.com/bschwind/opencascade-rs) | Rust + C++ OCCT | LGPL-2.1 | README: major work in progress | B-rep (heavy) | Conditional (LGPL obligations) |
| [zmerlynn/manifold-csg](https://github.com/zmerlynn/manifold-csg) | Rust bindings (C++) | Apache-2.0 (some files Apache AND MIT etc.) | 0.5.1, 2026-12-12 | Robust CSG: wall openings, stair solids | Yes |
| [elalish/manifold](https://github.com/elalish/manifold) | C++ | Apache-2.0 | maturity not quantified | Underlying CSG kernel | Yes |
| [timschmidt/csgrs](https://github.com/timschmidt/csgrs) | Rust | MIT | 0.20.1, 2025-07-24 | Pure-Rust CSG, extrusion | Yes |
| [linebender/kurbo](https://github.com/linebender/kurbo) | Rust | Apache-2.0 OR MIT | 0.13.2, 2026-12-17 | 2D curves, offsets | Yes |
| [iShape-Rust/iOverlay](https://github.com/iShape-Rust/iOverlay) | Rust | MIT OR Apache-2.0 | 9.5.0, 2026-12-24 | 2D polygon booleans and buffering (wall union) | Yes |
| [georust/geo](https://github.com/georust/geo) | Rust | MIT OR Apache-2.0 | 0.34.0, 2026-11-30 | Areas, containment, adjacency | Yes |
| [Stoeoef/spade](https://github.com/Stoeoef/spade) | Rust | MIT OR Apache-2.0 | 2.15.1 | Constrained Delaunay (slabs, terrain TIN) | Yes |

#### 3. IFC / STEP / BIM exchange

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [LTplus-AG/ifc-lite](https://github.com/LTplus-AG/ifc-lite) | Rust + TS | MPL-2.0 | 447 stars (page copy 2026-10-24); crates 39.1.1, 2026-12-26 | IFC parse/geometry/export in Rust; from-scratch creation listed only as npm @ifc-lite/create | Yes, file-level copyleft |
| [MetabuildDev/ifc_rs](https://github.com/MetabuildDev/ifc_rs) | Rust | MIT | alpha 0.1.0-alpha.9 (2024-12); README: WIP, use at own risk | Subset IFC4 parser + builders for walls etc. (direct writer route) | Yes |
| [openbimrs/step](https://github.com/openbimrs/step) | Rust | AGPL-3.0-or-later OR commercial | maturity not checked | STEP-21 tokens | No (unless opening code) |
| [openbimrs/ids](https://github.com/openbimrs/ids) | Rust | MIT (audit features depend on AGPL crates) | not checked | IDS validation of models | Yes without audit features |
| [EdvardGK/ifcfast](https://github.com/EdvardGK/ifcfast) | not checked | MIT | README: experimental/WIP | IFC parsing for checks | Yes |
| [IfcOpenShell/IfcOpenShell](https://github.com/IfcOpenShell/IfcOpenShell) | C++/Python | LGPL (COPYING.LESSER); parts GPL per table | mature, IFC2x3 to 4x3 | Validate our IFC in CI; external tool | Conditional; check per component |
| [ThatOpen/engine_web-ifc](https://github.com/ThatOpen/engine_web-ifc) | C++/JS | MPL-2.0 | maturity not quantified | Read/write IFC in a web viewer | Yes, file-level copyleft |
| [xeokit/xeokit-bim-viewer](https://github.com/xeokit/xeokit-bim-viewer) | JS | AGPL-3 (commercial licence offered) | maintained | - | No (unless opening code) |
| [ricosjp/ruststep](https://github.com/ricosjp/ruststep) | Rust | Apache-2.0 | README: experimental, DO NOT USE FOR PRODUCT | STEP toolkit | Yes (immature) |
| [DrunkOnJava/rvt-rs](https://github.com/DrunkOnJava/rvt-rs) | Rust | Apache-2.0 | 0.31.0, 2026-12-23 | Revit reader; its IFC4/glTF export code is a reference | Yes |

#### 4. 2D output, PDF, SVG, 3D, UI, spreadsheets

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [LaurenzV/krilla](https://github.com/LaurenzV/krilla) | Rust | MIT OR Apache-2.0 | 0.8.2, 2026-06-04, ~6.4M downloads | Vector PDF drawings + memorials | Yes |
| [fschutt/printpdf](https://github.com/fschutt/printpdf) | Rust | MIT (third-party fonts BSD-3) | 0.14.0, 2026-12-19 | PDF with layers/fonts | Yes |
| [typst/pdf-writer](https://github.com/typst/pdf-writer) | Rust | MIT OR Apache-2.0 | 0.16.0, 2026-12-14 | Low-level PDF | Yes |
| [J-F-Liu/lopdf](https://github.com/J-F-Liu/lopdf) | Rust | MIT (Montserrat font excepted) | 0.48.0, 2026-12-04 | Merge/edit PDFs | Yes |
| [typst/typst](https://github.com/typst/typst) | Rust | Apache-2.0 | 0.15.1, 2026-07-17 | Typeset calculation memorials (formulas, tables) to PDF | Yes |
| [linebender/resvg](https://github.com/linebender/resvg) | Rust | Apache-2.0 OR MIT | 0.51.0, 2026-12-07 | SVG to PNG; usvg for svg2pdf | Yes |
| [gltf-rs/gltf](https://github.com/gltf-rs/gltf) | Rust | MIT OR Apache-2.0 | 1.4.1, 2024-05 | gltf-json to write GLB | Yes |
| [asny/three-d](https://github.com/asny/three-d) | Rust | MIT | 0.19.0, 2026-04-17 | Light 3D viewer (desktop/web) | Yes |
| [dimforge/kiss3d](https://github.com/dimforge/kiss3d) | Rust | BSD | 0.47.0 | Debug 3D viewer | Yes |
| [bevyengine/bevy](https://github.com/bevyengine/bevy) | Rust | MIT OR Apache-2.0 | 0.20.1; README: early stage | Walkthrough viewer (heavy) | Yes |
| [emilk/egui](https://github.com/emilk/egui) | Rust | MIT OR Apache-2.0 | 0.38.1, 2026-12-15 | Desktop/web UI | Yes |
| [krazyjakee/MoGen](https://github.com/krazyjakee/MoGen) | not checked | MIT | maturity not checked | LLM-written DSL to 3D models (pattern) | Yes |
| [jmcnamara/rust_xlsxwriter](https://github.com/jmcnamara/rust_xlsxwriter) | Rust | MIT OR Apache-2.0 | 0.107.0, 2026-12-21 | BoQ/cost XLSX with formulas | Yes |
| [tafia/calamine](https://github.com/tafia/calamine) | Rust | MIT | 0.41.0, 2026-12-24 | Read local price lists from Excel | Yes |

#### 5. Structural analysis, RC design, rebar

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [ml-rust/femr](https://github.com/ml-rust/femr) | Rust | Apache-2.0 | 0.6.2; crate created 2026-12-04; 0 stars, 54 commits: UNPROVEN | 3D frame/shell FEM, P-Delta, modal; femr-design: EC/ACI RC checks + 3D rebar + bar bending schedules (no footing/slab/stair design mentioned) | Yes (validate independently) |
| [lambdaclass/stabileo](https://github.com/lambdaclass/stabileo) | Rust solver + web | AGPL-3.0 (lean/ folder MIT) | active; maturity not quantified | Cross-check results by hand in browser | No (unless opening code) |
| [ricemath/ricemath-frame](https://github.com/ricemath/ricemath-frame) | Rust no_std | MIT OR Apache-2.0 | 0.1.2, created 2026-12-08, ~22 downloads: unproven | 2D frame direct stiffness | Yes |
| [yandongqiang/section-properties](https://github.com/yandongqiang/section-properties) | Rust | MIT | 0.4.0, created 2026-09-21 | Section properties | Yes |
| [InteractiveComputerGraphics/fenris](https://github.com/InteractiveComputerGraphics/fenris) | Rust | MIT OR Apache-2.0 | 0.0.33, 2023 | Solid FEM (overkill) | Yes |
| [Xanzis/bugi](https://github.com/Xanzis/bugi) | Rust | none found | early 2D FEM | - | No |
| [Nemagu/building_materials_rs](https://github.com/Nemagu/building_materials_rs) | Rust | MIT OR Apache-2.0 | 0.1.1, ~50 downloads | Russian-standard concrete/rebar properties (pattern only) | Yes |
| [nbkdevs/concrete-contractors-phoenix](https://github.com/nbkdevs/concrete-contractors-phoenix) | Rust | MIT | 1.0.2, ~31 downloads | Trivial volume/rebar take-off (US units) | Yes |
| [JWock82/Pynite](https://github.com/JWock82/Pynite) | Python | MIT | established; some features experimental | Test oracle for frame solver; port algorithms | Yes |
| [fib-international/structuralcodes](https://github.com/fib-international/structuralcodes) | Python | Apache-2.0 | maintained by fib | EC2 material laws and section checks to port/test against | Yes |
| [Blueprints-org/blueprints](https://github.com/Blueprints-org/blueprints) | Python | MIT | maturity not quantified | Eurocode formulas with references; model for traceable memorial | Yes |
| [pcachim/eurocodepy](https://github.com/pcachim/eurocodepy) | Python | LGPL-3.0-or-later | not quantified | Cross-check only | Conditional (LGPL) |
| [robbievanleeuwen/concreteproperties](https://github.com/robbievanleeuwen/concreteproperties) | Python | MIT (PyPI licence text) | 0.8.0 | RC section interaction diagrams; test oracle | Yes |
| [robbievanleeuwen/sectionproperties](https://github.com/robbievanleeuwen/sectionproperties) | Python | MIT (PyPI licence text) | 3.10.2 | Section properties oracle | Yes |
| [satish-annigeri/rcdesign](https://github.com/satish-annigeri/rcdesign) | Python | MIT | not quantified | IS 456 RC sections | Yes |
| [alexiusacademia/RCBeam](https://github.com/alexiusacademia/RCBeam) | Java | BSD | small | RC beam of any section | Yes |
| [xcfem/xc](https://github.com/xcfem/xc) | C++/Python | GPL-3 | long-running | - | No (unless opening code) |
| [OpenSees/OpenSees](https://github.com/OpenSees/OpenSees) | C++/Tcl | UC Regents: free for non-commercial; commercial distribution needs licence | mature | - | No |
| [amrit3701/FreeCAD-Reinforcement](https://github.com/amrit3701/FreeCAD-Reinforcement) | Python | LGPL-2.1-or-later (package.xml) | FreeCAD workbench | Bar shapes, bending schedule logic (reimplement) | Conditional (LGPL) |
| [eibre/DynamoForRebar](https://github.com/eibre/DynamoForRebar) | C# (not checked) | Apache-2.0 | old (Revit 2016) | Rebar curve ideas | Yes |

#### 6. Electrical

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [ml-rust/electr](https://github.com/ml-rust/electr) | Rust | Apache-2.0 | 0.2.2, created 2026-12-04: unproven; README does not name IEC 60364 | electr-protect: cable sizing + voltage drop with JSON derating tables, single-line diagram SVG | Yes (verify tables) |
| [haydenburrows30/qmlElectrical](https://github.com/haydenburrows30/qmlElectrical) | Python/QML (not checked) | MIT | personal tool | Calculator formulas | Yes |
| [sjaajke/MijnKabelberekening](https://github.com/sjaajke/MijnKabelberekening) | Dart/Flutter | GPL-3 | app | IEC 60364-5-52 / NEN 1010 method: read only | No (unless opening code) |
| [e2nIEE/pandapower](https://github.com/e2nIEE/pandapower) | Python | BSD-3 | mature | Network analysis (overkill for a house) | Yes |
| [PowerGridModel/power-grid-model](https://github.com/PowerGridModel/power-grid-model) | C++/Python | MPL-2.0 | maintained | Overkill | Yes, file-level copyleft |
| [QElectroTech/qelectrotech-source-mirror](https://github.com/QElectroTech/qelectrotech-source-mirror) | C++ | GPL-2 | mature | Symbol drawing reference; check element-library licence separately | No (unless opening code) |

#### 7. Water, drainage, septic

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [vitens/epanet-rs](https://github.com/vitens/epanet-rs) | Rust | MIT OR Apache-2.0 | 0.2.3, 2026-07-02, ~4.9k downloads | EPANET2 solver reimplementation: check pressures in supply network | Yes |
| [OpenWaterAnalytics/EPANET](https://github.com/OpenWaterAnalytics/EPANET) | C | MIT | industry standard | Reference/oracle | Yes |
| [modelcreate/epanet-js](https://github.com/modelcreate/epanet-js) | TS/WASM | MIT | established | Browser simulation | Yes |
| [neeraip/hydra](https://github.com/neeraip/hydra) | Rust | AGPL-3.0-only | 18.0.0, 2026-12-23 | EPANET/SWMM-compatible | No (unless opening code) |
| [USEPA/Stormwater-Management-Model](https://github.com/USEPA/Stormwater-Management-Model) | C | Public domain (README) | mature | Rainwater drainage reference | Yes |
| [mf4633/stormsewer](https://github.com/mf4633/stormsewer) | Rust | GPL-3.0-or-later (crates.io) | 0.10.1 | Rational method / Manning: read only | No (unless opening code) |
| [ml-rust/mepr](https://github.com/ml-rust/mepr) | Rust | Apache-2.0 | 0.3.1, created 2026-12-05: unproven | Fixture-unit domestic water pipe sizing, Hazen-Williams/Darcy; NO sanitary gravity drainage | Yes |
| [ricemath/ricemath-fluid-network](https://github.com/ricemath/ricemath-fluid-network) | Rust no_std | MIT OR Apache-2.0 | 0.1.2, ~26 downloads | Hazen-Williams, Darcy, Manning formulas | Yes |
| [CalebBell/fluids](https://github.com/CalebBell/fluids) | Python | MIT | mature | Friction/flow correlations; oracle | Yes |

#### 8. Quantities, costs, stairs/roof geometry

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [datadrivenconstruction/OpenConstructionERP](https://github.com/datadrivenconstruction/OpenConstructionERP) | not checked | AGPL-3.0 | active | BoQ data-model ideas only | No (unless opening code) |
| [4thel00z/gaebboss](https://github.com/4thel00z/gaebboss) | Rust | MIT OR Apache-2.0 | 0.4.0, 2026-11 | BoQ data model and pricing (German GAEB) | Yes |
| [ricemath/ricemath-arch-geom](https://github.com/ricemath/ricemath-arch-geom) | Rust no_std | MIT OR Apache-2.0 (ricemath-arch-geom) | 0.1.2, ~24 downloads | Stair, ramp, roof pitch, rafter formulas | Yes |

#### 9. Maps, coordinates, terrain

| Repository | Lang | Licence (as stated) | Maturity | Reuse | Closed product? |
|---|---|---|---|---|---|
| [3liz/proj4rs](https://github.com/3liz/proj4rs) | Rust | MIT OR Apache-2.0 (Cargo.toml) | 0.3.1, 2026-11-16 | Pure-Rust WGS84/UTM conversion, WASM-friendly | Yes |
| [georust/proj](https://github.com/georust/proj) | Rust bindings (C) | MIT OR Apache-2.0 | 0.32.0 | Full PROJ | Yes |
| [georust/geojson](https://github.com/georust/geojson) | Rust | MIT OR Apache-2.0 | 1.0.0 | Plot boundaries | Yes |
| [georust/geotiff](https://github.com/georust/geotiff) | Rust | MIT | 0.1.0; README warns of breaking changes | DEM GeoTIFF | Yes |
| [jarjk/srtm_reader](https://github.com/jarjk/srtm_reader) | Rust | BSD (crate: BSD-3-Clause) | 0.5.3 | SRTM .hgt elevation | Yes |
| [grtlr/srtm](https://github.com/grtlr/srtm) | Rust | BSD | small | SRTM1/3 reader | Yes |
| [pedrosanzmtz/htg](https://github.com/pedrosanzmtz/htg) | Rust | MIT | 0.7.0, 2026-12-05 | Cached elevation queries, optional auto-download | Yes |
| [paulrobello/par-osm-rust](https://github.com/paulrobello/par-osm-rust) | Rust | MIT | 0.6.0, 2026-12-18 | Fetch/parse OSM + SRTM | Yes (OSM data has its own ODbL terms) |
| [maplibre/maplibre-rs](https://github.com/maplibre/maplibre-rs) | Rust | MIT OR Apache-2.0 | maturity not checked | Map rendering | Yes |
| [mthh/contour-rs](https://github.com/mthh/contour-rs) | Rust | MIT OR Apache-2.0 | 0.13.1, 2024 | Contour lines from DEM | Yes |

Additional notes:
- LegibleStudios README describes floor plans, elevations, sections, foundation, framing, details, schedules as SVG+PDF plus IFC and DWG/DXF, scoped to Ontario Building Code Part 9, in a pure-Rust workspace — [README](https://raw.githubusercontent.com/AchyErrorJ/LegibleStudios/HEAD/README.md)
- acadrust's README lists a GPLv3 app and an AGPLv3 CLI built on it; those are separate projects, the library itself is MPL-2.0 — [acadrust](https://github.com/hakanaktt/acadrust)
- A crates.io search for "septic" returned only unrelated crates and a retired `septic-cost` crate — [crates.io](https://crates.io/search?q=septic)

### Inferences
- MPL-2.0 (acadrust, ifc-lite, web-ifc) can be linked into a closed product; modified MPL source files must stay MPL.
- LGPL in statically linked Rust/WASM is awkward to comply with; treat as reference unless a lawyer says otherwise.
- "No licence file" means default copyright: do not copy code. A licence file under an unusual name could have been missed.
- The ml-rust (femr, electr, mepr) and ricemath crates appeared in December 2026 with almost no users. Do not trust their engineering results without hand-checked test cases; the calculation memorial should show every formula and be validated against an independent source and signed by an engineer.
- Septic tank, infiltration trench, rebar detailing drawings for footings/columns/beams/slabs/stairs, and Mozambique-specific rules should be written in-house.

### Gaps
- Stars / last-commit dates were not checked for most repositories (GitHub API returned 403 in this session).
- Source code was not reviewed or run; capability descriptions come from READMEs and package metadata.
- No open-source project for residential septic tank design was found (one web search plus crates.io).

## ArchLang: language, licence, syntax, export from JSON, how to run

### Takeaway
ArchLang is a TypeScript/Node (not Rust) MIT-licensed floor-plan DSL; a Rust exporter only needs to write a text `.arch` file (millimetres, top-left origin, y down) and invoke the npm CLI, which outputs SVG/DXF/PDF/PNG. No IFC.

### Cited Findings
- Licence MIT, copyright 2026 Chan Meng — [LICENSE](https://raw.githubusercontent.com/ChanMeng666/archlang/main/LICENSE)
- npm package `@chanmeng666/archlang` v1.81.1, TypeScript project, bin `archlang` / `arch`, Node >=18 — [package.json](https://raw.githubusercontent.com/ChanMeng666/archlang/main/package.json)
- PDF needs `pdfkit` and PNG needs `@resvg/resvg-js`, both optional dependencies — [language reference](https://raw.githubusercontent.com/ChanMeng666/archlang/main/docs/language-reference.md), [npm metadata](https://registry.npmjs.org/@chanmeng666/archlang/latest)
- Single maintainer, 33 stars, 6 forks (stored page copy 2026-11-08) — [repo](https://github.com/ChanMeng666/archlang)

All rules below are from [spec.llm.md](https://raw.githubusercontent.com/ChanMeng666/archlang/main/spec.llm.md):
- Units mm (`4000` = 4 m; suffixes `3.5m`, `40cm` fold to mm). Origin top-left, +x right, +y DOWN. Coordinates `(x,y)`, sizes `WxH`. Comments `#`.
- Plan: `plan "Title" { units mm  grid 50  paper A3 landscape  scale 1:50  north up  dims auto all  title { project "…" drawn_by "…" date "…" number "…" revision "…" } … }`
- Room: `room [id=…] at (x,y) size WxH [label "…"] [uses living|kitchen|dining|bedroom|bath|wc|hall|circulation|storage|utility|office|entry|garage] [floor tile|…]`
- Walls: `walls from rooms exterior <mm> partition <mm>` (rooms must tile one floor), or `wall id=… exterior thickness 200 { (0,0) … close }`. With `walls from rooms`, openings are never `on <wall>`.
- Door: `door [id=…] [hinged|sliding|barn|bifold|pocket|garage|double|glazed_sliding] (at (x,y) | on <wall|room.edge> at <pos> | between <A> and <B> at <pos>) width <mm> [hinge left|right] [swing in|out|inward|outward|into <room>] [head <mm>]`. `<pos>` is to the opening CENTRE: `center`, `800 from start` (start = smaller x/y), or mm along a wall.
- Window: `window [id=…] [fixed|casement|tilt|tilt_turn|sliding] <placement as door, no between> width <mm> [sill <mm>] [head <mm>]`. Doors/windows must lie on a wall centreline or errors `W_DOOR_OFF_WALL` / `W_WINDOW_OFF_WALL`.
- Stair: `stair [id=…] at (x,y) size WxH dir up|down [width <mm>]` (`at` = top-left of footprint; flight runs along the long axis; `dir up` entered at the larger-coordinate end). Turning: `stair dir up width <mm> { flight at (x,y) size WxH [risers n]  landing at (x,y) size WxH  flight … }`.
- Levels: `level <int> ["Name"] [height <mm>] [slab <mm>] [clear <mm>] { … }`; either all drawable statements are inside levels or none (`E_LEVEL_MIX`); settings stay outside; ids unique within a level; same stair id on two levels = one shaft; upper storey draws `void` over the flight. Compile writes `plan.L<n>.svg`; `--level n` selects one.
- Other elements: `column at size`, `roof overhang <mm>` / `roof polygon`, `furniture <category> in <room> anchor …` (includes wc, basin, shower, kitchen_sink, water_heater), `outdoor …`, `site { boundary (x,y)… }`, `section`, `schedule rooms|openings`.
- CLI: `arch compile|validate|describe|lint|fix|repair|finish`; `--json` puts result on stdout; exit codes 0 ok, 1 internal, 2 source error, 3 usage, 4 stale. `compile plan.arch -o out.svg --json`, `-f dxf`; `validate plan.arch --strict --json`. On Linux/macOS use `archlang` (coreutils owns `arch`).

Example an exporter could emit (composed here from the grammar above; NOT compiled by me):

```arch
plan "Casa T1 - 2 pisos" {
  units mm
  grid 50
  paper A3 landscape
  north up
  dims auto all
  level 0 "Res-do-chao" height 3000 {
    room id=sala at (0,0) size 4000x4000 label "Sala" uses living
    room id=quarto at (4000,0) size 3000x4000 label "Quarto" uses bedroom
    walls from rooms exterior 200 partition 100
    door id=entrada on sala.bottom at 1200 from start width 900 swing into sala
    door id=p1 between sala and quarto at 800 from start width 800 swing into quarto
    window id=j1 on sala.left at center width 1500 sill 900 head 2100
    window id=j2 on quarto.right at center width 1200 sill 900 head 2100
    stair id=esc at (2900,200) size 1000x2800 dir up
  }
  level 1 "1o Piso" height 3000 {
    room id=hall at (0,0) size 4000x4000 label "Hall" uses circulation
    room id=quarto2 at (4000,0) size 3000x4000 label "Quarto 2" uses bedroom
    walls from rooms exterior 200 partition 100
    door id=p2 between hall and quarto2 at 800 from start width 800 swing into quarto2
    window id=j3 on quarto2.right at center width 1200 sill 900 head 2100
    stair id=esc at (2900,200) size 1000x2800 dir down
    void id=vao at (2900,200) size 1000x2800
  }
}
```

Run: `npx -y @chanmeng666/archlang validate casa.arch --strict --json`, then `npx -y @chanmeng666/archlang compile casa.arch -o casa.svg --json` (or `-f dxf` / `-f pdf`) — [README/page](https://github.com/ChanMeng666/archlang), [spec](https://raw.githubusercontent.com/ChanMeng666/archlang/main/spec.llm.md)
- A two-storey official example (levels, stair up/down, void) is in the [language reference](https://raw.githubusercontent.com/ChanMeng666/archlang/main/docs/language-reference.md)
- 3D: separate package `@chanmeng666/archlang-3d` 0.19.0, MIT — [npm](https://registry.npmjs.org/@chanmeng666/archlang-3d/latest)
- MEP: independent `archlang-mep` (MIT) makes preliminary electrical/plumbing sheets and take-off; states it is not a design or compliance check; water/drainage tables are New Zealand's — [archlang-mep](https://github.com/bytesCaleb/archlang-mep)

### Inferences
- Rust integration: serde model -> `String` with `writeln!` -> file -> `std::process::Command` calling the CLI (pin the version, e.g. `@chanmeng666/archlang@1.81.1`); parse `--json` diagnostics and feed them back to the LLM. Keep it optional so the Rust engine works without Node.
- Sanitise labels (quotes, braces: `{expr}` inside strings is interpolation) and use ASCII identifiers for ids.
- Coordinates: flip Y if the engine's model uses y-up.

### Gaps
- The example was not run; validate it before relying on it (stair placement inside a room may raise lint warnings).
- No IFC export seen: the string "ifc" does not occur in the language reference.

## Which Rust crates are worth adding (DXF, IFC, FEA, geometry)?

### Takeaway
Core set: `dxf`, `i_overlay` + `geo`, `kurbo`, `krilla` (or `printpdf`), `rust_xlsxwriter`, `gltf-json`, `proj4rs`. IFC: write a minimal STEP writer yourself or try `ifc_rs`; FEA: a small in-house 2D frame solver on `nalgebra`/`faer`, with `femr` only as an optional cross-check.

### Cited Findings
- `dxf` 0.6.2, MIT, updated 2026-10-03 — [crates.io](https://crates.io/crates/dxf)
- `acadrust` 0.7.0, MPL-2.0 (only if DWG is needed) — [crates.io](https://crates.io/crates/acadrust)
- `ifc_rs` 0.1.0-alpha.9, MIT, 2024-12-04 — [crates.io](https://crates.io/crates/ifc_rs); `ifc-lite-core`/`-export` 39.1.1, MPL-2.0 — [crates.io](https://crates.io/crates/ifc-lite-export); the old `ifc` 0.1.0 crate is MPL-2.0 with no repository listed — [crates.io](https://crates.io/crates/ifc)
- Geometry: `i_overlay` 9.5.0 MIT/Apache — [crates.io](https://crates.io/crates/i_overlay); `geo` 0.34.0 — [crates.io](https://crates.io/crates/geo); `kurbo` 0.13.2 — [crates.io](https://crates.io/crates/kurbo); `spade` 2.15.1 — [crates.io](https://crates.io/crates/spade); `earcutr` 0.5.0 ISC — [crates.io](https://crates.io/crates/earcutr); `clipper2` 0.6.1 MIT/Apache — [crates.io](https://crates.io/crates/clipper2); `csgrs` 0.20.1 MIT — [crates.io](https://crates.io/crates/csgrs); `manifold-csg` 0.5.1 Apache-2.0 — [crates.io](https://crates.io/crates/manifold-csg); `parry3d` 0.31.1 Apache-2.0 (clash checks) — [crates.io](https://crates.io/crates/parry3d)
- Linear algebra: `nalgebra` 0.35.0 Apache-2.0 — [crates.io](https://crates.io/crates/nalgebra); `faer` 0.24.4 MIT — [crates.io](https://crates.io/crates/faer)
- Support: `uom` 0.38.0 (typed units, Apache/MIT) — [crates.io](https://crates.io/crates/uom); `petgraph` 0.8.3 (room adjacency, pipe trees) — [crates.io](https://crates.io/crates/petgraph); `svg` 0.18.0 — [crates.io](https://crates.io/crates/svg); `svg2pdf` 0.13.0 — [crates.io](https://crates.io/crates/svg2pdf)
- `fea-rs` is an OpenType font tool, NOT finite element analysis; do not add it — [crates.io](https://crates.io/crates/fea-rs)
- `femr` 0.6.2 Apache-2.0, created 2026-12-04 — [crates.io](https://crates.io/crates/femr); `epanet-rs` 0.2.3 — [crates.io](https://crates.io/crates/epanet-rs)

### Inferences
- A single-family house does not need solid FEM; simplified frame/continuous-beam methods with transparent hand formulas make a better calculation memorial than a black-box solver.
- `uom` or newtypes help avoid mm/m and kN/kgf mistakes across the sizing modules.

### Gaps
- Compile compatibility among these versions and WASM support were not tested (no code built).
