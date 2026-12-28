//! Exportação IFC4 (ficheiro STEP): arquitectura e estrutura como sólidos, para Revit, ArchiCAD, BlenderBIM.
use crate::comum::div;
use crate::estrutura::{Estrutura, PILAR_H};
use crate::escada::PISO;
use crate::{fechada, segmento, Projecto};

const P: f64 = 0.3; // soco
const H: f64 = 2.8; // pé-direito
const PAR: f64 = 0.15;

struct Step { linhas: Vec<String>, guid: u64 }
impl Step {
    fn add(&mut self, s: String) -> usize { self.linhas.push(s); self.linhas.len() }
    /// GlobalId de 22 caracteres, determinístico.
    fn guid(&mut self) -> String {
        const A: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz_$";
        self.guid += 1;
        let mut v = self.guid;
        let mut s = [b'0'; 22];
        for i in (1..22).rev() { s[i] = A[(v % 64) as usize]; v /= 64; }
        String::from_utf8(s.to_vec()).unwrap()
    }
    fn ponto(&mut self, c: &[f64]) -> usize { let t: Vec<String> = c.iter().map(|&v| num(v)).collect(); self.add(format!("IFCCARTESIANPOINT(({}))", t.join(","))) }
}
fn num(v: f64) -> String { let s = format!("{v:.4}"); s.trim_end_matches('0').to_string() }
/// Texto STEP: os caracteres fora do ASCII vão em \X2\....\X0\.
fn txt(s: &str) -> String {
    let mut r = String::from("'");
    for ch in s.chars() {
        match ch { '\'' => r.push_str("''"), '\\' => r.push_str("\\\\"), ' '..='~' => r.push(ch),
            _ => { let mut u = [0u16; 2]; r.push_str("\\X2\\"); for c in ch.encode_utf16(&mut u) { r.push_str(&format!("{c:04X}")); } r.push_str("\\X0\\"); } }
    }
    r.push('\'');
    r
}
/// Caixa alinhada com os eixos: x0, x1, y0, y1, z0, z1.
type Cx = [f64; 6];

struct Modelo { s: Step, ctx: usize, origem: usize, dono: String, eixo: usize }
impl Modelo {
    fn forma(&mut self, c: Cx) -> usize {
        let (l, p, h) = (c[1] - c[0], c[3] - c[2], c[5] - c[4]);
        let o2 = self.s.ponto(&[0.0, 0.0]);
        let pos2 = self.s.add(format!("IFCAXIS2PLACEMENT2D(#{o2},$)"));
        let perfil = self.s.add(format!("IFCRECTANGLEPROFILEDEF(.AREA.,$,#{pos2},{},{})", num(l), num(p)));
        let o = self.s.ponto(&[(c[0] + c[1]) / 2.0, (c[2] + c[3]) / 2.0, c[4]]);
        let pos = self.s.add(format!("IFCAXIS2PLACEMENT3D(#{o},$,$)"));
        let solido = self.s.add(format!("IFCEXTRUDEDAREASOLID(#{perfil},#{pos},#{},{})", self.eixo, num(h)));
        let rep = self.s.add(format!("IFCSHAPEREPRESENTATION(#{},'Body','SweptSolid',(#{solido}))", self.ctx));
        self.s.add(format!("IFCPRODUCTDEFINITIONSHAPE($,$,(#{rep}))"))
    }
    /// Elemento com geometria; `extra` são os atributos a seguir a Tag.
    fn elemento(&mut self, classe: &str, nome: &str, c: Cx, extra: &str) -> usize {
        let forma = self.forma(c);
        let loc = self.s.add(format!("IFCLOCALPLACEMENT($,#{})", self.origem));
        let g = self.s.guid();
        self.s.add(format!("{classe}('{g}',{},{},$,$,#{loc},#{forma},${extra})", self.dono, txt(nome)))
    }
    fn relacao(&mut self, classe: &str, corpo: String) { let g = self.s.guid(); let d = self.dono.clone(); self.s.add(format!("{classe}('{g}',{d},$,$,{corpo})")); }
}
fn refs(v: &[usize]) -> String { v.iter().map(|i| format!("#{i}")).collect::<Vec<_>>().join(",") }

