//! Planta de localização a partir de coordenadas dos cantos do terreno e de um ficheiro .osm.
//! Os cantos vêm por ordem; os dois primeiros definem o lado da estrada (frente).
use std::collections::HashMap;
use std::fmt::Write;
use crate::caderno::{linha, rect, texto, Pagina, AH, AW, AX, AY};

#[derive(serde::Deserialize, Default, Clone)]
#[serde(default)]
pub struct Localizacao { pub cantos: Vec<[f64; 2]>, pub mapa: String, pub bairro: String, pub distrito: String, pub provincia: String, pub ficticio: bool }

struct Via { pts: Vec<(f64, f64)>, classe: String, nome: String }
pub struct Sitio { pub dados: Localizacao, pub zona: u8, pub sul: bool, pub cantos: Vec<(f64, f64)>,
    vias: Vec<Via>, casas: Vec<Vec<(f64, f64)>>, agua: Vec<(Vec<(f64, f64)>, bool)>, pub area: f64, pub lados: Vec<(f64, f64)>,
    /// componentes do norte nos eixos do projecto (x ao longo da frente, y para o fundo)
    pub norte: (f64, f64) }

/// WGS84 para UTM (Snyder), na zona indicada.
pub fn utm(lat: f64, lon: f64, zona: u8) -> (f64, f64) {
    let (a, f, k0) = (6378137.0, 1.0 / 298.257223563, 0.9996);
    let e2: f64 = f * (2.0 - f);
    let ep2 = e2 / (1.0 - e2);
    let phi = lat.to_radians();
    let dl = (lon - (zona as f64 * 6.0 - 183.0)).to_radians();
    let n = a / (1.0 - e2 * phi.sin().powi(2)).sqrt();
    let t = phi.tan().powi(2);
    let c = ep2 * phi.cos().powi(2);
    let aa = phi.cos() * dl;
    let m = a * ((1.0 - e2 / 4.0 - 3.0 * e2 * e2 / 64.0 - 5.0 * e2.powi(3) / 256.0) * phi
        - (3.0 * e2 / 8.0 + 3.0 * e2 * e2 / 32.0 + 45.0 * e2.powi(3) / 1024.0) * (2.0 * phi).sin()
        + (15.0 * e2 * e2 / 256.0 + 45.0 * e2.powi(3) / 1024.0) * (4.0 * phi).sin()
        - (35.0 * e2.powi(3) / 3072.0) * (6.0 * phi).sin());
    let x = k0 * n * (aa + (1.0 - t + c) * aa.powi(3) / 6.0 + (5.0 - 18.0 * t + t * t + 72.0 * c - 58.0 * ep2) * aa.powi(5) / 120.0) + 500000.0;
    let mut y = k0 * (m + n * phi.tan() * (aa * aa / 2.0 + (5.0 - t + 9.0 * c + 4.0 * c * c) * aa.powi(4) / 24.0 + (61.0 - 58.0 * t + t * t + 600.0 * c - 330.0 * ep2) * aa.powi(6) / 720.0));
    if lat < 0.0 { y += 10_000_000.0; }
    (x, y)
}

fn dist_seg(p: (f64, f64), a: (f64, f64), b: (f64, f64)) -> f64 {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy).max(1e-12)).clamp(0.0, 1.0);
    (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
}

