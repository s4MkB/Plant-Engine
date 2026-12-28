//! Rasterizador com z-buffer e sombras de sol (só CPU).
use crate::casa3d::{Casa, V};
use crate::comum::envolvente;
use crate::Projecto;
use std::fmt::Write;

pub fn menos(a: V, b: V) -> V { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn ponto(a: V, b: V) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cruz(a: V, b: V) -> V { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn normalizar(a: V) -> V { let n = ponto(a, a).sqrt().max(1e-9); [a[0] / n, a[1] / n, a[2] / n] }
pub fn linear(c: u8) -> f32 { let v = c as f32 / 255.0; if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } }
fn srgb(v: f32) -> f32 { let v = v.clamp(0.0, 1.0); if v <= 0.0031308 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 } }

struct Camara { o: V, r: V, u: V, f: V, escala: f32, orto: bool }
impl Camara {
    fn olhar(o: V, alvo: V, escala: f32, orto: bool) -> Camara {
        let f = normalizar(menos(alvo, o));
        let r = normalizar(cruz(f, [0.0, 0.0, 1.0]));
        Camara { o, r, u: cruz(r, f), f, escala, orto }
    }
    fn ver(&self, p: V) -> V { let d = menos(p, self.o); [ponto(d, self.r), ponto(d, self.u), ponto(d, self.f)] }
}

