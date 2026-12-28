//! Plantas reais para inspiração (selecção do conjunto ResPlan, CC BY 4.0; ver biblioteca/LICENCA.md).
use serde::Deserialize;

const DADOS: &str = include_str!("../biblioteca/plantas.json");

#[derive(Deserialize)]
pub struct Planta { pub id: u32, pub q: u32, pub wc: u32, pub area: f64, pub l: f64, pub p: f64,
    pub div: Vec<(String, Vec<(f64, f64)>)>, pub jan: Vec<Vec<(f64, f64)>>, pub por: Vec<Vec<(f64, f64)>> }

pub fn carregar() -> Vec<Planta> { serde_json::from_str(DADOS).expect("biblioteca de plantas") }

fn caixa(p: &[(f64, f64)]) -> (f64, f64, f64, f64) { p.iter().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |a, q| (a.0.min(q.0), a.1.min(q.1), a.2.max(q.0), a.3.max(q.1))) }
/// As caixas estão a menos de `f` metros uma da outra.
fn perto(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64), f: f64) -> bool { a.0 - f < b.2 && b.0 - f < a.2 && a.1 - f < b.3 && b.1 - f < a.3 }

pub struct Leitura { pub com_janela: (usize, usize), pub cozinha_na_sala: bool, pub humidas_juntas: bool }
pub fn ler(p: &Planta) -> Leitura {
    let jan: Vec<_> = p.jan.iter().map(|j| caixa(j)).collect();
    let de = |t: &'static str| p.div.iter().filter(move |d| d.0 == t).map(|d| caixa(&d.1));
    let hab: Vec<_> = de("quarto").chain(de("sala")).collect();
    Leitura { com_janela: (hab.iter().filter(|h| jan.iter().any(|j| perto(**h, *j, 0.35))).count(), hab.len()),
        cozinha_na_sala: de("cozinha").any(|c| de("sala").any(|s| perto(c, s, 0.3))),
        humidas_juntas: de("cozinha").any(|c| de("wc").any(|w| perto(c, w, 0.35))) }
}
fn pontos(l: &Leitura) -> f64 { 3.0 * l.com_janela.0 as f64 / l.com_janela.1.max(1) as f64 + l.cozinha_na_sala as u8 as f64 + l.humidas_juntas as u8 as f64 }

/// Até `n` plantas com esse número de quartos, perto da área pedida e com formas diferentes.
pub fn escolher<'a>(todas: &'a [Planta], quartos: u32, area: f64, n: usize) -> Vec<&'a Planta> {
    let mut c: Vec<&Planta> = todas.iter().filter(|p| p.q == quartos).collect();
    c.sort_by(|a, b| {
        let v = |p: &Planta| (p.area - area).abs() / area * 10.0 - pontos(&ler(p));
        v(a).total_cmp(&v(b)).then(a.id.cmp(&b.id))
    });
    let mut r: Vec<&Planta> = Vec::new();
    for p in c {
        if r.iter().any(|o| (o.l / o.p - p.l / p.p).abs() < 0.12 && o.div.len() == p.div.len()) { continue; }
        r.push(p);
        if r.len() == n { break; }
    }
    r
}

pub fn texto(l: &[&Planta]) -> String {
    let sn = |b: bool| if b { "sim" } else { "não" };
    l.iter().enumerate().map(|(i, p)| { let x = ler(p); format!("{}. ResPlan n.º {}: {} quartos, {} WC, {:.0} m², {:.1} × {:.1} m; janela em {}/{} compartimentos habitáveis; cozinha junto à sala: {}; cozinha junto a WC: {}\n",
        i + 1, p.id, p.q, p.wc, p.area, p.l, p.p, x.com_janela.0, x.com_janela.1, sn(x.cozinha_na_sala), sn(x.humidas_juntas)) }).collect()
}

pub fn folha(l: &[&Planta], titulo: &str) -> String {
    const CW: f64 = 520.0;
    const CH: f64 = 500.0;
    let linhas = l.len().div_ceil(3).max(1);
    let (w, h) = (3.0 * CW, 90.0 + linhas as f64 * CH + 40.0);
    let mut s = format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.0}" height="{h:.0}" font-family="DejaVu Sans, sans-serif" fill="#111"><rect width="100%" height="100%" fill="#fff"/><text x="30" y="55" font-size="32" font-weight="bold">{titulo}</text>"##);
    for (i, p) in l.iter().enumerate() {
        let (ox, oy) = ((i % 3) as f64 * CW, 90.0 + (i / 3) as f64 * CH);
        let k = ((CW - 60.0) / p.l).min((CH - 100.0) / p.p);
        let (dx, dy) = (ox + (CW - p.l * k) / 2.0, oy + 20.0 + (CH - 100.0 - p.p * k) / 2.0);
        let pts = |v: &[(f64, f64)]| v.iter().map(|q| format!("{:.1},{:.1}", dx + q.0 * k, dy + q.1 * k)).collect::<Vec<_>>().join(" ");
        for (t, v) in &p.div {
            let cor = match t.as_str() { "sala" => "#fde7b0", "quarto" => "#cfe3f7", "cozinha" => "#f7c9c0", "wc" => "#c9ecd9", "varanda" => "#e4e4e4", _ => "#e8dcf2" };
            s += &format!(r##"<polygon points="{}" fill="{cor}" stroke="#222" stroke-width="3"/>"##, pts(v));
        }
        for v in &p.jan { s += &format!(r##"<polygon points="{}" fill="#1565c0"/>"##, pts(v)); }
        for v in &p.por { s += &format!(r##"<polygon points="{}" fill="#8d5524"/>"##, pts(v)); }
        for (t, v) in &p.div { let b = caixa(v); if (b.2 - b.0) * k > 60.0 { s += &format!(r##"<text x="{:.0}" y="{:.0}" font-size="15" text-anchor="middle">{t}</text>"##, dx + (b.0 + b.2) / 2.0 * k, dy + (b.1 + b.3) / 2.0 * k + 5.0); } }
        s += &format!(r##"<text x="{:.0}" y="{:.0}" font-size="20" text-anchor="middle" font-weight="bold">{}. {} quartos · {:.0} m² · {:.1} × {:.1} m</text>"##, ox + CW / 2.0, oy + CH - 45.0, i + 1, p.q, p.area, p.l, p.p);
    }
    s += &format!(r##"<text x="30" y="{:.0}" font-size="16">Fonte: ResPlan (CC BY 4.0), convertido e simplificado. Escala aproximada. Inspiração, não é projecto verificado.</text></svg>"##, h - 16.0);
    s
}

#[cfg(test)]
mod testes {
    #[test]
    fn biblioteca_de_plantas() {
        let t = super::carregar();
        assert!(t.len() > 500);
        let r = super::escolher(&t, 3, 110.0, 6);
        assert!(r.len() == 6 && r.iter().all(|p| p.q == 3 && (p.area - 110.0).abs() < 40.0));
    }
}