pub fn carregar(d: &Localizacao, pasta: &std::path::Path) -> Result<Sitio, Box<dyn std::error::Error>> {
    if d.cantos.len() < 3 { return Err("localização: são precisos pelo menos 3 cantos [latitude, longitude]".into()); }
    if d.cantos.iter().any(|c| !(-80.0..=84.0).contains(&c[0]) || !(-180.0..=180.0).contains(&c[1])) { return Err("localização: coordenada fora dos limites (a ordem é [latitude, longitude])".into()); }
    let n = d.cantos.len() as f64;
    let (lat, lon) = d.cantos.iter().fold((0.0, 0.0), |a, c| (a.0 + c[0] / n, a.1 + c[1] / n));
    let zona = ((lon + 180.0) / 6.0).floor() as u8 + 1;
    let cantos: Vec<(f64, f64)> = d.cantos.iter().map(|c| utm(c[0], c[1], zona)).collect();
    let k = cantos.len();
    let dupla: f64 = (0..k).map(|i| { let (a, b) = (cantos[i], cantos[(i + 1) % k]); (a.0 - cantos[0].0) * (b.1 - cantos[0].1) - (b.0 - cantos[0].0) * (a.1 - cantos[0].1) }).sum();
    let area = dupla.abs() / 2.0;
    if area < 20.0 || area > 1e6 { return Err(format!("localização: área de {area:.0} m² entre os cantos; confirmar as coordenadas e a sua ordem").into()); }
    // (comprimento, azimute a partir do norte, no sentido dos ponteiros)
    let lados = (0..k).map(|i| { let (a, b) = (cantos[i], cantos[(i + 1) % k]); ((b.0 - a.0).hypot(b.1 - a.1), ((b.0 - a.0).atan2(b.1 - a.1).to_degrees() + 360.0) % 360.0) }).collect();
    // eixos do projecto: y = normal interior à frente
    let (a, b) = (cantos[0], cantos[1]);
    let c = cantos.iter().fold((0.0, 0.0), |s, q| (s.0 + q.0 / n, s.1 + q.1 / n));
    let l = (b.0 - a.0).hypot(b.1 - a.1);
    let mut ey = (-(b.1 - a.1) / l, (b.0 - a.0) / l);
    if ey.0 * (c.0 - a.0) + ey.1 * (c.1 - a.1) < 0.0 { ey = (-ey.0, -ey.1); }
    let ex = (ey.1, -ey.0);
    let mut s = Sitio { dados: d.clone(), zona, sul: lat < 0.0, cantos, vias: Vec::new(), casas: Vec::new(), agua: Vec::new(), area, lados, norte: (ex.1, ey.1) };
    if !d.mapa.is_empty() {
        let caminho = pasta.join(&d.mapa);
        let xml = std::fs::read_to_string(&caminho).map_err(|e| format!("mapa {}: {e}", caminho.display()))?;
        let doc = roxmltree::Document::parse(&xml).map_err(|e| format!("mapa: não é um ficheiro .osm válido ({e})"))?;
        if doc.root_element().attribute("generator") == Some("ficticio") { s.dados.ficticio = true; }
        let mut nos = HashMap::new();
        for e in doc.root_element().children().filter(|e| e.has_tag_name("node")) {
            if let (Some(id), Some(la), Some(lo)) = (e.attribute("id"), e.attribute("lat").and_then(|v| v.parse::<f64>().ok()), e.attribute("lon").and_then(|v| v.parse::<f64>().ok())) { nos.insert(id, utm(la, lo, zona)); }
        }
        for e in doc.root_element().children().filter(|e| e.has_tag_name("way")) {
            let pts: Vec<(f64, f64)> = e.children().filter(|c| c.has_tag_name("nd")).filter_map(|c| nos.get(c.attribute("ref")?).copied()).collect();
            if pts.len() < 2 { continue; }
            let tag = |k: &str| e.children().find(|c| c.has_tag_name("tag") && c.attribute("k") == Some(k)).and_then(|c| c.attribute("v")).map(str::to_string);
            if let Some(classe) = tag("highway") { s.vias.push(Via { pts, classe, nome: tag("name").unwrap_or_default() }); }
            else if tag("building").is_some() { s.casas.push(pts); }
            else if tag("natural").as_deref() == Some("water") { s.agua.push((pts, true)); }
            else if tag("waterway").is_some() { s.agua.push((pts, false)); }
        }
    }
    Ok(s)
}

