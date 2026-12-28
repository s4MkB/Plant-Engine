//! Dimensionamento completo da escada em U: lanços, viga de patamar, viga de chegada,
//! sapata de arranque e geometria de cada ferro (a mesma que se desenha e se mede).
use crate::escada::Escada;
use crate::estrutura::{flexao, Pilar};
use crate::normas::Norma;
use crate::verif::{self, amarracao};

fn area(fi: u32) -> f64 { std::f64::consts::PI * (fi as f64 / 2000.0).powi(2) }
fn teto(v: f64, p: f64) -> f64 { (v / p - 1e-9).ceil() * p }

/// Verificações de uma faixa ou viga simplesmente apoiada.
#[derive(Clone)]
pub struct Verif { pub vao: f64, pub b: f64, pub h: f64, pub d: f64, pub psd: f64, pub pserv: f64, pub msd: f64, pub as_nec: f64, pub as_min: f64, pub as_ef: f64,
    pub vsd: f64, pub vrd: f64, pub flecha: (f64, f64), pub fenda: (f64, f64) }
impl Verif {
    pub fn ok(&self) -> bool { self.as_ef >= self.as_nec.max(self.as_min) - 1e-9 && self.flecha.0 <= self.flecha.1 && self.fenda.0 <= self.fenda.1 }
}

pub struct Viga { pub v: Verif, pub inf: (u32, u32), pub estribos: f64 }
pub struct Sapata { pub b: f64, pub h: f64, pub n_serv: f64, pub tensao: f64, pub long: u32, pub transv: f64 }
/// Ferro no corte de um lanço: (u, z) em metros. `por_lanco` = varões ou quantidade por lanço.
#[derive(Clone)]
pub struct Ferro { pub ref_: &'static str, pub funcao: &'static str, pub fi: u32, pub por_lanco: u32, pub pts: Vec<(f64, f64)> }
impl Ferro { pub fn comp(&self) -> f64 { self.pts.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum() } }

pub struct Projecto {
    pub n: usize, pub b: f64, pub e: f64, pub largura: f64, pub patamar: f64, pub h: f64, pub c: f64,
    pub g: f64, pub q: f64, pub laje: Verif, pub principal: (u32, f64), pub distrib: (u32, f64), pub superior: (u32, f64),
    pub vp: Viga, pub vc: Viga, pub sapata: Sapata,
    /// armaduras do 1.º lanço (sobe para o patamar) e do 2.º (sai do patamar para o piso)
    pub lanco1: Vec<Ferro>, pub lanco2: Vec<Ferro>,
    pub pisos: u32, pub pilares_patamar: usize, /// índices dos pilares das extremidades da viga de patamar (pilares curtos)
    pub curtos: Vec<usize>, pub vao_vigas: f64, pub alertas: Vec<String>,
}

fn verificar(n: &Norma, vao: f64, b: f64, h: f64, d: f64, psd: f64, pserv: f64, as_ef: f64, fi: u32, s: f64, c: f64, amb: u8) -> Verif {
    let msd = psd * vao * vao / 8.0;
    let as_nec = flexao(n, msd, b, d).unwrap_or(f64::INFINITY);
    Verif { vao, b, h, d, psd, pserv, msd, as_nec, as_min: n.rho_min * b * d, as_ef, vsd: psd * vao / 2.0, vrd: n.vrd_c(b, d, as_ef),
        flecha: verif::flecha(n, pserv, vao, b, h, d, as_ef), fenda: verif::fenda(n, pserv * vao * vao / 8.0, b, h, d, as_ef, fi, s, c, amb) }
}

