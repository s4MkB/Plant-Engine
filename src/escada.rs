//! Escada em U (dois lanços e um patamar): geometria e pré-dimensionamento da laje.
use crate::{Divisao, PAREDE};

/// Altura de piso a piso (m).
pub const PISO: f64 = 3.0;
pub const H_LAJE: f64 = 0.18;

pub struct Escada { pub espelhos: u32, pub espelho: f64, pub cobertor: f64, pub largura: f64, pub patamar: f64,
    /// os lanços correm segundo y (senão segundo x)
    pub ao_longo_y: bool, pub x0: f64, pub y0: f64, pub l: f64, pub p: f64 }

pub fn dimensionar(d: &Divisao) -> Result<Escada, String> {
    let (l, p) = (d.l - PAREDE, d.p - PAREDE);
    let ao_longo_y = p >= l;
    let (comp, larg) = if ao_longo_y { (p, l) } else { (l, p) };
    let espelhos = (PISO / 0.175).ceil() as u32 + (PISO / 0.175).ceil() as u32 % 2;
    let espelho = PISO / espelhos as f64;
    let cobertor = 0.28;
    let lanco = (espelhos / 2 - 1) as f64 * cobertor;
    let largura = (larg - 0.05) / 2.0;
    let patamar = comp - lanco;
    if largura < 0.90 - 1e-6 { return Err(format!("escada: lanços com {largura:.2} m, mínimo 0,90 m (a divisão precisa de {:.2} m de largura entre eixos)", 2.0 * 0.90 + 0.05 + PAREDE)); }
    if patamar < largura - 1e-6 { return Err(format!("escada: patamar com {patamar:.2} m, menor que o lanço (a divisão precisa de {:.2} m de comprimento entre eixos)", lanco + largura + PAREDE)); }
    let chegada = comp - lanco - largura.max(1.0).min(patamar);
    if chegada < 0.90 - 1e-6 { return Err(format!("escada: patim de entrada com {chegada:.2} m, mínimo 0,90 m (a divisão precisa de {:.2} m de comprimento entre eixos)", lanco + 0.90 + largura.max(1.0) + PAREDE)); }
    Ok(Escada { espelhos, espelho, cobertor, largura, patamar: largura.max(1.0).min(patamar), ao_longo_y, x0: d.x + PAREDE / 2.0, y0: d.y + PAREDE / 2.0, l, p })
}

impl Escada {
    /// Passa de (ao longo, através) para (x, y) da casa.
    pub fn xy(&self, u: f64, v: f64) -> (f64, f64) { if self.ao_longo_y { (self.x0 + v, self.y0 + u) } else { (self.x0 + u, self.y0 + v) } }
    fn largura_total(&self) -> f64 { if self.ao_longo_y { self.l } else { self.p } }
    /// Degraus: (u0, u1, v0, v1, altura do topo acima do piso de partida).
    pub fn degraus(&self) -> Vec<(f64, f64, f64, f64, f64)> {
        let n = self.espelhos / 2 - 1;
        let (lt, b, c) = (self.largura_total(), self.cobertor, self.largura);
        // a chegada deixa livre o patim de piso junto à porta
        let fim = (n as f64 * b) + (if self.ao_longo_y { self.p } else { self.l } - n as f64 * b - self.patamar);
        let ini = fim - n as f64 * b;
        let mut v = Vec::new();
        for i in 0..n { let u = ini + i as f64 * b; v.push((u, u + b, 0.0, c, (i + 1) as f64 * self.espelho)); }
        v.push((fim, fim + self.patamar, 0.0, lt, (n + 1) as f64 * self.espelho));
        for i in 0..n { let u = fim - (i + 1) as f64 * b; v.push((u, u + b, lt - c, lt, (n + 2 + i) as f64 * self.espelho)); }
        v
    }
    /// Vão de cálculo de um lanço, na horizontal.
    pub fn vao(&self) -> f64 { (self.espelhos / 2 - 1) as f64 * self.cobertor + self.patamar }
    /// (peso próprio e revestimento, sobrecarga) em kN/m² de projecção horizontal.
    pub fn cargas(&self) -> (f64, f64) {
        let cos = self.cobertor / self.cobertor.hypot(self.espelho);
        (25.0 * (H_LAJE / cos + self.espelho / 2.0) + 1.5, 3.0)
    }
    pub fn area(&self) -> f64 { self.l * self.p }
}

#[cfg(test)]
mod testes {
    #[test]
    fn escada_de_3m() {
        let d = crate::Divisao { id: "e".into(), nome: "Escada".into(), tipo: "escada".into(), x: 0.0, y: 0.0, l: 2.2, p: 4.4 };
        let e = super::dimensionar(&d).unwrap();
        assert_eq!(e.espelhos, 18);
        assert!((e.espelho - 3.0 / 18.0).abs() < 1e-9 && (0.60..=0.65).contains(&(2.0 * e.espelho + e.cobertor)));
        let topo = e.degraus().last().unwrap().4;
        assert!((topo + e.espelho - 3.0).abs() < 1e-9);
    }
}
