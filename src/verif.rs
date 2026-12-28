//! Estados limites de utilização, punçoamento e amarração.
//! Flecha: interpolação entre secção não fendilhada e fendilhada (EC2 7.4.3), usada também no perfil REBAP.
use crate::normas::{Familia, Norma};

const ES: f64 = 200e6; // kPa
const FLUENCIA: f64 = 2.5;

fn area(fi: u32) -> f64 { std::f64::consts::PI * (fi as f64 / 2000.0).powi(2) }

/// (flecha a longo prazo em m, limite em m) de vão simplesmente apoiado com carga de serviço w (kN/m).
pub fn flecha(n: &Norma, w: f64, vao: f64, b: f64, h: f64, d: f64, as_: f64) -> (f64, f64) {
    let e = n.ecm / (1.0 + FLUENCIA);
    let m = w * vao * vao / 8.0;
    let ig = b * h.powi(3) / 12.0;
    let mcr = n.fctm * b * h * h / 6.0;
    let f = |i: f64| 5.0 * w * vao.powi(4) / (384.0 * e * i);
    let d_elast = f(ig);
    let flecha = if m <= mcr { d_elast } else {
        let ae = ES / e;
        let rho = as_ / (b * d);
        let x = d * ae * rho * ((1.0 + 2.0 / (ae * rho)).sqrt() - 1.0);
        let icr = b * x.powi(3) / 3.0 + ae * as_ * (d - x).powi(2);
        let z = 1.0 - 0.5 * (mcr / m).powi(2);
        z * f(icr) + (1.0 - z) * d_elast
    };
    let limite = match n.familia { Familia::RsaRebap => (vao / 400.0).min(0.015), Familia::Eurocodigo => vao / 250.0 };
    (flecha, limite)
}

/// (abertura de fenda em mm, limite em mm). `s` é o afastamento entre varões (m), `c` o recobrimento (m).
pub fn fenda(n: &Norma, m: f64, b: f64, h: f64, d: f64, as_: f64, fi: u32, s: f64, c: f64, ambiente: u8) -> (f64, f64) {
    let limite = match n.familia { Familia::RsaRebap => match ambiente { 1 => 0.3, 2 => 0.2, _ => 0.1 }, Familia::Eurocodigo => if ambiente == 1 { 0.4 } else { 0.3 } };
    let mcr = n.fctm * b * h * h / 6.0;
    if m <= mcr { return (0.0, limite); }
    let ae = ES / n.ecm;
    let rho = as_ / (b * d);
    let x = d * ae * rho * ((1.0 + 2.0 / (ae * rho)).sqrt() - 1.0);
    let sigma = m / (as_ * (d - x / 3.0));
    let ac_ef = b * (2.5 * (h - d)).min((h - x) / 3.0);
    let rho_ef = as_ / ac_ef;
    let fi_m = fi as f64 / 1000.0;
    let w = match n.familia {
        // REBAP art. 70: wk = 1,7 srm eps_sm
        Familia::RsaRebap => {
            let srm = 2.0 * (c + s.min(15.0 * fi_m) / 10.0) + 0.4 * 0.125 * fi_m / rho_ef;
            let eps = sigma / ES * (1.0 - 0.5 * (mcr / m).powi(2)).max(0.4);
            1.7 * srm * eps
        }
        // EN 1992-1-1 7.3.4
        Familia::Eurocodigo => {
            let sr = 3.4 * c + 0.425 * 0.8 * 0.5 * fi_m / rho_ef;
            let eps = ((sigma - 0.4 * n.fctm / rho_ef * (1.0 + ae * rho_ef)) / ES).max(0.6 * sigma / ES);
            sr * eps
        }
    };
    (w * 1000.0, limite)
}

/// Punçoamento de sapata quadrada (lado b, altura útil d) sob pilar quadrado a: relação actuante/resistente.
pub fn punconamento(n: &Norma, nsd: f64, b: f64, a: f64, d: f64, as_m: f64) -> f64 {
    let pi = std::f64::consts::PI;
    let relacao = |r: f64| {
        let dentro = a * a + 4.0 * a * r + pi * r * r;
        let v = nsd * (1.0 - dentro / (b * b)).max(0.0);
        let u = 4.0 * a + 2.0 * pi * r;
        let resiste = match n.familia {
            // art. 54: tau1 (1,6 - d) d u, perímetro a d/2
            Familia::RsaRebap => 0.65e3 * (1.6 - d).max(1.0) * d * u,
            // 6.4.4(2): vRd,c 2d/r
            Familia::Eurocodigo => n.vrd_c(1.0, d, as_m) / d * (2.0 * d / r).max(1.0) * u * d,
        };
        v / resiste
    };
    match n.familia {
        Familia::RsaRebap => relacao(d / 2.0),
        Familia::Eurocodigo => (1..=8).map(|i| relacao(d * i as f64 / 4.0)).fold(nsd / (4.0 * a * d) / (0.27 * n.sigma_c), f64::max),
    }
}

/// Comprimento de amarração de varão recto, de alta aderência, em boas condições (m).
pub fn amarracao(n: &Norma, fi: u32) -> f64 { (fi as f64 / 4000.0 * n.fyd / n.fbd).max(10.0 * fi as f64 / 1000.0).max(0.10) }

pub fn emenda(n: &Norma, fi: u32) -> f64 { 1.5 * amarracao(n, fi) }

pub fn area_varoes(n: u32, fi: u32) -> f64 { n as f64 * area(fi) }

#[cfg(test)]
mod testes {
    use crate::normas::{EUROCODIGO, RSA_REBAP};
    /// Conferido à mão: fbd = 2,41 MPa, fsyd = 348 MPa, Ø12 -> lb = 433 mm.
    #[test]
    fn amarracao_rebap() { assert!((super::amarracao(&RSA_REBAP, 12) - 0.433).abs() < 0.003); }
    /// Secção não fendilhada: 5 w L^4 / (384 E I) com w=2, L=3, h=0,15: 0,86 mm.
    #[test]
    fn flecha_elastica() {
        let (f, lim) = super::flecha(&RSA_REBAP, 2.0, 3.0, 1.0, 0.15, 0.12, 2e-4);
        assert!((f * 1000.0 - 0.86).abs() < 0.02, "{}", f * 1000.0);
        assert!((lim - 0.0075).abs() < 1e-9);
    }
    #[test]
    fn mais_aco_menos_fenda() {
        let w = |a| super::fenda(&EUROCODIGO, 20.0, 1.0, 0.15, 0.11, a, 10, 0.15, 0.03, 2).0;
        assert!(w(4e-4) > w(8e-4));
    }
}