fn viga(n: &Norma, vao: f64, reaccao: (f64, f64), c: f64, amb: u8, h_min: f64) -> Viga {
    const BW: f64 = 0.20;
    let mut h = teto((vao / 10.0).max(0.30).max(h_min), 0.05);
    loop {
        let d = h - c - 0.016;
        let pp = 25.0 * BW * h;
        let (psd, ps) = (reaccao.0 + n.gama_g * pp, reaccao.1 + pp);
        let msd = psd * vao * vao / 8.0;
        let nec = flexao(n, msd, BW, d).unwrap_or(f64::INFINITY).max(n.rho_min * BW * d);
        // 2 a 4 varões
        for fi in [10u32, 12, 16, 20] {
            let k = (nec / area(fi)).ceil().max(2.0) as u32;
            if k > 4 { continue; }
            let s = (BW - 2.0 * c) / (k - 1) as f64;
            let v = verificar(n, vao, BW, h, d, psd, ps, k as f64 * area(fi), fi, s, c, amb);
            if v.ok() && v.vsd <= n.vrd_max(BW, d) || h >= 0.60 {
                let estribos = n.estribos(v.vsd, BW, d, v.as_ef, 2.0 * area(6));
                return Viga { v, inf: (k, fi), estribos };
            }
        }
        h += 0.05;
    }
}