/// Percorre os pixéis cobertos; devolve pesos baricêntricos.
fn varrer(w: usize, h: usize, p: [(f32, f32); 3], mut f: impl FnMut(usize, f32, f32, f32)) {
    let area = (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
    if area.abs() < 1e-6 { return; }
    let min = |a: f32, b: f32, c: f32| a.min(b).min(c);
    let max = |a: f32, b: f32, c: f32| a.max(b).max(c);
    let x0 = min(p[0].0, p[1].0, p[2].0).floor().max(0.0) as usize;
    let x1 = (max(p[0].0, p[1].0, p[2].0).ceil().max(0.0) as usize).min(w);
    let y0 = min(p[0].1, p[1].1, p[2].1).floor().max(0.0) as usize;
    let y1 = (max(p[0].1, p[1].1, p[2].1).ceil().max(0.0) as usize).min(h);
    for y in y0..y1 {
        for x in x0..x1 {
            let (qx, qy) = (x as f32 + 0.5, y as f32 + 0.5);
            let a = ((p[1].0 - qx) * (p[2].1 - qy) - (p[2].0 - qx) * (p[1].1 - qy)) / area;
            let b = ((p[2].0 - qx) * (p[0].1 - qy) - (p[0].0 - qx) * (p[2].1 - qy)) / area;
            let c = 1.0 - a - b;
            if a >= -1e-5 && b >= -1e-5 && c >= -1e-5 { f(y * w + x, a, b, c); }
        }
    }
}

pub struct Imagem { pub w: u32, pub h: u32, pub rgb: Vec<u8> }
impl Imagem {
    pub fn png(&self) -> Result<Vec<u8>, png::EncodingError> {
        let mut out = Vec::new();
        let mut e = png::Encoder::new(&mut out, self.w, self.h);
        e.set_color(png::ColorType::Rgb);
        e.set_depth(png::BitDepth::Eight);
        e.write_header()?.write_image_data(&self.rgb)?;
        Ok(out)
    }
    pub fn gravar(&self, c: &std::path::Path) -> crate::saida::R { std::fs::write(c, self.png()?)?; Ok(()) }
}

fn render(casa: &Casa, cam: &Camara, w: u32, h: u32, sol: V) -> Imagem {
    const S: usize = 2; // superamostragem
    const M: usize = 3072; // mapa de sombras
    let sol = normalizar(sol);
    // sombras
    let luz = Camara::olhar([sol[0] * 80.0, sol[1] * 80.0, sol[2] * 80.0], [0.0, 0.0, 0.0], M as f32 / 45.0, true);
    let mut prof = vec![f32::MAX; M * M];
    for (_, t) in &casa.tris {
        let v = t.map(|p| luz.ver(p));
        let q = v.map(|p| (M as f32 / 2.0 + p[0] * luz.escala, M as f32 / 2.0 - p[1] * luz.escala));
        varrer(M, M, q, |i, a, b, c| { let z = a * v[0][2] + b * v[1][2] + c * v[2][2]; if z < prof[i] { prof[i] = z; } });
    }
    let (sw, sh) = (w as usize * S, h as usize * S);
    let mut z = vec![f32::MAX; sw * sh];
    let mut cor: Vec<[f32; 3]> = (0..sw * sh).map(|i| { let t = (i / sw) as f32 / sh as f32; [linear(135) + t * 0.25, linear(180) + t * 0.22, linear(232) + t * 0.15] }).collect();
    let foco = cam.escala * S as f32;
    for &(m, t) in &casa.tris {
        let mut n = normalizar(cruz(menos(t[1], t[0]), menos(t[2], t[0])));
        let olho = if cam.orto { [-cam.f[0], -cam.f[1], -cam.f[2]] } else { menos(cam.o, t[0]) };
        if ponto(n, olho) < 0.0 { n = [-n[0], -n[1], -n[2]]; }
        // (vista, mundo), recortado no plano próximo
        let v: Vec<(V, V)> = t.iter().map(|&p| (cam.ver(p), p)).collect();
        let mut pol = Vec::new();
        for i in 0..3 {
            let (a, b) = (v[i], v[(i + 1) % 3]);
            let (da, db) = (a.0[2] - 0.5, b.0[2] - 0.5);
            if da >= 0.0 { pol.push(a); }
            if (da >= 0.0) != (db >= 0.0) {
                let k = da / (da - db);
                let mix = |x: V, y: V| [x[0] + (y[0] - x[0]) * k, x[1] + (y[1] - x[1]) * k, x[2] + (y[2] - x[2]) * k];
                pol.push((mix(a.0, b.0), mix(a.1, b.1)));
            }
        }
        let c = casa.cores[m as usize];
        let base = [linear(c.0), linear(c.1), linear(c.2)];
        let nl = ponto(n, sol).max(0.0);
        let amb = 0.46 + 0.2 * n[2] + 0.07 * n[0];
        for k in 1..pol.len().saturating_sub(1) {
            let tri = [pol[0], pol[k], pol[k + 1]];
            let q = tri.map(|(p, _)| { let s = if cam.orto { foco } else { foco / p[2] }; (sw as f32 / 2.0 + p[0] * s, sh as f32 / 2.0 - p[1] * s) });
            let inv = tri.map(|(p, _)| if cam.orto { 1.0 } else { 1.0 / p[2] });
            varrer(sw, sh, q, |i, a, b, c2| {
                let mut wb = [a * inv[0], b * inv[1], c2 * inv[2]];
                let s = wb[0] + wb[1] + wb[2];
                wb = [wb[0] / s, wb[1] / s, wb[2] / s];
                let zz = wb[0] * tri[0].0[2] + wb[1] * tri[1].0[2] + wb[2] * tri[2].0[2];
                if zz >= z[i] { return; }
                z[i] = zz;
                let mundo: V = std::array::from_fn(|j| wb[0] * tri[0].1[j] + wb[1] * tri[1].1[j] + wb[2] * tri[2].1[j] + n[j] * 0.03);
                let l = luz.ver(mundo);
                let (lx, ly) = (M as f32 / 2.0 + l[0] * luz.escala, M as f32 / 2.0 - l[1] * luz.escala);
                let mut vis = 0.0;
                for dy in -1..=1 { for dx in -1..=1 {
                    let (x, y) = ((lx + dx as f32 * 1.3) as isize, (ly + dy as f32 * 1.3) as isize);
                    let fora = x < 0 || y < 0 || x >= M as isize || y >= M as isize;
                    if fora || l[2] <= prof[y as usize * M + x as usize] + 0.04 { vis += 1.0 / 9.0; }
                } }
                let e = amb + 0.62 * nl * vis;
                cor[i] = [base[0] * e, base[1] * e * 0.995, base[2] * e * 0.99];
            });
        }
    }
    let mut rgb = Vec::with_capacity((w * h * 3) as usize);
    for y in 0..h as usize {
        for x in 0..w as usize {
            let mut s = [0.0f32; 3];
            for dy in 0..S { for dx in 0..S { let c = cor[(y * S + dy) * sw + x * S + dx]; for k in 0..3 { s[k] += c[k]; } } }
            for k in 0..3 { rgb.push((srgb(s[k] / (S * S) as f32) * 255.0).round() as u8); }
        }
    }
    Imagem { w, h, rgb }
}

pub fn perspectiva(casa: &Casa, p: &Projecto) -> Imagem {
    let (x0, y0, x1, y1) = envolvente(p);
    let extra = 3.0 * (p.n_pisos() - 1) as f32;
    let alvo = [((x0 + x1) / 2.0) as f32, (y0 + (y1 - y0) * 0.25) as f32, 1.6 + extra * 0.55];
    let afasta = 1.0 + extra * 0.07;
    let o = [alvo[0] - 13.0 * afasta, alvo[1] - 18.5 * afasta, 7.0 + extra];
    render(casa, &Camara::olhar(o, alvo, 1800.0, false), 1600, 1000, [-0.45, -0.7, 0.62])
}

/// Pixéis por metro nas fachadas: cabe a largura e a altura.
pub fn escala_fachada(p: &Projecto) -> f64 {
    let (x0, y0, x1, y1) = envolvente(p);
    let k = 1600.0 / ((x1 - x0).max(y1 - y0) + 5.5);
    if p.n_pisos() == 1 { k } else { k.min(800.0 / (3.0 * p.n_pisos() as f64 + 5.0)) }
}

/// Folha com as quatro fachadas à escala e cotadas.
pub fn fachadas(casa: &Casa, p: &Projecto) -> Result<String, Box<dyn std::error::Error>> {
    use base64::Engine;
    let (x0, y0, x1, y1) = envolvente(p);
    let (cx, cy) = ((x0 + x1) / 2.0, (y0 + y1) / 2.0);
    let k = escala_fachada(p);
    let extra = 3.0 * (p.n_pisos() - 1) as f64;
    let zc = 2.3 + extra / 2.0;
    let frente = p.divisoes.iter().fold(y0, |a, d| a.min(d.y));
    let n2 = |v: f64| format!("{v:.2}").replace('.', ",");
    let vistas: [(&str, [f64; 2], V, f64, Vec<f64>); 4] = [
        ("Fachada principal (rua)", [0.0, -1.0], [-0.45, -0.75, 0.55], 1.0, vec![x0, x1]),
        ("Fachada direita", [1.0, 0.0], [0.75, -0.4, 0.55], 1.0, vec![frente, y0, y1]),
        ("Fachada posterior", [0.0, 1.0], [0.45, 0.75, 0.55], -1.0, vec![x0, x1]),
        ("Fachada esquerda", [-1.0, 0.0], [-0.75, 0.4, 0.55], -1.0, vec![frente, y0, y1])];
    let mut s = String::from(r##"<svg xmlns="http://www.w3.org/2000/svg" width="1600" height="3200" font-family="DejaVu Sans, sans-serif" fill="#19191e">"##);
    for (i, (titulo, dir, sol, sg, mut ch)) in vistas.into_iter().enumerate() {
        let centro = if dir[0] == 0.0 { cx } else { cy };
        let o = [(cx + dir[0] * 60.0) as f32, (cy + dir[1] * 60.0) as f32, zc as f32];
        let img = render(casa, &Camara::olhar(o, [cx as f32, cy as f32, zc as f32], k as f32, true), 1600, 800, sol);
        let b64 = base64::engine::general_purpose::STANDARD.encode(img.png()?);
        let top = 800.0 * i as f64;
        let px = |c: f64| 800.0 + sg * (c - centro) * k;
        let pz = |z: f64| top + 400.0 - (z - zc) * k;
        write!(s, r##"<image x="0" y="{top}" width="1600" height="800" href="data:image/png;base64,{b64}"/><rect x="0" y="{}" width="1600" height="{}" fill="#fafaf8"/><line x1="0" x2="1600" y1="{g}" y2="{g}" stroke="#19191e" stroke-width="3"/>"##, pz(-0.02), top + 800.0 - pz(-0.02), g = pz(0.0))?;
        ch.sort_by(f64::total_cmp);
        ch.dedup_by(|a, b| (*a - *b).abs() < 0.01);
        let mut xs: Vec<(f64, f64)> = ch.iter().map(|&c| (px(c), c)).collect();
        xs.sort_by(|a, b| a.0.total_cmp(&b.0));
        let cota = |s: &mut String, a: f64, b: f64, y: f64, t: String, f: &str| {
            let _ = write!(s, r##"<line x1="{a}" x2="{b}" y1="{y}" y2="{y}" stroke="#19191e" stroke-width="2"/>"##);
            for x in [a, b] { let _ = write!(s, r##"<path d="M{x},{} V{} M{},{} l16,-16" stroke="#19191e" stroke-width="2" fill="none"/>"##, y - 30.0, y + 8.0, x - 8.0, y + 8.0); }
            let _ = write!(s, r#"<text x="{}" y="{}" font-size="24" font-weight="{f}" text-anchor="middle">{t}</text>"#, (a + b) / 2.0, y - 6.0);
        };
        let y = pz(-0.8);
        for par in xs.windows(2) { cota(&mut s, par[0].0, par[1].0, y, n2((par[1].1 - par[0].1).abs()), "normal"); }
        if xs.len() > 2 { cota(&mut s, xs[0].0, xs[xs.len() - 1].0, y + 52.0, format!("total {}", n2((xs[xs.len() - 1].1 - xs[0].1).abs())), "bold"); }
        let limite = xs[0].0 - 40.0;
        let mut niveis = vec![(0.0, "terreno")];
        if extra == 0.0 { niveis.extend([(0.3, "piso"), (2.5, "verga"), (3.1, "tecto"), (3.82, "platibanda"), (4.68, "pilar")]); }
        else {
            for k in 0..p.n_pisos() { niveis.push((0.3 + 3.0 * k as f64, "piso")); }
            niveis.extend([(3.1 + extra, "tecto"), (3.82 + extra, "platibanda")]);
        }
        for (z, l) in niveis {
            write!(s, r##"<line x1="20" x2="{limite}" y1="{a}" y2="{a}" stroke="#78787d"/><text x="22" y="{}" font-size="16">+{} {l}</text>"##, pz(z) - 3.0, n2(z), a = pz(z))?;
        }
        write!(s, r#"<text x="800" y="{}" font-size="34" font-weight="bold" text-anchor="middle">{titulo}</text>"#, top + 52.0)?;
    }
    s.push_str("</svg>");
    Ok(s)
}