/// Junta intervalos sobrepostos ou encostados.
fn unir(mut v: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut r: Vec<(f64, f64)> = Vec::new();
    for (a, b) in v { match r.last_mut() { Some(u) if a <= u.1 + 0.01 => u.1 = u.1.max(b), _ => r.push((a, b)) } }
    r
}

pub fn exportar(p: &Projecto, e: &Estrutura) -> String {
    let mut s = Step { linhas: Vec::new(), guid: 0 };
    let pessoa = s.add("IFCPERSON($,'-',$,$,$,$,$,$)".into());
    let org = s.add("IFCORGANIZATION($,'planta',$,$,$)".into());
    let po = s.add(format!("IFCPERSONANDORGANIZATION(#{pessoa},#{org},$)"));
    let app = s.add(format!("IFCAPPLICATION(#{org},'1','Motor planta','planta')"));
    let dono = s.add(format!("IFCOWNERHISTORY(#{po},#{app},$,.NOCHANGE.,$,$,$,0)"));
    let comprimento = s.add("IFCSIUNIT(*,.LENGTHUNIT.,$,.METRE.)".into());
    let area = s.add("IFCSIUNIT(*,.AREAUNIT.,$,.SQUARE_METRE.)".into());
    let volume = s.add("IFCSIUNIT(*,.VOLUMEUNIT.,$,.CUBIC_METRE.)".into());
    let angulo = s.add("IFCSIUNIT(*,.PLANEANGLEUNIT.,$,.RADIAN.)".into());
    let unidades = s.add(format!("IFCUNITASSIGNMENT((#{comprimento},#{area},#{volume},#{angulo}))"));
    let zero = s.ponto(&[0.0, 0.0, 0.0]);
    let origem = s.add(format!("IFCAXIS2PLACEMENT3D(#{zero},$,$)"));
    let eixo = s.add("IFCDIRECTION((0.,0.,1.))".into());
    let ctx = s.add(format!("IFCGEOMETRICREPRESENTATIONCONTEXT($,'Model',3,1.E-05,#{origem},$)"));
    let g = s.guid();
    let projecto = s.add(format!("IFCPROJECT('{g}',#{dono},{},$,$,$,$,(#{ctx}),#{unidades})", txt(&p.nome)));
    let mut m = Modelo { s, ctx, origem, dono: format!("#{dono}"), eixo };

    let lugar = |m: &mut Modelo, classe: &str, nome: &str, extra: &str| { let loc = m.s.add(format!("IFCLOCALPLACEMENT($,#{})", m.origem)); let g = m.s.guid(); let d = m.dono.clone(); m.s.add(format!("{classe}('{g}',{d},{},$,$,#{loc},$,$,.ELEMENT.{extra})", txt(nome))) };
    let terreno = lugar(&mut m, "IFCSITE", "Terreno", ",$,$,$,$,$");
    let edificio = lugar(&mut m, "IFCBUILDING", "Habitação", ",$,$,$");
    m.relacao("IFCRELAGGREGATES", format!("#{projecto},(#{terreno})"));
    m.relacao("IFCRELAGGREGATES", format!("#{terreno},(#{edificio})"));

    let pisos = p.pisos_todos();
    // cota do topo da laje de cada nível e da face superior das sapatas
    let laje_topo = |k: usize| P + H + 0.2 + PISO * k as f64;
    let base = laje_topo(0) - PILAR_H;

    let g_fund = lugar(&mut m, "IFCBUILDINGSTOREY", "Fundações", &format!(",{}", num(base)));
    let mut andares = vec![g_fund];
    let mut fund = Vec::new();
    for (i, q) in e.pilares.iter().enumerate() {
        if q.conj.is_none() {
            let a = q.sapata / 2.0;
            fund.push(m.elemento("IFCFOOTING", &format!("S{}", i + 1), [q.x - a, q.x + a, q.y - a, q.y + a, base - q.hs, base], ",.PAD_FOOTING."));
        }
    }
    for (i, c) in e.conjuntas.iter().enumerate() { fund.push(m.elemento("IFCFOOTING", &format!("SC{}", i + 1), [c.x0, c.x1, c.y0, c.y1, base - c.h, base], ",.STRIP_FOOTING.")); }
    for (i, v) in e.fund.iter().enumerate() {
        let (a, b) = (&e.pilares[v.a], &e.pilares[v.b]);
        let caixa = [a.x.min(b.x) - 0.1, a.x.max(b.x) + 0.1, a.y.min(b.y) - 0.1, a.y.max(b.y) + 0.1, base, base + v.h];
        fund.push(m.elemento("IFCBEAM", &format!("VF{}", i + 1), caixa, ",.BEAM."));
    }
    if !fund.is_empty() { m.relacao("IFCRELCONTAINEDINSPATIALSTRUCTURE", format!("({}),#{g_fund}", refs(&fund))); }

    for (k, piso) in pisos.iter().enumerate() {
        let zb = P + PISO * k as f64;
        let andar = lugar(&mut m, "IFCBUILDINGSTOREY", &crate::nome_piso(k), &format!(",{}", num(zb)));
        andares.push(andar);
        let mut dentro: Vec<usize> = Vec::new();
        // paredes: os lados das divisões fechadas, unidos por alinhamento
        let mut linhas: Vec<(bool, f64, Vec<(f64, f64)>)> = Vec::new();
        for d in piso.divisoes.iter().filter(|d| fechada(d)) {
            for (vert, pos, a, b) in [(false, d.y, d.x, d.x + d.l), (false, d.y + d.p, d.x, d.x + d.l), (true, d.x, d.y, d.y + d.p), (true, d.x + d.l, d.y, d.y + d.p)] {
                match linhas.iter_mut().find(|l| l.0 == vert && (l.1 - pos).abs() < 0.01) { Some(l) => l.2.push((a, b)), None => linhas.push((vert, pos, vec![(a, b)])) }
            }
        }
        let mut paredes: Vec<(usize, bool, f64, f64, f64)> = Vec::new();
        for (vert, pos, v) in linhas {
            for (a, b) in unir(v) {
                let (u0, u1, f0, f1) = (a - PAR / 2.0, b + PAR / 2.0, pos - PAR / 2.0, pos + PAR / 2.0);
                let c = if vert { [f0, f1, u0, u1, zb, zb + H] } else { [u0, u1, f0, f1, zb, zb + H] };
                let w = m.elemento("IFCWALL", &format!("Parede {}", paredes.len() + 1), c, ",.STANDARD.");
                paredes.push((w, vert, pos, a, b));
                dentro.push(w);
            }
        }
        // vãos com porta ou janela
        let vaos = piso.janelas.iter().map(|j| (&j.de, &j.lado, j.pos, j.largura, false)).chain(piso.portas.iter().map(|q| (&q.de, &q.lado, q.pos, q.largura, true)));
        for (n, (de, lado, u, larg, porta)) in vaos.enumerate() {
            let o = div(piso, de);
            let Some(sg) = segmento(o, lado, u, larg) else { continue };
            let vert = (sg.0 - sg.2).abs() < 1e-6;
            let (pos, a, b) = if vert { (sg.0, sg.1, sg.3) } else { (sg.1, sg.0, sg.2) };
            let Some(&(parede, ..)) = paredes.iter().find(|w| w.1 == vert && (w.2 - pos).abs() < 0.01 && a >= w.3 - 0.01 && b <= w.4 + 0.01) else { continue };
            let z0 = zb + if porta { 0.0 } else if o.tipo == "wc" { 1.6 } else { 1.0 };
            let z1 = zb + 2.2;
            let caixa = |e: f64| if vert { [pos - e, pos + e, a, b, z0, z1] } else { [a, b, pos - e, pos + e, z0, z1] };
            let nome = format!("{} {}", if porta { "Porta" } else { "Janela" }, n + 1);
            let vao = m.elemento("IFCOPENINGELEMENT", &nome, caixa(PAR / 2.0 + 0.01), ",.OPENING.");
            let folha = if porta { m.elemento("IFCDOOR", &nome, caixa(0.02), &format!(",{},{},.DOOR.,$,$", num(z1 - z0), num(larg))) }
                else { m.elemento("IFCWINDOW", &nome, caixa(0.02), &format!(",{},{},.WINDOW.,$,$", num(z1 - z0), num(larg))) };
            m.relacao("IFCRELVOIDSELEMENT", format!("#{parede},#{vao}"));
            m.relacao("IFCRELFILLSELEMENT", format!("#{vao},#{folha}"));
            dentro.push(folha);
        }
        // compartimentos
        let mut espacos = Vec::new();
        for d in &piso.divisoes {
            let forma = m.forma([d.x + PAR / 2.0, d.x + d.l - PAR / 2.0, d.y + PAR / 2.0, d.y + d.p - PAR / 2.0, zb, zb + H]);
            let loc = m.s.add(format!("IFCLOCALPLACEMENT($,#{})", m.origem));
            let g = m.s.guid();
            let dn = m.dono.clone();
            espacos.push(m.s.add(format!("IFCSPACE('{g}',{dn},{},$,$,#{loc},#{forma},$,.ELEMENT.,.SPACE.,$)", txt(&d.nome))));
        }
        // estrutura do nível: laje, vigas e os pilares que o atravessam
        let topo = laje_topo(k);
        for (i, l) in e.lajes.iter().enumerate().filter(|l| l.1.nivel == k) { dentro.push(m.elemento("IFCSLAB", &format!("L{}", i + 1), [l.x0, l.x1, l.y0, l.y1, topo - l.h, topo], ",.FLOOR.")); }
        for (i, v) in e.vigas.iter().enumerate().filter(|v| v.1.nivel == k) {
            let (a, b) = (&e.pilares[v.a], &e.pilares[v.b]);
            let caixa = [a.x.min(b.x) - 0.1, a.x.max(b.x) + 0.1, a.y.min(b.y) - 0.1, a.y.max(b.y) + 0.1, topo - v.h, topo];
            dentro.push(m.elemento("IFCBEAM", &format!("V{}", i + 1), caixa, ",.BEAM."));
        }
        for (i, q) in e.pilares.iter().enumerate() {
            let z0 = if k == 0 { base } else { laje_topo(k - 1) };
            if base + q.altura > z0 + 0.1 { let a = q.lado / 2.0; dentro.push(m.elemento("IFCCOLUMN", &format!("P{}", i + 1), [q.x - a, q.x + a, q.y - a, q.y + a, z0, topo.min(base + q.altura)], ",.COLUMN.")); }
        }
        m.relacao("IFCRELCONTAINEDINSPATIALSTRUCTURE", format!("({}),#{andar}", refs(&dentro)));
        if !espacos.is_empty() { m.relacao("IFCRELAGGREGATES", format!("#{andar},({})", refs(&espacos))); }
    }
    m.relacao("IFCRELAGGREGATES", format!("#{edificio},({})", refs(&andares)));

    let mut r = String::from("ISO-10303-21;\nHEADER;\nFILE_DESCRIPTION(('ViewDefinition [ReferenceView_V1.2]'),'2;1');\nFILE_NAME('projecto.ifc','',(''),(''),'planta','planta','');\nFILE_SCHEMA(('IFC4'));\nENDSEC;\nDATA;\n");
    for (i, l) in m.s.linhas.iter().enumerate() { r.push_str(&format!("#{}={l};\n", i + 1)); }
    r.push_str("ENDSEC;\nEND-ISO-10303-21;\n");
    r
}