pub fn calcular(g: &Escada, n: &Norma, c: f64, amb: u8, solo: f64, pilares: &[Pilar], pisos: u32, c_eixos: (f64, f64, f64, f64)) -> Projecto {
    let (b, e, nn) = (g.cobertor, g.espelho, (g.espelhos / 2 - 1) as usize);
    let cos = b / b.hypot(e);
    let l = g.vao();
    let mut alertas = Vec::new();
    // laje: procura a menor espessura e a armadura que cumprem resistência, flecha e fendilhação
    // para cada espessura, a armadura mais leve que cumpre; fica a solução mais barata (betão + aço)
    let carga = |h: f64| (25.0 * (h / cos + e / 2.0) + 1.5, 3.0);
    let mut melhor: Option<(f64, f64, Verif, (u32, f64))> = None;
    for k in 0..=10 {
        let h = 0.15 + 0.01 * k as f64;
        let (cg, cq) = carga(h);
        let (psd, ps) = (n.gama_g * cg + n.gama_q * cq, cg + cq);
        let mut opcoes = [(10u32, 0.20), (10, 0.15), (10, 0.125), (10, 0.10), (12, 0.15), (12, 0.125), (12, 0.10)];
        opcoes.sort_by(|a, b| (area(a.0) / a.1).total_cmp(&(area(b.0) / b.1)));
        for (fi, s) in opcoes {
            let v = verificar(n, l, 1.0, h, h - c - fi as f64 / 2000.0, psd, ps, area(fi) / s, fi, s, c, amb);
            if v.ok() && v.vsd <= v.vrd {
                // custo relativo por m²: 150 por m³ de betão, 1,2 por kg de aço
                let custo = 150.0 * h + 1.2 * 7850.0 * v.as_ef;
                if melhor.as_ref().map_or(true, |m| custo < m.0) { melhor = Some((custo, h, v, (fi, s))); }
                break;
            }
        }
    }
    let (h, laje, principal) = match melhor {
        Some((_, h, v, p)) => (h, v, p),
        None => {
            alertas.push(format!("escada: laje até 25 cm não verifica para o vão de {l:.2} m"));
            let (cg, cq) = carga(0.25);
            (0.25, verificar(n, l, 1.0, 0.25, 0.25 - c - 0.006, n.gama_g * cg + n.gama_q * cq, cg + cq, area(12) / 0.10, 12, 0.10, c, amb), (12, 0.10))
        }
    };
    let (cg, cq) = carga(h);
    let dist = (laje.as_ef / 5.0).max(n.rho_min * laje.d);
    let distrib = (8u32, ((area(8) / dist / 0.025).floor() * 0.025).min(0.25));
    let superior = (10u32, ((area(10) / (0.3 * laje.as_ef).max(n.rho_min * laje.d) / 0.025).floor() * 0.025).min(0.20));
    // vigas: vão entre eixos, na largura da caixa de escada
    let vao_vigas = if g.ao_longo_y { c_eixos.2 } else { c_eixos.3 };
    let r = (laje.psd * l / 2.0, laje.pserv * l / 2.0);
    let vp = viga(n, vao_vigas, r, c, amb, 0.30);
    // a viga de chegada tem de envolver o fundo inclinado do lanço
    let vc = viga(n, vao_vigas, r, c, amb, e + h / cos);
    // sapata corrida do arranque, por metro de largura
    let ns = laje.pserv * l / 2.0 + 25.0 * 0.20 * 0.30;
    let bs = teto((ns * 1.1 / solo).max(0.40), 0.05);
    let sapata = Sapata { b: bs, h: 0.25, n_serv: ns, tensao: ns * 1.1 / bs, long: 4, transv: 0.20 };

    // ferros
    let larg_util = g.largura - 2.0 * c;
    let por = |s: f64| (larg_util / s).floor() as u32 + 1;
    let (fi, s) = principal;
    let lb = amarracao(n, fi);
    let cc = c + fi as f64 / 2000.0;
    let topo = (nn + 1) as f64 * e;
    let dv = h / cos;
    let comp = nn as f64 * b;
    let fim = comp + g.patamar;
    // face inferior inclinada dos degraus: z = u e/b - dv; face superior útil: z = u e/b - cc
    let inf = |u: f64| u * e / b - dv + cc / cos;
    let sup = |u: f64| u * e / b - cc / cos;
    let u_de = |z: f64, f0: f64| (z - f0) * b / e; // inverso das rectas
    let inf0 = inf(0.0);
    let sup0 = sup(0.0);

    // 1.º lanço
    let z_alto = topo - cc;
    let u_cruz = u_de(z_alto, inf0);
    let zp = topo - h + cc;
    let u_quebra = (topo - h + dv) * b / e;
    let zarr = -0.18;
    let mut lanco1 = vec![
        Ferro { ref_: "E1", funcao: "inferior do 1.º lanço, arranque na sapata", fi, por_lanco: por(s),
            pts: vec![(u_de(zarr, inf0) - 0.15, zarr), (u_de(zarr, inf0), zarr), (u_cruz, z_alto), (u_cruz + lb, z_alto)] },
    ];
    // ferro do patamar: recto até encontrar a face superior inclinada e desce por ela
    let u_enc = u_de(zp, sup0).min(u_quebra);
    let resto = (lb - (u_quebra - u_enc)).max(0.15);
    lanco1.push(Ferro { ref_: "E2", funcao: "inferior do patamar, cruza na quebra", fi, por_lanco: por(s),
        pts: vec![(fim + 0.17, zp + 0.15), (fim + 0.17, zp), (u_enc, zp), (u_enc - resto * cos, zp - resto * cos * e / b)] });
    let q4 = l / 4.0;
    let (fs, ss) = superior;
    let lbs = amarracao(n, fs);
    lanco1.push(Ferro { ref_: "E3", funcao: "superior no arranque", fi: fs, por_lanco: por(ss), pts: vec![(u_de(zarr, sup0) - 0.15, zarr), (u_de(zarr, sup0), zarr), (q4, sup(q4))] });
    lanco1.push(Ferro { ref_: "E4", funcao: "superior no patamar", fi: fs, por_lanco: por(ss), pts: vec![(fim - q4, topo - c - 0.005), (fim + 0.16, topo - c - 0.005), (fim + 0.16, topo - c - 0.005 - lbs.max(0.20))] });

    // 2.º lanço: u = 0 na quebra junto ao patamar (à esquerda), z = 0 no topo do patamar
    let zb = -h + cc;
    let z_cheg = topo - cc;
    let lanco2 = vec![
        Ferro { ref_: "E5", funcao: "inferior contínuo, patamar e 2.º lanço, até à viga de chegada", fi, por_lanco: por(s),
            pts: vec![(-g.patamar - 0.17, zb + 0.15), (-g.patamar - 0.17, zb), (u_de(zb, inf0), zb), (comp + 0.15, inf(comp + 0.15)), (comp + 0.15, z_cheg), (comp + 0.15 + (lb - (z_cheg - inf(comp + 0.15))).max(0.15), z_cheg)] },
        Ferro { ref_: "E6", funcao: "superior no patamar (2.º lanço)", fi: fs, por_lanco: por(ss), pts: vec![(-g.patamar - 0.16, -c - 0.005 - lbs.max(0.20)), (-g.patamar - 0.16, -c - 0.005), (-g.patamar + q4, -c - 0.005)] },
        Ferro { ref_: "E7", funcao: "superior na chegada", fi: fs, por_lanco: por(ss), pts: vec![(comp - q4, sup(comp - q4)), (comp + 0.16, sup(comp + 0.16).min(z_cheg)), (comp + 0.16, sup(comp + 0.16).min(z_cheg) - lbs.max(0.20))] },
    ];
    // pilares na linha da viga de patamar
    let (x0, y0, lx, ly) = c_eixos;
    let curtos: Vec<usize> = pilares.iter().enumerate().filter(|(_, p)| {
        if g.ao_longo_y { (p.y - (y0 + ly)).abs() < 0.11 && p.x >= x0 - 0.11 && p.x <= x0 + lx + 0.11 }
        else { (p.x - (x0 + lx)).abs() < 0.11 && p.y >= y0 - 0.11 && p.y <= y0 + ly + 0.11 }
    }).map(|(i, _)| i).collect();
    let pilares_patamar = curtos.len();
    if pilares_patamar < 2 { alertas.push("escada: faltam pilares nas duas extremidades da viga de patamar; prever pilaretes de apoio e recalcular".into()); }
    for (nome, v) in [("viga de patamar", &vp.v), ("viga de chegada", &vc.v)] { if !v.ok() { alertas.push(format!("escada: {nome} não verifica; rever secção")); } }
    Projecto { n: nn, b, e, largura: g.largura, patamar: g.patamar, h, c, g: cg, q: cq, laje, principal, distrib, superior, vp, vc, sapata, lanco1, lanco2, pisos, pilares_patamar, curtos, vao_vigas, alertas }
}