impl Sitio {
    pub fn centro(&self) -> (f64, f64) { let n = self.cantos.len() as f64; self.cantos.iter().fold((0.0, 0.0), |s, q| (s.0 + q.0 / n, s.1 + q.1 / n)) }
    pub fn centro_geo(&self) -> (f64, f64) { let n = self.dados.cantos.len() as f64; self.dados.cantos.iter().fold((0.0, 0.0), |s, q| (s.0 + q[0] / n, s.1 + q[1] / n)) }
    /// (distância em m do meio da frente à via mais próxima do mapa, nome)
    pub fn via_proxima(&self) -> Option<(f64, String)> {
        let m = ((self.cantos[0].0 + self.cantos[1].0) / 2.0, (self.cantos[0].1 + self.cantos[1].1) / 2.0);
        self.vias.iter().flat_map(|v| v.pts.windows(2).map(move |w| (dist_seg(m, w[0], w[1]), v.nome.clone()))).min_by(|a, b| a.0.total_cmp(&b.0))
    }
}

fn largura_via(c: &str) -> f64 { match c { "motorway" | "trunk" | "primary" => 12.0, "secondary" | "tertiary" => 9.0, "residential" | "unclassified" => 6.0, "service" | "living_street" => 4.0, _ => 2.0 } }

