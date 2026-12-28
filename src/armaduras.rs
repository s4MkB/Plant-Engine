//! Mapa de armaduras e desenhos de pormenor.
use crate::estrutura::Estrutura;
use crate::verif::{amarracao, emenda};
use std::fmt::Write;

pub struct Barra { pub elem: &'static str, pub ref_: String, pub tipo: &'static str, pub fi: u32, pub n: u32, pub comp: f64 }
impl Barra { pub fn kg(&self) -> f64 { (self.fi * self.fi) as f64 / 162.0 * self.n as f64 * self.comp } }

fn n2(v: f64) -> String { format!("{v:.2}").replace('.', ",") }
fn conta(comp: f64, s: f64) -> u32 { (comp / s).floor() as u32 + 1 }

pub fn mapa(e: &Estrutura) -> Vec<Barra> {
    let n = &e.norma;
    let c = e.recobrimento;
    let mut r = Vec::new();
    let mut b = |elem, ref_: String, tipo, fi, num: u32, comp: f64| r.push(Barra { elem, ref_, tipo, fi, n: num, comp });
    for (i, p) in e.pilares.iter().enumerate() {
        let s = format!("S{}", i + 1);
        if p.conj.is_none() { b("Sapatas", s, "malha nas 2 direcções", p.malha.0, 2 * conta(p.sapata - 0.1, p.malha.1), p.sapata - 0.1 + 0.3); }
        let id = format!("P{}", i + 1);
        b("Pilares", id.clone(), "longitudinal", p.barras.1, p.barras.0, p.altura + 0.25);
        b("Pilares", id.clone(), "arranque da sapata", p.barras.1, p.barras.0, emenda(n, p.barras.1) + p.hs + 0.15);
        b("Pilares", id, "cintas", p.cint_fi, conta(p.altura, p.cintas), 4.0 * (p.lado - 2.0 * c) + if p.curto.is_some() { 0.16 } else { 0.12 });
    }
    for (k, g) in e.conjuntas.iter().enumerate() {
        let (lx, ly) = (g.x1 - g.x0, g.y1 - g.y0);
        let (l, lb) = if g.ao_longo_x { (lx, ly) } else { (ly, lx) };
        let id = format!("SC{}", k + 1);
        b("Sapatas", id.clone(), "longitudinal inferior", g.inf.0, conta(lb - 0.1, g.inf.1), l - 0.1 + 0.3);
        b("Sapatas", id.clone(), "longitudinal superior", g.sup.0, conta(lb - 0.1, g.sup.1), l - 0.1 + 0.3);
        b("Sapatas", id, "transversal inferior", g.trans.0, conta(l - 0.1, g.trans.1), lb - 0.1 + 0.3);
    }
    for (i, v) in e.vigas.iter().enumerate() {
        let id = format!("V{}", i + 1);
        b("Vigas", id.clone(), "inferior", v.inf.1, v.inf.0, v.vao + 2.0 * amarracao(n, v.inf.1));
        b("Vigas", id.clone(), "superior", v.sup.1, v.sup.0, v.vao + 2.0 * amarracao(n, v.sup.1));
        b("Vigas", id.clone(), "estribos", 6, conta(v.vao, v.estribos), 2.0 * (0.20 - 2.0 * c) + 2.0 * (v.h - 2.0 * c) + 0.12);
    }
    for (i, v) in e.fund.iter().enumerate() {
        let id = format!("VF{}", i + 1);
        b("Vigas de fundação", id.clone(), "longitudinal (2 faces)", v.fi, 2 * v.n, v.vao + 2.0 * amarracao(n, v.fi));
        b("Vigas de fundação", id, "estribos", 6, conta(v.vao, 0.20), 2.0 * 0.14 + 2.0 * (v.h - 0.06) + 0.12);
    }
    for (i, l) in e.lajes.iter().enumerate() {
        let (x, y) = (l.x1 - l.x0, l.y1 - l.y0);
        let id = format!("L{}", i + 1);
        b("Lajes", id.clone(), "inferior x", l.esp.0 .0, conta(y, l.esp.0 .1), x + 0.10);
        b("Lajes", id.clone(), "inferior y", l.esp.1 .0, conta(x, l.esp.1 .1), y + 0.10);
        // superior: 0,3 do vão sobre cada bordo contínuo; 0,2 do vão nos bordos de extremidade
        for (k, (vao, ao_longo, m)) in [(x, y, l.sup.0), (x, y, l.sup.0), (y, x, l.sup.1), (y, x, l.sup.1)].into_iter().enumerate() {
            let (fi, s, comp) = if l.continua[k] { (m.0, m.1, 0.3 * vao) } else { (8, 0.20, 0.2 * vao) };
            let tipo = ["superior bordo esquerdo", "superior bordo direito", "superior bordo da frente", "superior bordo do fundo"][k];
            b("Lajes", id.clone(), tipo, fi, conta(ao_longo, s), comp + amarracao(n, fi));
        }
    }
    if let Some(x) = &e.sec {
        for (i, q) in x.lintels.iter().enumerate() {
            let id = format!("LT{}", i + 1);
            let k = q.quantos as u32;
            b("Lintéis", id.clone(), "inferior", q.fi, q.n * k, q.comp);
            b("Lintéis", id.clone(), "superior", 8, 2 * k, q.comp);
            b("Lintéis", id, "estribos", 6, conta(q.comp, 0.15) * k, 2.0 * (0.15 - 0.05) + 2.0 * (q.h - 0.05) + 0.12);
        }
        let p = &x.platibanda;
        b("Platibanda", "PL1".into(), "pilaretes, 4 varões", 8, 4 * p.pilaretes as u32, p.altura + 0.4);
        b("Platibanda", "PL2".into(), "cinta de coroamento", 8, 2, p.perimetro * 1.08);
        b("Platibanda", "PL3".into(), "cintas dos pilaretes", 6, (conta(p.altura, 0.20)) * p.pilaretes as u32, 4.0 * 0.10 + 0.12);
        b("Base do reservatório", "BR1".into(), "malha nas 2 direcções", 8, 2 * conta(x.reservatorio.lado - 0.1, 0.20), x.reservatorio.lado - 0.1);
    }
    if let Some(x) = &e.escada {
        for (r_, funcao, fi, qt, comp) in crate::escada_estrutura::ferros(x) { b("Escada", r_.into(), funcao, fi, qt, comp); }
    }
    r
}