impl Projecto {
    /// Varões de distribuição de um lanço (e do patamar).
    pub fn n_distrib(&self) -> u32 { let inclinado = (self.n as f64 * self.b).hypot(self.n as f64 * self.e) + self.patamar; (inclinado / self.distrib.1).floor() as u32 + 1 }
    pub fn volume(&self) -> f64 {
        let cos = self.b / self.b.hypot(self.e);
        let lanco = self.largura * ((self.n as f64 * self.b / cos + self.patamar) * self.h + self.n as f64 * self.b * self.e / 2.0);
        let vigas = 0.2 * self.vao_vigas * (self.vp.v.h + self.vc.v.h);
        self.pisos as f64 * (2.0 * lanco + vigas) + self.largura * self.sapata.b * self.sapata.h
    }
}

/// Mapa de ferros da escada completa: (referência, função, Ø, quantidade, comprimento).
pub fn ferros(p: &Projecto) -> Vec<(&'static str, &'static str, u32, u32, f64)> {
    let t = p.pisos;
    let mut r: Vec<_> = p.lanco1.iter().chain(&p.lanco2).map(|f| (f.ref_, f.funcao, f.fi, f.por_lanco * t, f.comp())).collect();
    r.push(("E8", "distribuição dos lanços e patamar", p.distrib.0, 2 * t * p.n_distrib(), p.largura - 2.0 * p.c));
    r.push(("E9", "um varão em cada canto de degrau", 6, 2 * t * p.n as u32, p.largura - 2.0 * p.c));
    let cv = p.vao_vigas + 2.0 * 0.15;
    for (a, b, c, v) in [("VP1", "VP2", "VP3", &p.vp), ("VC1", "VC2", "VC3", &p.vc)] {
        r.push((a, "viga: inferior", v.inf.1, v.inf.0 * t, cv));
        r.push((b, "viga: superior", 10, 2 * t, cv));
        r.push((c, "viga: estribos", 6, ((p.vao_vigas / v.estribos).floor() as u32 + 1) * t, 2.0 * (0.20 - 2.0 * p.c) + 2.0 * (v.v.h - 2.0 * p.c) + 0.14));
    }
    r.push(("SE1", "sapata: longitudinal", 10, p.sapata.long, p.largura - 2.0 * p.c));
    r.push(("SE2", "sapata: transversal", 10, (p.largura / p.sapata.transv).floor() as u32 + 1, p.sapata.b - 2.0 * 0.05 + 0.2));
    r
}