pub fn seta_norte(s: &mut String, x: f64, y: f64, v: (f64, f64)) {
    let (dx, dy) = (v.0, -v.1);
    let p = |k: f64, l: f64| format!("{:.2},{:.2}", x + dx * k - dy * l, y + dy * k + dx * l);
    let _ = write!(s, r##"<circle cx="{x}" cy="{y}" r="9" fill="#fff" stroke="#000" stroke-width="0.3"/><polygon points="{} {} {} {}" fill="#000"/>"##, p(8.0, 0.0), p(-5.0, 3.5), p(-2.0, 0.0), p(-5.0, -3.5));
    texto(s, x + dx * 13.0, y + dy * 13.0 + 1.5, "N", 4.5, "middle", true);
}

fn barra(s: &mut String, x: f64, y: f64, f: f64) {
    let m = [1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 200.0, 500.0].into_iter().filter(|m| m * f <= 50.0).fold(1.0, f64::max);
    for i in 0..4 { rect(s, x + m * f / 4.0 * i as f64, y, m * f / 4.0, 1.8, &format!(r##"fill="{}" stroke="#000" stroke-width="0.2""##, if i % 2 == 0 { "#000" } else { "#fff" })); }
    texto(s, x, y - 1.2, "0", 2.6, "middle", false);
    texto(s, x + m * f, y - 1.2, &format!("{m:.0} m"), 2.6, "middle", false);
}

fn marca_ficticio(s: &mut String, sitio: &Sitio) {
    if !sitio.dados.ficticio { return; }
    let (x, y) = (AX + AW / 2.0, AY + AH / 2.0);
    let _ = write!(s, r##"<text transform="translate({x},{y}) rotate(-30)" font-size="17" text-anchor="middle" font-weight="bold" fill="#c00" fill-opacity="0.22">EXEMPLO COM DADOS FICTÍCIOS</text>"##);
}

/// Vista do mapa centrada no terreno, recortada ao rectângulo (mm), à escala 1:n.
fn mapa(sitio: &Sitio, x: f64, y: f64, w: f64, h: f64, n: u32, nomes: bool) -> String {
    let f = 1000.0 / n as f64;
    let c = sitio.centro();
    let px = |q: (f64, f64)| (w / 2.0 + (q.0 - c.0) * f, h / 2.0 - (q.1 - c.1) * f);
    let pts = |v: &[(f64, f64)]| v.iter().map(|&q| { let p = px(q); format!("{:.2},{:.2}", p.0, p.1) }).collect::<Vec<_>>().join(" ");
    let mut s = format!(r##"<svg x="{x}" y="{y}" width="{w}" height="{h}" viewBox="0 0 {w} {h}"><rect width="{w}" height="{h}" fill="#f7f6f2"/>"##);
    for (a, fechada) in &sitio.agua {
        let _ = if *fechada { write!(s, r##"<polygon points="{}" fill="#bfdcf2"/>"##, pts(a)) } else { write!(s, r##"<polyline points="{}" fill="none" stroke="#7fb2dd" stroke-width="{:.2}"/>"##, pts(a), (3.0 * f).max(0.4)) };
    }
    for a in &sitio.casas { let _ = write!(s, r##"<polygon points="{}" fill="#cfcac2" stroke="#8a847a" stroke-width="0.15"/>"##, pts(a)); }
    for (cor, extra) in [("#666", 0.6), ("#fff", 0.0)] {
        for v in &sitio.vias { let _ = write!(s, r##"<polyline points="{}" fill="none" stroke="{cor}" stroke-width="{:.2}" stroke-linecap="round" stroke-linejoin="round"/>"##, pts(&v.pts), (largura_via(&v.classe) * f).max(0.8) + extra); }
    }
    if nomes {
        let mut vistos = Vec::new();
        for v in sitio.vias.iter().filter(|v| !v.nome.is_empty()) {
            if vistos.contains(&&v.nome) { continue; }
            // nome no maior troço visível
            let melhor = v.pts.windows(2).map(|p| (px(p[0]), px(p[1]))).filter(|(a, b)| { let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0); m.0 > 12.0 && m.0 < w - 12.0 && m.1 > 6.0 && m.1 < h - 6.0 })
                .max_by(|p, q| (p.0 .0 - p.1 .0).hypot(p.0 .1 - p.1 .1).total_cmp(&(q.0 .0 - q.1 .0).hypot(q.0 .1 - q.1 .1)));
            if let Some((a, b)) = melhor {
                let mut g = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
                if g > 90.0 { g -= 180.0; } else if g < -90.0 { g += 180.0; }
                let _ = write!(s, r##"<text transform="translate({:.2},{:.2}) rotate({g:.1})" y="-1.2" font-size="2.8" text-anchor="middle" font-weight="bold" stroke="#fff" stroke-width="0.8" paint-order="stroke">{}</text>"##, (a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, crate::caderno::esc(&v.nome));
                vistos.push(&v.nome);
            }
        }
    }
    let _ = write!(s, r##"<polygon points="{}" fill="#e53935" fill-opacity="0.35" stroke="#c00" stroke-width="0.5"/>"##, pts(&sitio.cantos));
    s.push_str("</svg>");
    s
}

fn n2(v: f64) -> String { format!("{v:.2}").replace('.', ",") }
fn grau(a: f64) -> String { let t = (a * 60.0).round() as u32 % 21600; format!("{}°{:02}'", t / 60, t % 60) }

pub fn folhas(sitio: &Sitio) -> Vec<Pagina> {
    let c = sitio.centro();
    // L-01: enquadramento geral e zona imediata
    let mut s = String::new();
    let (wm, hm) = (AW - 6.0, 185.0);
    s.push_str(&mapa(sitio, AX + 3.0, AY + 3.0, wm, hm, 2500, true));
    rect(&mut s, AX + 3.0, AY + 3.0, wm, hm, r##"fill="none" stroke="#000" stroke-width="0.4""##);
    seta_norte(&mut s, AX + wm - 14.0, AY + 20.0, (0.0, 1.0));
    barra(&mut s, AX + 10.0, AY + hm - 6.0, 0.4);
    let y0 = AY + hm + 8.0;
    s.push_str(&mapa(sitio, AX + 3.0, y0, 110.0, AH - hm - 11.0, 10000, false));
    rect(&mut s, AX + 3.0, y0, 110.0, AH - hm - 11.0, r##"fill="none" stroke="#000" stroke-width="0.4""##);
    texto(&mut s, AX + 5.0, y0 + 5.0, "Enquadramento 1:10000", 3.0, "start", true);
    let g = sitio.centro_geo();
    let ou = |v: &str| if v.is_empty() { "por indicar".to_string() } else { v.to_string() };
    let via = match sitio.via_proxima() { Some((d, nome)) => format!("{} m ({})", n2(d), if nome.is_empty() { "via sem nome".into() } else { nome }), None => "sem vias no mapa".into() };
    for (i, (a, b)) in [("Bairro", ou(&sitio.dados.bairro)), ("Distrito", ou(&sitio.dados.distrito)), ("Província", ou(&sitio.dados.provincia)),
        ("Centro (WGS84)", format!("{:.6}, {:.6}", g.0, g.1)), (&*format!("Centro UTM {}{}", sitio.zona, if sitio.sul { "S" } else { "N" }), format!("E {:.0}  N {:.0}", c.0, c.1)),
        ("Via mais próxima", via)].into_iter().enumerate() {
        let y = y0 + 6.0 + 7.0 * i as f64;
        texto(&mut s, AX + 122.0, y, a, 3.2, "start", true);
        texto(&mut s, AX + 165.0, y, &b, 3.2, "start", false);
    }
    texto(&mut s, AX + 122.0, y0 + 52.0, "Vias, construções e água: © colaboradores do OpenStreetMap (ODbL). Podem estar incompletas.", 2.4, "start", false);
    if sitio.dados.mapa.is_empty() { texto(&mut s, AX + wm / 2.0, AY + 40.0, "Sem ficheiro de mapa: estradas e construções não representadas.", 4.0, "middle", true); }
    marca_ficticio(&mut s, sitio);
    let p1 = Pagina { codigo: "L-01".into(), titulo: "Planta de localização".into(), especialidade: "Localização", escala: "1:2500".into(), corpo: s };

    // L-02: o terreno, com cotas, azimutes e coordenadas; norte para cima
    let mut s = String::new();
    let (xs, ys): (Vec<f64>, Vec<f64>) = sitio.cantos.iter().copied().unzip();
    let dim = |v: &[f64]| v.iter().fold(f64::MIN, |a, &b| a.max(b)) - v.iter().fold(f64::MAX, |a, &b| a.min(b));
    let meio = |v: &[f64]| (v.iter().fold(f64::MIN, |a, &b| a.max(b)) + v.iter().fold(f64::MAX, |a, &b| a.min(b))) / 2.0;
    let (w, h) = (AW - 40.0, 170.0);
    let esc = [100u32, 200, 250, 500, 1000, 2000, 5000].into_iter().find(|&n| dim(&xs) * 1000.0 / n as f64 <= w - 50.0 && dim(&ys) * 1000.0 / n as f64 <= h - 28.0).unwrap_or(10000);
    let f = 1000.0 / esc as f64;
    let px = |q: (f64, f64)| (AX + AW / 2.0 + (q.0 - meio(&xs)) * f, AY + 4.0 + h / 2.0 - (q.1 - meio(&ys)) * f);
    let poli: Vec<String> = sitio.cantos.iter().map(|&q| { let p = px(q); format!("{:.2},{:.2}", p.0, p.1) }).collect();
    let _ = write!(s, r##"<polygon points="{}" fill="#f3f7ee" stroke="#000" stroke-width="0.6"/>"##, poli.join(" "));
    let pc = px(c);
    let k = sitio.cantos.len();
    for i in 0..k {
        let (a, b) = (px(sitio.cantos[i]), px(sitio.cantos[(i + 1) % k]));
        let m = ((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0);
        let mut g = (b.1 - a.1).atan2(b.0 - a.0).to_degrees();
        if g > 90.0 { g -= 180.0; } else if g < -90.0 { g += 180.0; }
        let fora = ((m.0 - pc.0).hypot(m.1 - pc.1)).max(1e-9);
        let t = ((m.0 - pc.0) / fora * 6.0 + m.0, (m.1 - pc.1) / fora * 6.0 + m.1);
        let _ = write!(s, r##"<text transform="translate({:.2},{:.2}) rotate({g:.1})" y="1" font-size="3" text-anchor="middle">{} m · Az {}</text>"##, t.0, t.1, n2(sitio.lados[i].0), grau(sitio.lados[i].1));
        let v = ((a.0 - pc.0).hypot(a.1 - pc.1)).max(1e-9);
        let _ = write!(s, r##"<circle cx="{:.2}" cy="{:.2}" r="1.1" fill="#c00"/>"##, a.0, a.1);
        texto(&mut s, a.0 + (a.0 - pc.0) / v * 6.0, a.1 + (a.1 - pc.1) / v * 6.0 + 1.2, &format!("V{}", i + 1), 3.4, "middle", true);
    }
    let (a, b) = (px(sitio.cantos[0]), px(sitio.cantos[1]));
    linha(&mut s, a.0, a.1, b.0, b.1, 1.4, "#c00");
    texto(&mut s, pc.0, pc.1, &format!("A = {} m²", n2(sitio.area)), 4.0, "middle", true);
    texto(&mut s, pc.0, pc.1 + 5.0, "V1–V2: frente (lado da estrada)", 2.8, "middle", false);
    seta_norte(&mut s, AX + AW - 18.0, AY + 20.0, (0.0, 1.0));
    barra(&mut s, AX + 10.0, AY + h - 4.0, f);
    let cab = ["Vértice", "Latitude", "Longitude", "UTM E (m)", "UTM N (m)", "Lado seguinte (m)", "Azimute"];
    let col = [0.0, 24.0, 64.0, 106.0, 146.0, 190.0, 240.0];
    let mut y = AY + h + 14.0;
    for (t, x) in cab.iter().zip(col) { texto(&mut s, AX + 14.0 + x, y, t, 3.0, "start", true); }
    linha(&mut s, AX + 14.0, y + 1.8, AX + 284.0, y + 1.8, 0.3, "#000");
    for i in 0..k.min(10) {
        y += 6.0;
        let l = [format!("V{}", i + 1), format!("{:.6}", sitio.dados.cantos[i][0]), format!("{:.6}", sitio.dados.cantos[i][1]), n2(sitio.cantos[i].0), n2(sitio.cantos[i].1), n2(sitio.lados[i].0), grau(sitio.lados[i].1)];
        for (t, x) in l.iter().zip(col) { texto(&mut s, AX + 14.0 + x, y, t, 3.0, "start", false); }
    }
    texto(&mut s, AX + 14.0, AY + AH - 8.0, "Coordenadas como recebidas. GPS de telemóvel erra tipicamente vários metros: serve para localizar, não para demarcar.", 2.7, "start", false);
    texto(&mut s, AX + 14.0, AY + AH - 4.0, "Confirmar limites e cotas com levantamento topográfico e com o título de uso da terra (DUAT). Azimutes referidos ao norte da quadrícula UTM.", 2.7, "start", false);
    marca_ficticio(&mut s, sitio);
    let p2 = Pagina { codigo: "L-02".into(), titulo: "Planta do terreno e coordenadas".into(), especialidade: "Localização", escala: format!("1:{esc}"), corpo: s };
    vec![p1, p2]
}

#[cfg(test)]
mod testes {
    /// No meridiano central o E é 500 000; o arco de meridiano WGS84 até 45° é 4 984 944,378 m.
    #[test]
    fn utm_meridiano_central() {
        let (e, n) = super::utm(45.0, 39.0, 37);
        assert!((e - 500000.0).abs() < 1e-6);
        assert!((n - 0.9996 * 4984944.378).abs() < 0.01, "{n}");
        assert!((super::utm(-0.0000001, 39.0, 37).1 - 10_000_000.0).abs() < 0.1);
    }
}
