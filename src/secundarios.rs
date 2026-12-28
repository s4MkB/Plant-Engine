//! Elementos secundários: lintéis sobre os vãos, platibanda (pilaretes e cinta de coroamento) e base do reservatório.
use crate::estrutura::{flexao, Estrutura};
use crate::Projecto;

pub struct Lintel { pub vao: f64, pub quantos: usize, pub comp: f64, pub h: f64, pub w: f64, pub msd: f64, pub fi: u32, pub n: u32 }
pub struct Platibanda { pub altura: f64, pub perimetro: f64, pub espaco: f64, pub msd: f64, pub mrd: f64, pub pilaretes: usize }
pub struct Reservatorio { pub litros: f64, pub lado: f64, pub h: f64, pub tensao: f64 }
pub struct Secundarios { pub lintels: Vec<Lintel>, pub platibanda: Platibanda, pub reservatorio: Reservatorio }

const APOIO: f64 = 0.15;
const ALVENARIA: f64 = 14.0; // kN/m³

pub fn calcular(p: &Projecto, e: &Estrutura, vento_kpa: f64) -> Secundarios {
    let n = &e.norma;
    let mut vaos: Vec<f64> = p.pisos_todos().iter().flat_map(|f| f.portas.iter().map(|q| q.largura).chain(f.janelas.iter().map(|q| q.largura)).collect::<Vec<_>>()).map(|v| (v * 20.0).round() / 20.0).collect();
    vaos.sort_by(f64::total_cmp);
    let mut lintels: Vec<Lintel> = Vec::new();
    for v in vaos {
        if let Some(l) = lintels.last_mut() { if (l.vao - v).abs() < 0.01 { l.quantos += 1; continue; } }
        let comp = v + 2.0 * APOIO;
        let h: f64 = if v <= 1.8 { 0.15 } else { 0.25 };
        // alvenaria em arco de descarga: carga triangular, tomada como uniforme na altura de 0,6 L (máximo 1,0 m); mais 25 %
        let w = n.gama_g * (0.15 * (0.6 * comp).min(1.0) * ALVENARIA * 1.25 + 0.15 * h * 25.0);
        let msd = w * (v + APOIO).powi(2) / 8.0;
        let d = h - e.recobrimento - 0.011;
        let as_ = flexao(n, msd, 0.15, d).unwrap_or(f64::NAN).max(n.rho_min * 0.15 * d);
        let (fi, num) = [(8u32, 2u32), (10, 2), (12, 2), (12, 3), (16, 2)].into_iter().find(|&(fi, k)| fi >= 10 && crate::verif::area_varoes(k, fi) >= as_).unwrap_or((16, 3));
        lintels.push(Lintel { vao: v, quantos: 1, comp, h, w, msd, fi, n: num });
    }
    // platibanda: consola vertical; o vento (coeficiente global 1,5) é levado pelos pilaretes
    let topo = e.niveis - 1;
    let mut perimetro = 0.0;
    for l in e.lajes.iter().filter(|l| l.nivel == topo) {
        for (k, comp) in [l.y1 - l.y0, l.y1 - l.y0, l.x1 - l.x0, l.x1 - l.x0].into_iter().enumerate() { if !l.continua[k] { perimetro += comp; } }
    }
    let altura = 0.8;
    let momento = |s: f64| 1.5 * vento_kpa * 1.5 * s * altura * altura / 2.0;
    let d: f64 = 0.11;
    let mrd = crate::verif::area_varoes(2, 8) * n.fyd * 0.9 * d;
    let mut espaco: f64 = 2.0;
    while momento(espaco) > mrd && espaco > 0.8 { espaco -= 0.1; }
    let platibanda = Platibanda { altura, perimetro, espaco, msd: momento(espaco), mrd, pilaretes: (perimetro / espaco).ceil() as usize };
    let quartos = p.todas_divisoes().filter(|d| d.tipo == "quarto" || d.tipo == "suite").count().max(1);
    let litros = ((2 * quartos) as f64 * 125.0 / 500.0).ceil() * 500.0;
    // diâmetro do reservatório cilíndrico com altura ≈ 1,4 D, mais 15 cm de cada lado
    let lado = ((4.0 * litros / 1000.0 / (std::f64::consts::PI * 1.4)).cbrt() * 1.0).max(0.9);
    let lado = ((lado + 0.3) * 20.0).ceil() / 20.0;
    let reservatorio = Reservatorio { litros, lado, h: 0.12, tensao: (litros / 100.0 + lado * lado * 0.12 * 25.0) / (lado * lado) };
    Secundarios { lintels, platibanda, reservatorio }
}
