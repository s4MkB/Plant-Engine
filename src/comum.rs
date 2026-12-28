//! Geometria e desenho partilhados pelas plantas.
use crate::{fechada, segmento, Divisao, Projecto};
use std::fmt::Write;

pub fn div<'a>(p: &'a Projecto, id: &str) -> &'a Divisao { p.divisoes.iter().find(|d| d.id == id).expect("divisão") }

/// Envolvente da parte fechada da casa: (x0, y0, x1, y1).
pub fn envolvente(p: &Projecto) -> (f64, f64, f64, f64) {
    p.divisoes.iter().filter(|d| fechada(d)).fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN),
        |a, d| (a.0.min(d.x), a.1.min(d.y), a.2.max(d.x + d.l), a.3.max(d.y + d.p)))
}

/// Troços de um lado da divisão que dão para o exterior, medidos ao longo da parede.
pub fn livres(p: &Projecto, d: &Divisao, lado: &str) -> Vec<(f64, f64)> {
    let vert = lado == "esq" || lado == "dir";
    let fixo = match lado { "frente" => d.y, "fundo" => d.y + d.p, "esq" => d.x, _ => d.x + d.l };
    let (ini, comp) = if vert { (d.y, d.p) } else { (d.x, d.l) };
    let mut v = vec![(0.0, comp)];
    for o in p.divisoes.iter().filter(|o| fechada(o) && o.id != d.id) {
        let toca = match lado { "frente" => (o.y + o.p - fixo).abs() < 1e-6, "fundo" => (o.y - fixo).abs() < 1e-6,
            "esq" => (o.x + o.l - fixo).abs() < 1e-6, _ => (o.x - fixo).abs() < 1e-6 };
        if !toca { continue; }
        let (a, b) = if vert { (o.y - ini, o.y + o.p - ini) } else { (o.x - ini, o.x + o.l - ini) };
        v = v.into_iter().flat_map(|(x, y)| [(x, f64::min(y, a)), (f64::max(x, b), y)]).filter(|s| s.1 - s.0 > 0.01).collect();
    }
    v
}

/// Posição (x, y) a `u` metros ao longo do lado e `dentro` metros para o interior.
pub fn na_parede(d: &Divisao, lado: &str, u: f64, dentro: f64) -> (f64, f64) {
    match lado {
        "frente" => (d.x + u, d.y + dentro), "fundo" => (d.x + u, d.y + d.p - dentro),
        "esq" => (d.x + dentro, d.y + u), _ => (d.x + d.l - dentro, d.y + u),
    }
}

/// Todos os segmentos de porta (para não pôr aparelhos à frente delas).
pub fn portas(p: &Projecto) -> Vec<(f64, f64, f64, f64)> {
    p.portas.iter().filter_map(|q| segmento(div(p, &q.de), &q.lado, q.pos, q.largura)).collect()
}
pub fn perto_de_porta(portas: &[(f64, f64, f64, f64)], x: f64, y: f64, folga: f64) -> bool {
    portas.iter().any(|s| {
        let dx = (s.0 - x).max(x - s.2).max(0.0);
        let dy = (s.1 - y).max(y - s.3).max(0.0);
        dx.hypot(dy) < folga
    })
}