pub fn csv(m: &[Barra]) -> String {
    let mut s = String::from("Elemento;Ref.;Posição;Diâmetro (mm);Quantidade;Comprimento (m);Peso (kg)\n");
    for b in m { let _ = writeln!(s, "{};{};{};{};{};{};{}", b.elem, b.ref_, b.tipo, b.fi, b.n, n2(b.comp), n2(b.kg())); }
    s
}

struct Pag { s: String, y: f64, cortes: Vec<f64> }
impl Pag {
    fn texto(&mut self, x: f64, y: f64, t: &str, tam: f64, forte: bool) {
        let _ = write!(self.s, r##"<text x="{x:.0}" y="{y:.0}" font-size="{tam}" fill="#111" font-weight="{}">{t}</text>"##, if forte { "bold" } else { "normal" });
    }
    fn linha(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, cor: &str, l: f64) {
        let _ = write!(self.s, r#"<line x1="{x1:.1}" y1="{y1:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{cor}" stroke-width="{l}"/>"#);
    }
    fn betao(&mut self, x: f64, y: f64, w: f64, h: f64) {
        let _ = write!(self.s, r##"<rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="#f4f4f4" stroke="#333" stroke-width="1.5"/>"##);
    }
    fn ponto(&mut self, x: f64, y: f64, fi: u32) { let _ = write!(self.s, r##"<circle cx="{x:.1}" cy="{y:.1}" r="{:.1}" fill="#c62828"/>"##, fi as f64 * 0.35); }
    /// Secção rectangular com varões em cima e em baixo.
    fn seccao(&mut self, x: f64, y: f64, b: f64, h: f64, c: f64, sup: (u32, u32), inf: (u32, u32)) {
        let k = 300.0;
        self.betao(x, y, b * k, h * k);
        let (cx, cy, w, a) = (x + c * k, y + c * k, (b - 2.0 * c) * k, (h - 2.0 * c) * k);
        let _ = write!(self.s, r##"<rect x="{cx:.1}" y="{cy:.1}" width="{w:.1}" height="{a:.1}" rx="4" fill="none" stroke="#1565c0" stroke-width="1.8"/>"##);
        for ((n, fi), py) in [(sup, cy + 5.0), (inf, cy + a - 5.0)] {
            for i in 0..n { self.ponto(cx + 6.0 + (w - 12.0) * i as f64 / (n.max(2) - 1) as f64, py, fi); }
        }
        self.texto(x + b * k + 8.0, y + 12.0, &format!("{}Ø{}", sup.0, sup.1), 12.0, false);
        self.texto(x + b * k + 8.0, y + h * k - 4.0, &format!("{}Ø{}", inf.0, inf.1), 12.0, false);
        self.texto(x, y + h * k + 16.0, &format!("{:.0}×{:.0}", b * 100.0, h * 100.0), 12.0, false);
    }
    fn fechar(self) -> String {
        format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="{h:.0}" font-family="DejaVu Sans, sans-serif"><rect width="100%" height="100%" fill="#fff"/>{}</svg>"##, self.s, h = self.y + 30.0)
    }
}

/// Folha de pormenores: um desenho por tipo de elemento igual.
pub fn pormenores(titulo: &str, e: &Estrutura) -> String {
    let c = e.recobrimento;
    let mut p = Pag { s: String::new(), y: 45.0, cortes: Vec::new() };
    p.texto(30.0, p.y, &format!("{titulo} · Pormenores de armaduras"), 24.0, true);
    p.texto(30.0, p.y + 26.0, &format!("Recobrimento {:.0} cm · estribos e cintas com ganchos a 135° · cotas em metros", c * 100.0), 13.0, false);
    p.y += 60.0;

    // vigas agrupadas por secção e armadura
    p.texto(30.0, p.y, "Vigas", 18.0, true);
    p.y += 20.0;
    let mut grupos: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, v) in e.vigas.iter().enumerate() {
        let k = format!("{:.0}{:?}{:?}{:.3}", v.h * 100.0, v.inf, v.sup, v.estribos);
        match grupos.iter_mut().find(|g| g.0 == k) { Some(g) => g.1.push(i), None => grupos.push((k, vec![i])) }
    }
    let lmax = e.vigas.iter().fold(1.0, |m, v| f64::max(m, v.vao));
    for (n, (_, g)) in grupos.iter().enumerate() {
        if n > 0 { p.cortes.push(p.y); }
        let v = &e.vigas[g[0]];
        let lista: Vec<String> = g.iter().map(|&i| format!("V{} ({} m)", i + 1, n2(e.vigas[i].vao))).collect();
        p.texto(30.0, p.y + 14.0, &lista.join(", "), 13.0, true);
        let (x0, y0, w, h) = (60.0, p.y + 36.0, 620.0 * v.vao / lmax, v.h * 180.0);
        p.betao(x0, y0, w, h);
        for x in [x0 - 12.0, x0 + w - 12.0] { p.betao(x, y0 + h, 24.0, 16.0); }
        for (py, gancho) in [(y0 + 7.0, 14.0), (y0 + h - 7.0, -14.0)] {
            p.linha(x0 - 8.0, py, x0 + w + 8.0, py, "#c62828", 2.4);
            p.linha(x0 - 8.0, py, x0 - 8.0, py + gancho, "#c62828", 2.4);
            p.linha(x0 + w + 8.0, py, x0 + w + 8.0, py + gancho, "#c62828", 2.4);
        }
        let ne = conta(v.vao, v.estribos);
        for i in 0..ne { let x = x0 + 4.0 + (w - 8.0) * i as f64 / (ne.max(2) - 1) as f64; p.linha(x, y0 + 4.0, x, y0 + h - 4.0, "#1565c0", 1.0); }
        p.texto(x0, y0 - 6.0, &format!("superior {}Ø{}", v.sup.0, v.sup.1), 12.0, false);
        p.texto(x0 + 30.0, y0 + h + 14.0, &format!("inferior {}Ø{} · estribos Ø6//{} · vão {}", v.inf.0, v.inf.1, n2(v.estribos), n2(v.vao)), 12.0, false);
        p.seccao(760.0, y0 - 14.0, 0.20, v.h, c, v.sup, v.inf);
        p.y += 36.0 + (h + 16.0).max(v.h * 300.0) + 24.0;
    }

    p.cortes.push(p.y - 6.0);
    p.texto(30.0, p.y + 10.0, "Pilares", 18.0, true);
    p.y += 30.0;
    let mut tipos: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, q) in e.pilares.iter().enumerate() {
        let k = format!("{:.0}{}{:.3}{}", q.lado * 100.0, q.barras.1, q.cintas, q.curto.is_some());
        match tipos.iter_mut().find(|g| g.0 == k) { Some(g) => g.1.push(i), None => tipos.push((k, vec![i])) }
    }
    let mut x = 40.0;
    for (_, g) in &tipos {
        let q = &e.pilares[g[0]];
        p.seccao(x, p.y, q.lado, q.lado, c, (2, q.barras.1), (2, q.barras.1));
        let ly = p.y + q.lado * 300.0;
        for (j, parte) in g.chunks(8).enumerate() { p.texto(x, ly + 34.0 + 14.0 * j as f64, &parte.iter().map(|i| format!("P{}", i + 1)).collect::<Vec<_>>().join(" "), 11.0, true); }
        let ly = ly + 14.0 * ((g.len() - 1) / 8) as f64;
        p.texto(x, ly + 50.0, &format!("cintas Ø{}//{}{}", q.cint_fi, n2(q.cintas), if q.curto.is_some() { " · PILAR CURTO" } else { "" }), 12.0, false);
        p.texto(x, ly + 66.0, &format!("emenda {} m", n2(emenda(&e.norma, q.barras.1))), 12.0, false);
        x += 320.0;
        if x > 700.0 { x = 40.0; p.y += 200.0; }
    }
    if x > 40.0 { p.y += 200.0; }

    p.cortes.push(p.y - 6.0);
    p.texto(30.0, p.y + 10.0, "Sapatas (corte)", 18.0, true);
    p.y += 30.0;
    let mut tipos: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, q) in e.pilares.iter().enumerate().filter(|q| q.1.conj.is_none()) {
        let k = format!("{:.2}{:.2}{}{:.3}", q.sapata, q.hs, q.malha.0, q.malha.1);
        match tipos.iter_mut().find(|g| g.0 == k) { Some(g) => g.1.push(i), None => tipos.push((k, vec![i])) }
    }
    let mut x = 40.0;
    for (_, g) in &tipos {
        let q = &e.pilares[g[0]];
        let (w, h, cw) = (q.sapata * 170.0, q.hs * 170.0, q.lado * 170.0);
        let (cx, base) = (x + w / 2.0, p.y + 70.0 + h);
        p.betao(x, base - h, w, h);
        p.betao(cx - cw / 2.0, p.y, cw, base - h - p.y);
        p.linha(x + 8.0, base - 9.0, x + w - 8.0, base - 9.0, "#c62828", 2.4);
        for i in 0..conta(q.sapata - 0.1, q.malha.1) { p.ponto(x + 9.0 + (w - 18.0) * i as f64 / conta(q.sapata - 0.1, q.malha.1).max(2).saturating_sub(1) as f64, base - 14.0, q.malha.0); }
        for sinal in [-1.0, 1.0] {
            let bx = cx + sinal * (cw / 2.0 - 6.0);
            p.linha(bx, p.y, bx, base - 16.0, "#c62828", 2.4);
            p.linha(bx, base - 16.0, bx + sinal * 18.0, base - 16.0, "#c62828", 2.4);
        }
        p.texto(x, base + 16.0, &g.iter().map(|i| format!("S{}", i + 1)).collect::<Vec<_>>().join(" "), 11.0, true);
        p.texto(x, base + 32.0, &format!("{0}×{0}×{1}", n2(q.sapata), n2(q.hs)), 12.0, false);
        p.texto(x, base + 48.0, &format!("Ø{}//{} nas 2 direcções", q.malha.0, n2(q.malha.1)), 12.0, false);
        x += 320.0;
        if x > 700.0 { x = 40.0; p.y += 200.0; }
    }
    if x > 40.0 { p.y += 200.0; }
    for (k, g) in e.conjuntas.iter().enumerate() {
        // corte na direcção maior, com os pilares na posição real
        let (lx, ly) = (g.x1 - g.x0, g.y1 - g.y0);
        let (l, lb) = if g.ao_longo_x { (lx, ly) } else { (ly, lx) };
        let esc = (600.0 / l).min(170.0);
        let (x, w, h) = (40.0, l * esc, g.h * 170.0);
        let base = p.y + 70.0 + h;
        p.betao(x, base - h, w, h);
        for &i in &g.pilares {
            let q = &e.pilares[i];
            let u = if g.ao_longo_x { q.x - g.x0 } else { q.y - g.y0 };
            let (cx, cw) = (x + u * esc, q.lado * esc);
            p.betao(cx - cw / 2.0, p.y, cw, base - h - p.y);
            for s in [-1.0, 1.0] { p.linha(cx + s * (cw / 2.0 - 6.0), p.y, cx + s * (cw / 2.0 - 6.0), base - 16.0, "#c62828", 2.4); }
            p.texto(cx + cw / 2.0 + 4.0, p.y + 14.0, &format!("P{}", i + 1), 11.0, false);
        }
        p.linha(x + 8.0, base - 9.0, x + w - 8.0, base - 9.0, "#c62828", 2.4);
        p.linha(x + 8.0, base - h + 9.0, x + w - 8.0, base - h + 9.0, "#c62828", 2.4);
        p.texto(x, base + 16.0, &format!("SC{} · {} × {} × {}", k + 1, n2(l), n2(lb), n2(g.h)), 12.0, true);
        p.texto(x, base + 32.0, &format!("inf. Ø{}//{} · sup. Ø{}//{} · transv. Ø{}//{}", g.inf.0, n2(g.inf.1), g.sup.0, n2(g.sup.1), g.trans.0, n2(g.trans.1)), 12.0, false);
        p.y = base + 70.0;
    }
    let lista: Vec<String> = p.cortes.iter().map(|c| format!("{c:.0}")).collect();
    let _ = write!(p.s, "<!--cortes:{}-->", lista.join(","));
    p.fechar()
}
