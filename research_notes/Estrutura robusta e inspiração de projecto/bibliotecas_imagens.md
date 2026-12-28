# Freely licensed libraries of architectural inspiration and residential dimensional data

Research date: 2026-12-28. Nothing was downloaded or run. All facts come from web pages read through a fetch tool that summarises pages, some of them stored copies (weeks to months old). "GH" = obtainable from GitHub or a package registry (the build machine's limit). URLs marked "(inferred)" were built from the repo path and file name and were NOT opened.

## Which sources are obtainable from GitHub / package registries, clearly licensed, and in bulk?

### Takeaway
The 200-item target is easily met from GitHub alone: ResPlan (17,000 residential plans, CC BY 4.0), Perdaw (28,800 door/window images in plan and elevation, MIT) and 224 IFC models (GNI, CC BY 4.0). No clearly free, GitHub-hosted set of facade photos/elevations or of house sections was confirmed; sections are the weakest category.

### Cited Findings

Summary table (details and links below):

| Source | Category | Licence | Count | GH? | Flag |
|---|---|---|---|---|---|
| ResPlan | floor plans (vector) | CC BY 4.0 data, MIT code | 17,000 | Yes | none found |
| Perdaw | doors/windows, plan + elevation | MIT | 28,800 (40 classes) | Yes (verify files) | from 3D (Revit) objects |
| shengyustudio/floor-plan-symbols | SVG symbols plan/elev/section/axon | custom | 184 | Yes | NOT an open licence |
| GNI-BIM-Dataset | IFC | CC BY 4.0 | 224 | Repo/Zenodo | residential share unknown |
| buildingSMART Community Sample Test Files | IFC incl. Duplex house | CC BY 4.0 | not counted | Yes | attribution |
| RWTH DigitalHub | IFC | MIT | not counted | Yes | non-residential status not checked |
| laanlabs/openPlan3D | furniture GLB, door/window/stair code | MIT (assets: Kenney CC0 and others) | not stated | Yes | check each asset |
| HouseExpo | floor plans (2D JSON) | MIT | 35,126 | Yes | derived from SUNCG |
| CubiCasa5k | plan images + SVG | CC BY-NC-SA 4.0 | ~5,000 | No (Zenodo) | NON-COMMERCIAL |
| LSAA | facade/window/door crops | CC BY-NC-SA 4.0 | 199,723 | No (Google Drive) | NON-COMMERCIAL |
| CMP Facade | facades | CC BY-SA 3.0 | 606 | No (university server) | share-alike |
| LabelMeFacade | facades | research/non-commercial | 100 train + 845 test | unclear | NON-COMMERCIAL |
| HABS (Library of Congress) | plans, elevations, sections | US Gov works, per-item | 581,000+ drawings | No | check each item |
| Kenney Furniture Kit | 3D furniture | CC0 | 140 | indirectly | kenney.nl itself not GH |
| Sweet Home 3D libraries | doors, windows, furniture | Free Art Licence / CC BY / CC0 | ~1,500 models | No (SourceForge) | |

Floor plans
- ResPlan: 17,000 residential plans; data CC BY 4.0, code MIT; file `ResPlan.zip` (contains `ResPlan.pkl`, geometry only) committed in the repo main branch; size not stated; also on Kaggle with graph data — [m-agour/ResPlan](https://github.com/m-agour/ResPlan). Direct URL (inferred): https://github.com/m-agour/ResPlan/raw/main/ResPlan.zip . Splits 13,053 / 1,632 / 1,632 plus 683 augmented plans — same source. Paper: [arXiv 2508.14006](https://arxiv.org/html/2508.14006v1)
- HouseExpo: 35,126 2D floor plans, 252,550 rooms, `json.tar.gz` in the repo, MIT link shown, built on SUNCG; size not stated — [TeaganLi/HouseExpo](https://github.com/TeaganLi/HouseExpo)
- Modified Swiss Dwellings: CC BY 4.0, code at github.com/caspervanengelenburg/msd — [awesome-bim-datasets](https://github.com/nbharathik/awesome-bim-datasets); data record at [4TU](https://doi.org/10.4121/e1d89cb5-6872-48fc-be63-aadd687ee6f9) (not GitHub); paper [arXiv 2407.10121](https://arxiv.org/pdf/2407.10121)
- CubiCasa5k: `cubicasa5k.zip`, 5.5 GB, CC BY-NC-SA 4.0 (NON-COMMERCIAL) — [Zenodo 2613548](https://zenodo.org/record/2613548); about 5,000 plans with 80+ object categories — [GitHub page](https://github.com/cubicasa/cubicasa5k)
- Other entries from the curated list (not individually verified): ArchCAD-400K CC BY-NC 4.0, Tell2Design CC BY-NC 4.0, ZInD non-commercial agreement; MLSTRUCT-FP, R2V and Rent3D++ have no licence specified — [awesome-bim-datasets](https://github.com/nbharathik/awesome-bim-datasets)
- WAFFLE (floor plans from Wikimedia; per-image licences vary): data on SharePoint/OneDrive, not GitHub — [TAU-VAILab/WAFFLE](https://github.com/TAU-VAILab/WAFFLE), [awesome-bim-datasets](https://github.com/nbharathik/awesome-bim-datasets)

Facades / elevations
- CMP Facade Database: 378 base + 228 extended = 606 rectified facades, 12 classes (facade, molding, cornice, pillar, window, door, sill, blind, balcony, shop, deco, background), CC BY-SA (3.0 badge). Files `CMP_facade_DB_base.zip` (https://cmp.felk.cvut.cz/~tylecr1/facade/CMP_facade_DB_base.zip) and `CMP_facade_DB_extended.zip` (https://cmp.felk.cvut.cz/~tylecr1/facade/CMP_facade_DB_extended.zip); sizes not listed. NOT on GitHub — [CMP page](https://cmp.felk.cvut.cz/~tylecr1/facade/)
- A Hugging Face mirror (606 rows) labels CMP as "MIT", which conflicts with the authors' CC BY-SA; use the authors' licence. Hugging Face is not reachable by the build machine — [Xpitfire/cmp_facade](https://huggingface.co/datasets/Xpitfire/cmp_facade)
- LabelMeFacade: 100 training + 845 testing images, "non-commercial and research experiments" only; the GitHub page lists an `images/` folder but presence of files could not be confirmed — [sentientmachine/labelmefacade](https://github.com/sentientmachine/labelmefacade); upstream [Uni Jena](https://inf-cv.uni-jena.de/?p=2842); another repo cvjena/labelmefacade is referenced by [relatedrepos](https://relatedrepos.com/gh/cvjena/labelmefacade)
- LSAA: 199,723 facade images (windows, doors, balconies with attributes), CC BY-NC-SA 4.0 (NON-COMMERCIAL), downloads on Google Drive — [ZPdesu/lsaa-dataset](https://github.com/ZPdesu/lsaa-dataset)
- ZAHA: CC0 facade point clouds (about 601M labelled points, Munich laser scans), github.com/OloOcki/zaha. Point clouds, not drawings; hosting of data not checked — [awesome-bim-datasets](https://github.com/nbharathik/awesome-bim-datasets)

Openings (windows / doors)
- Perdaw (Plan, Elevation Representations of Doors and Windows): 28,800 images, 40 classes, 720 per class, MIT; files `original_3d_objects_revit.zip`, `initial_2d_images_of_objects.zip`, `perdaw_object_view_split.zip`, `other_splits.zip`; sizes not given; in the GitHub repo and on Zenodo 10.5281/zenodo.10823907 — [alexandru-filip/perdaw-dataset](https://github.com/alexandru-filip/perdaw-dataset)
- openPlan3D code draws single, double, sliding, pocket, bi-fold and French doors; casement, bay and picture windows; straight, L and U stairs (MIT, reusable logic) — [laanlabs/openPlan3D](https://github.com/laanlabs/openPlan3D)

Sections
- Only the shengyustudio set (22 section symbols, below) and HABS drawings were found with section content. No open dataset of house sections was found.

Furniture / sanitary symbols
- shengyustudio/floor-plan-symbols: 184 SVGs (117 plan, 25 elevation, 22 section, 20 axonometric), real size (1 unit about 1 cm), paths `svg/<category>/<slug>.svg`, index `symbols.json`. Terms: free in own drawings incl. commercial without credit; if built into an app as a symbol set, a visible link to getjotjam.com is required; no resale/redistribution as a collection. No npm package mentioned — [README](https://raw.githubusercontent.com/shengyustudio/floor-plan-symbols/main/README.md), [repo](https://github.com/shengyustudio/floor-plan-symbols). FLAG: custom restrictive licence; do not vendor it into a redistributed library without accepting these terms.
- openPlan3D: MIT repo; catalog of living, bedroom, kitchen, bathroom, dining, office, outdoor items with 3D models; inventory in `src/lib/utils/furnitureCatalog.ts` — [repo](https://github.com/laanlabs/openPlan3D). Its `MODEL_SOURCES.md` lists Kenney CC0 kits (Furniture 140, GLB included), Quaternius CC0 packs (Ultimate Furniture 20, House Interior 123) and Poly.pizza models (mostly CC BY 3.0, check each) — [MODEL_SOURCES.md](https://github.com/laanlabs/openPlan3D/blob/main/MODEL_SOURCES.md). That file is a research list; it is not proof that every listed pack is in the repo.
- Kenney Furniture Kit: CC0, 140 files — [kenney.nl](https://kenney.nl/assets/furniture-kit) (not GH). A GitHub mirror of Kenney assets exists, contents unchecked — [ETdoFresh/kenney.nl](https://github.com/ETdoFresh/kenney.nl)
- Sweet Home 3D libraries v1.9.3 (SourceForge only, not GH) — [import-models page](https://www.sweethome3d.com/import-models/). Files under https://sourceforge.net/projects/sweethome3d/files/SweetHome3D-models/3DModels-1.9.3/ :
  - `3DModels-Contributions-1.9.3.zip` 29 MB, 511, Free Art Licence
  - `3DModels-LucaPresidente-1.9.3.zip` 3.7 MB, 64, Free Art Licence
  - `3DModels-Trees-1.9.3.zip` 6.7 MB, 10, Free Art Licence
  - `3DModels-Scopia-1.9.3.zip` 69.5 MB, 500, CC BY
  - `3DModels-KatorLegaz-1.9.3.zip` 8.9 MB, 90, CC BY
  - `3DModels-BlendSwap-CC-0-1.9.3.zip` 23.8 MB, 175, public domain
  - `3DModels-BlendSwap-CC-BY-1.9.3.zip` 23.9 MB, 135, CC BY
  - `3DModels-Reallusion-1.9.3.zip` 10.7 MB, 25 (people), CC BY
- Related code projects seen in search, licences/content not verified: [ArchLang](https://github.com/ChanMeng666/archlang) (described as MIT, plan-as-code to SVG/DXF/PDF), [arch-symbols-mcp](https://github.com/timwong04022-droid/arch-symbols-mcp) (parametric SVG symbols), [arcada](https://github.com/TechSeeDev/arcada), jsDelivr npm packages [floor-plan-svg](https://www.jsdelivr.com/package/npm/floor-plan-svg) and [cc-floor-plan](https://www.jsdelivr.com/package/npm/cc-floor-plan)

BIM / IFC houses
- buildingSMART Community Sample Test Files: CC BY 4.0; folders IFC 2x3, IFC 4, IFC 4.3 — [repo](https://github.com/buildingsmart-community/Community-Sample-Test-Files)
- A third-party licence audit states: Duplex (`Duplex_A_20110907.ifc`) is CC BY 4.0 in that repo (credit "BSI (2020) Duplex Apartment Test Files, buildingSMART International"); Schependomlaan is CC BY 4.0 (buildingSMART Sample-Test-Files); FZK house is CC BY 4.0 as listed by ifc-bench (Hugging Face); DigitalHub is MIT; Autodesk Snowdon-derived samples are CC BY-NC-SA 3.0; BIMserver.org models are GPL v3; West Riverside Hospital has no clear licence — [ara3d ticket TKT-144](https://github.com/ara3d/bim-open-toolkit/blob/main/tickets/TKT-144-sample-model-redistribution.md)
- KIT originals (IFC4, ArchiCAD 20): `AC20-FZK-Haus.ifc` http://www.ifcwiki.org/images/e/e3/AC20-FZK-Haus.ifc ; `AC20-Institute-Var-2.ifc` http://www.ifcwiki.org/images/9/98/AC20-Institute-Var-2.ifc ; `AC-20-Smiley-West-10-Bldg.zip` (terraced houses) http://www.ifcwiki.org/images/c/c8/AC-20-Smiley-West-10-Bldg.zip ; "for unrestricted use", cite IAI/KIT; no named licence; not GH — [IfcWiki](https://www.ifcwiki.org/index.php?title=KIT_IFC_Examples)
- GNI-BIM-Dataset: 224 IFC models (208 in `IFC-models/2025_BIMfundamentals/`, 16 in `IFC-models/2026_BIMprojects/`), data CC BY 4.0, scripts MIT; download also via Zenodo 10.5281/zenodo.19722011; one file is 536 MB — [repo](https://github.com/ZijianWang-ZW/GNI-BIM-Dataset)
- ResBIM: MIT, synthetic residential Revit + IFC, 1000+ models (~7 GB), 100-model subset (~700 MB), but data on Google Drive (not GH) — [repo](https://github.com/RogerLiang0725/ResBIM)
- youshengCode/IfcSampleFiles has `Ifc4_SampleHouse.ifc`, `Ifc2x3_Duplex_Architecture.ifc`, etc. FLAG: no licence stated — [repo](https://github.com/youshengCode/IfcSampleFiles)
- viktor-platform/ifc-sample-models: 5 multi-storey models, no licence (FLAG), not houses — [repo](https://github.com/viktor-platform/ifc-sample-models)
- Other index: [BIMData IFC files list](https://github.com/bimdata/BIMData-Research-and-Development/blob/master/pages/IFC_FILES.md) (licences vary)

Public-domain drawings (not GH)
- HABS/HAER/HALS holds more than 581,000 measured drawings — [LoC about page](https://www.loc.gov/collections/historic-american-buildings-landscapes-and-engineering-records/about-this-collection/)
- A sample item (14 measured drawings, image/PDF/TIFF) states: "No known restrictions on images made by the U.S. Government; images copied from other sources may be restricted." — [loc.gov/item/va0602](https://www.loc.gov/item/va0602/); rights page [114_habs](https://www.loc.gov/rr/print/res/114_habs.html)
- Wikimedia Commons categories: [Floor plans of houses](https://c.enwp.org/wiki/Category:Floor_plans_of_houses), [Architectural drawing sheets](https://c.enwp.org/wiki/Category:Architectural_drawing_sheets), [HABS](https://www.Wikipedia.org/wiki/Category:Historic_American_Buildings_Survey) (search-result links, pages not opened; licence is per file)

Textures
- [Poly Haven](https://polyhaven.com/license) and [ambientCG](https://ambientcg.com) are the usual CC0 sources (licence pages appeared in search, not opened here). [pmndrs/assets](https://github.com/pmndrs/assets) is a GitHub/npm asset package (contents and licences not checked).

### Inferences
- Priority for the build machine: (1) ResPlan for plan learning/inspiration, (2) Perdaw for openings, (3) Duplex + GNI for IFC, (4) openPlan3D for MIT code and CC0 furniture, (5) shengyu symbols only if its terms are acceptable. Alternatively draw own symbols as parametric Rust code, which avoids all licence issues.
- Facade/elevation/section inspiration for the software can be generated procedurally from ResPlan plans plus openings; photographic facades would need the user to download CMP or HABS on another machine.
- CC BY and MIT require attribution: ship a NOTICE/CREDITS file.
- Most large datasets reflect non-African housing (ResPlan/HouseExpo are not Mozambican typologies); treat as geometric inspiration, not as norms.

### Gaps
- File sizes unknown for ResPlan.zip, Perdaw zips, HouseExpo json.tar.gz, CMP zips, GNI folders.
- Perdaw: not confirmed that the large zips are physically in the repo (vs. only Zenodo); check for Git LFS.
- eTRIMS and ECP facade datasets: no licence or usable mirror found.
- No CC-licensed GitHub collection of complete house drawing sets (plan + elevation + section) was found.
- No npm/crates package with a verified CC0 architectural symbol library was found.
- cubicasa/ResPlan images are not "photographs"; there is no open curated "inspiration gallery" of African residential projects in these results.

## What free, legal dimensional/ergonomic data can replace Neufert?

### Takeaway
Use regulations rather than Neufert: Portugal's RGEU (same legal family as Mozambique's code) and DL 163/2006 for accessibility, the UK space standard (Open Government Licence) for areas and furniture-era minima, and UN-Habitat's tropical design guide for climate rules. Mozambique's own REGEU full text was not obtained from an official source.

### Cited Findings

Portugal RGEU (DL 38382/1951), text copy at [Técnico Lisboa](https://fenix.tecnico.ulisboa.pt/downloadFile/282093452092527/RGEU.pdf); official consolidated page [Diário da República](https://diariodarepublica.pt/dr/legislacao-consolidada/decreto-lei/1951-120610500):
- Stairs flight width: 0.80 m single-family; 0.90 m multi-family up to 2 floors or 4 dwellings; 1.10 m above that; 1.40 m for bodies over 30 m. Landings 1.10 / 1.40 / 1.50 m.
- Steps: tread >= 0.25 m, riser <= 0.193 m; 3-5 floors without lift: tread >= 0.28 m, riser <= 0.175 m.
- Lift required when top habitable floor is above 11.5 m.
- Housing floor-to-floor >= 2.70 m, clear height >= 2.40 m; corridors and bathrooms may be 2.20 m.
- Gross dwelling area: T0 35, T1 52, T2 72, T3 91, T4 105, T5 122, T6 134 m2; above T6, 1.6 x habitable area.
- Bathrooms: 3.5 m2 (T0-T2); 4.5 m2 in two spaces (T3-T4); 6 m2 (T5+).
- Room shape: below 9.5 m2 minimum side 2.10 m; 9.5-15 m2 must contain a 2.40 m or 2.70 m circle; above 15 m2 length <= 2 x width.
- Corridors >= 1.10 m (secondary up to 1.50 m long: 0.90 m).
- Windows: total opening area >= 1/10 of room floor area, minimum 1.08 m2 (rough opening).
- Art. 66 room-area table was corrupted in the fetched copy: values NOT captured.
- Status: declared revoked by art. 25(1) of DL 10/2024 but revocation only takes effect when a new building technical regulation is published; still in force as of 15 Sep 2026; arts. 9, 10, 165-168 already revoked — [AC Arquitetos](https://www.ac-arquitetos.com/post/rgeu-ainda-em-vigor-a-revogacao-anunciada-que-ainda-nao-aconteceu) (secondary source)

Accessibility, Portugal DL 163/2006, section 3.3 dwellings — [annex copy, Univ. Évora](https://rdpc.uevora.pt/bitstream/10174/11734/6/Anexo%202_Decreto-Lei%20n.%c2%ba%20163_2006.pdf); [official page](https://diariodarepublica.pt/dr/legislacao-consolidada/decreto-lei/2006-108253479) (JavaScript needed):
- Door clear width >= 0.77 m.
- Corridors >= 1.10 m; short stretches 0.90 m if <= 1.5 m long with no side doors.
- Kitchen: 360 degree turning space after counters (plinth may intrude 0.1 m each side); >= 1.20 m between counters or counter and wall.
- At least one bathroom with basin, WC, bidet, bath (0.8 x 0.8 m shower allowed if space for future bath kept).
- Stairs (where no ramp/lift) >= 1.0 m wide; landings >= 1.2 m deep. Ramps may be 0.9 m wide; max 6% for rise <= 0.6 m (run <= 10 m), 8% for rise <= 0.4 m (run <= 5 m).

UK Nationally Described Space Standard, Open Government Licence v3.0 — [gov.uk](https://www.gov.uk/government/publications/technical-housing-standards-nationally-described-space-standard/technical-housing-standards-nationally-described-space-standard):
- Single bedroom >= 7.5 m2 and >= 2.15 m wide; double >= 11.5 m2; main double >= 2.75 m wide, others >= 2.55 m.
- Ceiling >= 2.3 m over 75% of internal area.
- Gross internal area, 1 storey (m2): 1b1p 39 (37 with shower), 1b2p 50, 2b3p 61, 2b4p 70, 3b4p 74, 3b5p 86, 3b6p 95, 4b5p 90, 4b6p 99, 4b7p 108, 4b8p 117. Two storey: 1b2p 58, 2b3p 70, 2b4p 79, 3b4p 84, 3b5p 93, 3b6p 102.
- Built-in storage 1.0 to 4.0 m2 by dwelling size.

Mozambique
- Decreto 53/2008 (BR n.º 52, 30 Dec 2008) approves the accessibility regulation for people with disabilities/reduced mobility, with technical specifications — [LexLink summary](https://www.lexlink.eu/conteudo/mocambique/ia-serie/124758/decreto-no-532008/20525/por-tipo-de-documentolegal). A Boletim PDF copy appears at [fe.itcom.co.mz](https://fe.itcom.co.mz/storage/app/uploads/public/64d/a16/772/64da167726ebb726406926.pdf) (could not be fetched: robots.txt unreachable).
- The Mozambican REGEU is referenced as Diploma Legislativo n.º 1976; only user-upload copies were found ([Studocu](https://www.studocu.com/row/document/universidade-lurio/engenharia-geologica/7-regulamento-geral-de-edificacoes-urbanas/31777590), [Scribd](https://pt.scribd.com/document/353401308/RGEU-Regulamento-Geral-Das-Edificacoes-Urbanas)). Unofficial; verify which text they are.
- UN-Habitat Mozambique housing profile — [PDF](https://unhabitat.org/sites/default/files/documents/2019-05/housing_profile_mozambique_pt.pdf) (not opened)

Tropical / African design guidance
- UN-Habitat "Sustainable Building Design for Zimbabwe" (foreword June 2026): "All rights reserved", excerpts may be reproduced with source indicated, so cite values, do not redistribute the PDF — [PDF](https://unhabitat.org/sites/default/files/2026/11/sustainable_building_design.pdf)
- From a middle portion of it: ventilation flow Q = K·A·v with K = 0.6 (wind 0-30 degrees to opening), 0.3 (45 degrees or more); outlets ideally >= inlets; indoor air speed usually < 1 m/s; spacing about 7 x building height (in line) or 3 x (staggered); minimise east/west facades, elongate east-west in the tropics, avoid west-facing bedrooms in warm humid climates — same [PDF](https://unhabitat.org/sites/default/files/2026/11/sustainable_building_design.pdf)
- "Sustainable Building Design for Tropical Climates" handbook (EU-funded, Politecnico di Milano repository) — [PDF](https://re.public.polimi.it/retrieve/e0c31c08-33d0-4599-e053-1705fe0aef77/Handbook%20Sustainable%20Building%20Design%20for%20Tropical%20Climates.pdf) (not opened; licence unchecked)

### Inferences
- Dimensions taken from legal texts can be encoded as rule tables in software; cite the article for each rule. (Whether legal texts are free of copyright in each country was not researched.)
- These cover minima, not Neufert's furniture footprints and clearances; furniture sizes can be taken from the real-size symbol/3D libraries above.
- The Zimbabwe guide's climate is highland/inland in part; apply hot-humid advice for coastal Mozambique with care.
- Use a configurable rule set (MZ / PT / UK) and show the source of each limit, since the Portuguese rules are not automatically binding in Mozambique.

### Gaps
- Mozambique REGEU official text and its minimum areas/heights: not obtained.
- Decreto 53/2008 numeric dimensions: not read.
- RGEU art. 66 room-area table: not captured (official page or http://www.oasrn.org/upload/apoio/legislacao/pdf/rgeu.pdf, which failed to fetch).
- Only the first 100k characters of the DL 163 annex and RGEU copy, and two windows of the UN-Habitat guide, were read.
- ADA 2010 Standards and UK Approved Documents (likely further free sources) were not verified.