#[derive(Clone)]
pub struct Loica { pub tipo: &'static str, pub div: String, pub x: f64, pub y: f64, pub l: f64, pub h: f64 }

/// Coloca as louças: chuveiro junto à parede exterior, sanita e lavatório na parede do fundo.
pub fn loicas(p: &Projecto) -> Vec<Loica> {
    let mut v = Vec::new();
    let portas = portas(p);
    for d in &p.divisoes {
        let ext = ["dir", "esq", "fundo", "frente"].into_iter().find(|l| !livres(p, d, l).is_empty()).unwrap_or("dir");
        let dir = ext != "esq";
        // x medido a partir da parede exterior
        let xe = |q: f64| if dir { d.x + d.l - q } else { d.x + q };
        let mut pôr = |tipo, x: f64, y: f64, l: f64, h: f64| v.push(Loica { tipo, div: d.id.clone(), x, y, l, h });
        if d.tipo == "wc" {
            let ch = 0.85f64.min(d.p - 0.1);
            pôr("Ch", xe(0.45), d.y + d.p - ch / 2.0 - 0.05, 0.8, ch);
            pôr("Sn", xe((d.l * 0.43).max(1.25)), d.y + d.p - 0.38, 0.4, 0.55);
            pôr("Lv", xe((d.l * 0.72).max(2.0).min(d.l - 0.35)), d.y + d.p - 0.25, 0.5, 0.35);
        } else if d.tipo == "cozinha" {
            let livre = |f: f64| {
                let x = xe(0.35);
                let mut y = d.y + d.p * f;
                for k in 0..40 { let t = y + if k % 2 == 0 { 1.0 } else { -1.0 } * k as f64 * 0.05;
                    if t > d.y + 0.3 && t < d.y + d.p - 0.3 && !perto_de_porta(&portas, x, t, 0.5) { y = t; break; } }
                (x, y)
            };
            let (x, y) = livre(0.62); pôr("LL", x, y, 0.55, 0.8);
            let (x, y) = livre(0.08); pôr("MR", x, y, 0.6, 0.55);
        }
    }
    v
}

/// Folha SVG com coordenadas em metros (y para cima).
pub struct Folha { pub s: String, pub k: f64, ox: f64, oy: f64, pub w: f64 }
impl Folha {
    /// `area` = (x0, y0, x1, y1) em metros a mostrar.
    pub fn nova(area: (f64, f64, f64, f64), k: f64) -> Folha {
        let w = ((area.2 - area.0) * k + 120.0).max(1000.0);
        let ox = (w - (area.2 - area.0) * k) / 2.0 - area.0 * k;
        Folha { s: String::new(), k, ox, oy: 110.0 + area.3 * k, w }
    }
    pub fn x(&self, x: f64) -> f64 { self.ox + x * self.k }
    pub fn y(&self, y: f64) -> f64 { self.oy - y * self.k }
    pub fn rect(&mut self, x: f64, y: f64, l: f64, h: f64, estilo: &str) {
        let (a, b, k) = (self.x(x), self.y(y + h), self.k);
        let _ = write!(self.s, r#"<rect x="{a:.1}" y="{b:.1}" width="{:.1}" height="{:.1}" {estilo}/>"#, l * k, h * k);
    }
    pub fn linha(&mut self, pts: &[(f64, f64)], cor: &str, larg: f64, traco: &str) {
        let d: Vec<String> = pts.iter().map(|&(a, b)| format!("{:.1},{:.1}", self.x(a), self.y(b))).collect();
        let _ = write!(self.s, r#"<polyline points="{}" fill="none" stroke="{cor}" stroke-width="{larg}" stroke-dasharray="{traco}" stroke-linejoin="round"/>"#, d.join(" "));
    }
    pub fn circulo(&mut self, x: f64, y: f64, r: f64, fundo: &str, traco: &str) {
        let (a, b) = (self.x(x), self.y(y));
        let _ = write!(self.s, r#"<circle cx="{a:.1}" cy="{b:.1}" r="{r}" fill="{fundo}" stroke="{traco}" stroke-width="2"/>"#);
    }
    /// Texto em pixéis.
    pub fn texto(&mut self, x: f64, y: f64, t: &str, tam: f64, cor: &str, ancora: &str, forte: bool) {
        let t = t.replace('&', "&amp;").replace('<', "&lt;");
        let _ = write!(self.s, r#"<text x="{x:.0}" y="{y:.0}" font-size="{tam}" fill="{cor}" text-anchor="{ancora}" font-weight="{}">{t}</text>"#, if forte { "bold" } else { "normal" });
    }
    /// Texto em metros.
    pub fn rotulo(&mut self, x: f64, y: f64, t: &str, tam: f64, cor: &str, ancora: &str) {
        let (a, b) = (self.x(x), self.y(y));
        self.texto(a, b, t, tam, cor, ancora, true);
    }
    pub fn fundo_casa(&mut self, p: &Projecto) {
        for d in &p.divisoes {
            self.rect(d.x, d.y, d.l, d.p, if fechada(d) { r##"fill="#fff" stroke="#a8a8a8" stroke-width="6""## } else { r##"fill="#f5f5f5" stroke="#999" stroke-width="2" stroke-dasharray="7 5""## });
        }
    }
    /// Degraus vistos em planta.
    pub fn escadas(&mut self, p: &Projecto) {
        for d in p.divisoes.iter().filter(|d| d.tipo == "escada") {
            let Ok(e) = crate::escada::dimensionar(d) else { continue };
            for (u0, u1, v0, v1, _) in e.degraus() {
                let (a, b) = (e.xy(u0, v0), e.xy(u1, v1));
                self.rect(a.0.min(b.0), a.1.min(b.1), (b.0 - a.0).abs(), (b.1 - a.1).abs(), r##"fill="none" stroke="#777" stroke-width="1.2""##);
            }
        }
    }
    pub fn fechar(self, altura: f64) -> String {
        format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" font-family="DejaVu Sans, sans-serif"><rect width="100%" height="100%" fill="#fff"/>{}</svg>"##, self.s, w = self.w, h = altura)
    }
}
