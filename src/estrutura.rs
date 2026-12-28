//! Pré-dimensionamento de betão armado: descida de cargas, lajes, vigas, pilares e sapatas.
//! Referência: RSA (DL 235/83) e REBAP (DL 349-C/83), B25 e A400. Não substitui o projecto de estabilidade.
use crate::sapatas;
use crate::comum::{envolvente, Folha};
use crate::normas::Norma;
use crate::verif;
use crate::escada::{self, PISO};
use crate::{fechada, nome_piso, Projecto};
use std::fmt::Write;

pub const BETAO: f64 = 25.0; // kN/m³
pub const REVEST: f64 = 1.8; // kN/m²: regularização, impermeabilização e reboco
const PAREDES: f64 = 9.5; // kN/m: alvenaria de 15 cm com reboco e viga de fundação
pub const PILAR_H: f64 = 3.6; // m, da sapata ao eixo da cobertura

#[derive(serde::Deserialize, Clone, Default)]
#[serde(default)]
pub struct Opcoes { pub norma: String, pub sigma_adm_kpa: Option<f64>, pub zona_sismica: Option<u8>, pub zona_vento: Option<u8>,
    pub coef_sismico: Option<f64>,
    pub solo: String, pub ambiente: Option<u8>, pub vento_kpa: Option<f64>, pub sobrecarga: Option<f64> }

pub struct Pilar { pub altura: f64, pub x: f64, pub y: f64, pub n_serv: f64, pub nsd: f64, pub msd: f64, pub mrd: f64, pub lado: f64, pub barras: (u32, u32), pub cintas: f64, pub cint_fi: u32, /// pilar curto: (altura livre m, corte de cálculo kN, resistência da biela kN)
    pub curto: Option<(f64, f64, f64)>, pub lambda: f64, pub punc: f64,
    pub sapata: f64, pub hs: f64, pub malha: (u32, f64), pub conj: Option<usize> }
/// Sapata conjunta. `ao_longo_x`: direcção maior; inf/sup na direcção maior, trans na menor.
pub struct Conjunta { pub pilares: Vec<usize>, pub x0: f64, pub y0: f64, pub x1: f64, pub y1: f64, pub h: f64, pub ao_longo_x: bool,
    pub msd: (f64, f64), pub inf: (u32, f64), pub sup: (u32, f64), pub trans: (u32, f64), pub punc: f64 }
pub struct Viga { pub m_apoio: f64, pub m_apoio_pos: f64, pub vertical: bool, pub nivel: usize, pub a: usize, pub b: usize, pub vao: f64, pub h: f64, pub w: f64, pub msd: f64, pub inf: (u32, u32), pub sup: (u32, u32), pub vsd: f64, pub estribos: f64, pub flecha: (f64, f64), pub fenda: (f64, f64) }
pub struct Laje { /// bordos contínuos: [x0, x1, y0, y1]
    pub continua: [bool; 4], /// momento negativo nos bordos (direcção x, direcção y) e armadura superior
    pub mneg: (f64, f64), pub sup: ((u32, f64), (u32, f64)), pub varanda: bool, pub nivel: usize, pub h: f64, pub qsd: f64, pub g: f64, pub q: f64, pub x0: f64, pub y0: f64, pub x1: f64, pub y1: f64, pub msd: (f64, f64), pub esp: ((u32, f64), (u32, f64)), pub flecha: (f64, f64), pub fenda: (f64, f64) }
/// Viga de fundação: recebe o momento da base dos pilares na sua direcção.
pub struct VigaFund { pub a: usize, pub b: usize, pub vertical: bool, pub vao: f64, pub med: f64, pub h: f64, pub fi: u32, pub n: u32 }
pub struct Estrutura { /// por piso: (cota, sismo, vento x, vento y), em kN
    pub accoes: Vec<(f64, f64, f64, f64)>, pub beta: f64, pub q_vento: f64, pub sec: Option<crate::secundarios::Secundarios>, pub fund: Vec<VigaFund>, pub conjuntas: Vec<Conjunta>, pub escada: Option<crate::escada_estrutura::Projecto>, pub niveis: usize, pub h_niveis: Vec<f64>, pub norma: Norma, pub solo: f64, pub sobrecarga: f64, pub zonas: (u8, u8), pub h_laje: f64, pub qsd: f64, pub recobrimento: f64, pub ambiente: u8, pub mapa: Vec<crate::armaduras::Barra>, pub pilares: Vec<Pilar>, pub vigas: Vec<Viga>, pub lajes: Vec<Laje>,
    pub carga: f64, pub reaccao: f64, pub forca_h: (f64, f64), pub deriva: [(f64, f64); 2], pub alertas: Vec<String>, pub quant: Vec<(&'static str, f64, f64, f64)> }

/// Corte em pilar corrente, pela capacidade (V = 2 MRd / altura livre, do lado da segurança): cintas de 2 ramos.
pub fn corte_pilar(p: &mut Pilar, n: &Norma, cob: f64, lcl: f64) -> bool {
    let d1 = cob + 0.008 + p.barras.1 as f64 / 2000.0;
    let ved = 2.0 * momento_resistente(n, p.lado, d1, p.barras.1, p.nsd).unwrap_or(p.mrd) / lcl;
    let d = p.lado - d1;
    let asw_s = ved / (0.9 * d * n.fyd);
    if 2.0 * area(p.cint_fi) / asw_s < 0.07 { p.cint_fi = 8; }
    let s = 2.0 * area(p.cint_fi) / asw_s;
    if s < p.cintas { p.cintas = ((s / 0.01 + 1e-9).floor() * 0.01).max(0.05); }
    s >= 0.05 && ved <= n.vrd_max(p.lado, d)
}

/// Pilar interrompido a meia altura pela viga de patamar. Corte pela capacidade (EC8 5.4.2.3, γRd = 1,1, momentos
/// resistentes iguais nas duas extremidades do troço livre) e cintagem em toda a altura (EC8 DCM, 5.4.3.2.2):
/// s <= min(b0/2; 175 mm; 8 dbL), e não mais de 10 cm (REBAP art. 143/144, ductilidade melhorada). Devolve false se a biela não resistir.
pub fn pilar_curto(p: &mut Pilar, n: &Norma, cob: f64, lcl: f64) -> bool {
    let dbl = p.barras.1 as f64 / 1000.0;
    let d1 = cob + 0.008 + dbl / 2.0;
    let mr = momento_resistente(n, p.lado, d1, p.barras.1, p.nsd).unwrap_or(p.mrd);
    let ved = 1.1 * 2.0 * mr / lcl;
    let d = p.lado - d1;
    let asw_s = ved / (0.9 * d * n.fyd); // m²/m, bielas a 45°, sem contribuição do betão
    // cinta de 2 ramos: sobe o diâmetro até o passo ser exequível (6 cm ou mais)
    let fi_c = [8u32, 10, 12].into_iter().find(|&fi| 2.0 * area(fi) / asw_s >= 0.06).unwrap_or(12);
    let s_corte = 2.0 * area(fi_c) / asw_s;
    let b0 = p.lado - 2.0 * cob - fi_c as f64 / 1000.0;
    let s = s_corte.min(b0 / 2.0).min(0.175).min(8.0 * dbl).min(0.10);
    p.cint_fi = fi_c;
    p.cintas = ((s / 0.01 + 1e-9).floor() * 0.01).max(0.05);
    let vmax = n.vrd_max(p.lado, d);
    p.curto = Some((lcl, ved, vmax));
    ved <= vmax && s_corte >= 0.06
}

/// Coeficientes (β_x, β_y, β_x negativo, β_y negativo) para M = β·q·lx², lx o vão menor.
/// Lajes armadas em duas direcções: BS 8110 3.5.3.5 (cantos impedidos de levantar).
/// Com ly/lx > 2: faixa numa só direcção com os coeficientes usuais de laje contínua.
pub fn coeficientes(a: f64, b: f64, c: [bool; 4]) -> (f64, f64, f64, f64) {
    let x_curto = a <= b;
    let (lx, ly) = (a.min(b), a.max(b));
    // bordos perpendiculares ao vão menor (os longos) e ao vão maior (os curtos)
    let longos = if x_curto { [c[0], c[1]] } else { [c[2], c[3]] };
    let curtos = if x_curto { [c[2], c[3]] } else { [c[0], c[1]] };
    let (bx, by, nx, ny);
    if ly / lx > 2.0 {
        let cont = longos.iter().filter(|&&v| v).count();
        bx = [1.0 / 8.0, 1.0 / 11.0, 1.0 / 14.0][cont];
        nx = if cont > 0 { 1.0 / 10.0 } else { 0.0 };
        by = bx / 5.0;
        ny = if curtos[0] || curtos[1] { 1.0 / 24.0 } else { 0.0 };
    } else {
        let nd = c.iter().filter(|&&v| !v).count() as f64;
        by = (24.0 + 2.0 * nd + 1.5 * nd * nd) / 1000.0;
        let f = |v: bool| if v { (7.0f64 / 3.0).sqrt() } else { 1.0 };
        let gama = 2.0 / 9.0 * (3.0 - 18f64.sqrt() * (lx / ly) * by.sqrt() * (f(curtos[0]) + f(curtos[1])));
        bx = gama / (f(longos[0]) + f(longos[1])).powi(2);
        nx = 4.0 / 3.0 * bx;
        ny = 4.0 / 3.0 * by;
    }
    if x_curto { (bx, by, nx, ny) } else { (by, bx, ny, nx) }
}

fn teto(v: f64, passo: f64) -> f64 { (v / passo - 1e-9).ceil() * passo }
/// Armadura de flexão (m²) com bloco rectangular; None se a secção não chega.
pub fn flexao(n: &Norma, msd: f64, b: f64, d: f64) -> Option<f64> {
    let k = 1.0 - 2.0 * msd / (n.sigma_c * b * d * d);
    if k < 0.4 { return None; }
    Some(n.sigma_c * b * d * (1.0 - k.sqrt()) / n.fyd)
}
/// Momento resistente (kNm) de um pilar quadrado com 4 varões nos cantos, para o esforço normal `n` (compressão).
/// Bloco rectangular 0,8x, betão a 3,5 ‰ e aço elasto-plástico. None se N excede a resistência.
pub fn momento_resistente(no: &Norma, lado: f64, d1: f64, fi: u32, n: f64) -> Option<f64> {
    let as_face = 2.0 * area(fi);
    let esforcos = |x: f64| {
        let a = (0.8 * x).min(lado);
        let cc = no.sigma_c * lado * a;
        let aco = |d: f64| as_face * (200e6 * 0.0035 * (x - d) / x).clamp(-no.fyd, no.fyd);
        let (s1, s2) = (aco(d1), aco(lado - d1));
        (cc + s1 + s2, cc * (lado - a) / 2.0 + (s1 - s2) * (lado / 2.0 - d1))
    };
    if n > no.sigma_c * lado * lado + 2.0 * as_face * no.fyd { return None; }
    let (mut a, mut b) = (1e-6, 20.0 * lado);
    for _ in 0..80 { let x = (a + b) / 2.0; if esforcos(x).0 < n { a = x } else { b = x } }
    Some(esforcos((a + b) / 2.0).1.max(0.0))
}
fn area(fi: u32) -> f64 { std::f64::consts::PI * (fi as f64 / 2000.0).powi(2) }
fn varoes(as_: f64) -> (u32, u32) {
    for fi in [10, 12, 16] { let n = (as_ / area(fi)).ceil().max(2.0) as u32; if n <= 4 { return (n, fi); } }
    (((as_ / area(20)).ceil().max(2.0)) as u32, 20)
}
/// Varões por metro: diâmetro e afastamento.
fn malha(as_m: f64) -> (u32, f64) {
    for fi in [8u32, 10, 12, 16] { let s = (area(fi) / as_m / 0.025).floor() * 0.025; if s >= 0.10 { return (fi, s.min(0.20)); } }
    (16, 0.10)
}
fn dentro(p: &Projecto, x: f64, y: f64) -> bool { p.divisoes.iter().any(|d| x > d.x && x < d.x + d.l && y > d.y && y < d.y + d.p) }
/// Fracção do troço coberta por arestas de divisões (paredes ou bordos).
fn apoiado(p: &Projecto, vert: bool, fixo: f64, a: f64, b: f64) -> bool {
    let n = 40;
    let ok = (0..n).filter(|&i| { let t = a + (b - a) * (i as f64 + 0.5) / n as f64;
        p.divisoes.iter().any(|d| if vert { ((d.x - fixo).abs() < 0.01 || (d.x + d.l - fixo).abs() < 0.01) && t > d.y && t < d.y + d.p }
            else { ((d.y - fixo).abs() < 0.01 || (d.y + d.p - fixo).abs() < 0.01) && t > d.x && t < d.x + d.l }) }).count();
    ok * 2 > n
}
/// Eixos: mantém os extremos e os obrigatórios (bordos da escada) e avança até à parede mais distante a não mais de 5 m.
fn eixos(mut v: Vec<f64>, obrig: &[f64]) -> Vec<f64> {
    v.sort_by(f64::total_cmp);
    v.dedup_by(|a, b| (*a - *b).abs() < 0.05);
    let mut r = vec![v[0]];
    let mut i = 0;
    while i + 1 < v.len() {
        let mut j = i + 1;
        let marca = |x: f64| obrig.iter().any(|o| (o - x).abs() < 0.05);
        while j + 1 < v.len() && !marca(v[j]) && v[j + 1] - v[i] <= 5.0 { j += 1; }
        r.push(v[j]);
        i = j;
    }
    r
}

/// Se as paredes não chegam para dividir a laje, repete com vigas também onde não há parede.
pub fn calcular(p: &Projecto) -> Estrutura {
    let e = calcular_com(p, false);
    if e.lajes.iter().all(|l| (l.x1 - l.x0).min(l.y1 - l.y0) <= 5.5) { return e; }
    let mut e = calcular_com(p, true);
    e.alertas.push("há vigas sem parede por baixo (ficam à vista num compartimento): confirmar ou mover paredes".to_string());
    e
}

fn calcular_com(p: &Projecto, forcar: bool) -> Estrutura {
    let op = p.estrutura.clone();
    let n = crate::normas::escolher(&op.norma).expect("norma validada em main");
    let solo = op.sigma_adm_kpa.unwrap_or_else(|| tensao_presumida(&op.solo).unwrap_or(100.0));
    let ambiente = op.ambiente.unwrap_or(2);
    let cob = match ambiente { 1 => 0.02, 2 => 0.03, _ => 0.04 };
    let sobrecarga = op.sobrecarga.unwrap_or(n.q_cobertura);
    let zonas = (op.zona_sismica.unwrap_or(2), op.zona_vento.unwrap_or(1));
    let mut alertas = Vec::new();
    let pisos = p.pisos_todos();
    let nn = pisos.len();
    let fech: Vec<_> = p.todas_divisoes().filter(|d| fechada(d)).collect();
    // vão da escada (só há abertura com mais de um piso)
    let vao_esc = if nn > 1 { p.divisoes.iter().find(|d| d.tipo == "escada") } else { None };
    let (ox, oy) = vao_esc.map(|d| (vec![d.x, d.x + d.l], vec![d.y, d.y + d.p])).unwrap_or_default();
    let xs = eixos(fech.iter().flat_map(|d| [d.x, d.x + d.l]).collect(), &ox);
    let mut ys = eixos(fech.iter().flat_map(|d| [d.y, d.y + d.p]).collect(), &oy);
    let dentro_u = |x: f64, y: f64| pisos.iter().any(|f| dentro(f, x, y));
    let apoiado_u = |vert: bool, fixo: f64, a: f64, b: f64| pisos.iter().any(|f| apoiado(f, vert, fixo, a, b));
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for &x in &xs { for &y in &ys {
        if (forcar && dentro_u(x + 0.013, y + 0.017)) || apoiado_u(true, x, y - 0.3, y) || apoiado_u(true, x, y, y + 0.3) || apoiado_u(false, y, x - 0.3, x) || apoiado_u(false, y, x, x + 0.3) { pts.push((x, y)); }
    } }
    // alpendre: cantos, ajustados ao eixo mais próximo
    for v in p.todas_divisoes().filter(|d| d.tipo == "varanda") {
        let ajusta = |x: f64| xs.iter().copied().find(|e| (e - x).abs() < 1.0).unwrap_or(x);
        for x in [ajusta(v.x), ajusta(v.x + v.l)] { for y in [v.y, v.y + v.p] {
            if !pts.iter().any(|q| (q.0 - x).abs() < 0.05 && (q.1 - y).abs() < 0.05) { pts.push((x, y)); }
        } }
        ys.push(v.y);
    }
    ys.sort_by(f64::total_cmp);
    ys.dedup_by(|a, b| (*a - *b).abs() < 0.05);

    // vigas entre pilares consecutivos; retira pilares intermédios dispensáveis
    let ligar = |pts: &[(f64, f64)]| {
        let mut v: Vec<(usize, usize, bool)> = Vec::new();
        for vert in [false, true] {
            let fixo = |q: (f64, f64)| if vert { q.0 } else { q.1 };
            let corre = |q: (f64, f64)| if vert { q.1 } else { q.0 };
            let mut o: Vec<usize> = (0..pts.len()).collect();
            o.sort_by(|&a, &b| fixo(pts[a]).total_cmp(&fixo(pts[b])).then(corre(pts[a]).total_cmp(&corre(pts[b]))));
            for w in o.windows(2) {
                let (a, b) = (pts[w[0]], pts[w[1]]);
                if (fixo(a) - fixo(b)).abs() < 0.05 && (apoiado_u(vert, fixo(a), corre(a), corre(b)) || (forcar && {
                    let m = (corre(a) + corre(b)) / 2.0 + 0.013;
                    [-0.05, 0.05].iter().any(|d| if vert { dentro_u(fixo(a) + d, m) } else { dentro_u(m, fixo(a) + d) }) })) { v.push((w[0], w[1], vert)); }
            }
        }
        v
    };
    loop {
        let v = ligar(&pts);
        let comp = |s: &(usize, usize, bool)| (pts[s.0].0 - pts[s.1].0).hypot(pts[s.0].1 - pts[s.1].1);
        let tirar = (0..pts.len()).find(|&i| {
            let l: Vec<_> = v.iter().filter(|s| s.0 == i || s.1 == i).collect();
            l.is_empty() || (l.len() == 2 && l[0].2 == l[1].2 && comp(l[0]) + comp(l[1]) <= 5.5)
        });
        match tirar { Some(i) => { pts.remove(i); } None => break }
    }
    let seg = ligar(&pts);

    let escada_geo = vao_esc.and_then(|d| escada::dimensionar(d).ok());
    let mut lajes: Vec<Laje> = Vec::new();
    let mut vigas: Vec<Viga> = Vec::new();
    let mut h_niveis = Vec::new();
    let (mut wsd_v, mut wsv_v, mut wsq_v) = (Vec::new(), Vec::new(), Vec::new()); // por viga
    let mut carga = 0.0;
    let mut topo = vec![0usize; pts.len()]; // último nível a que chega cada pilar
    for (k, piso) in pisos.iter().enumerate() {
        // vigas deste nível: as que têm este piso de um dos lados
        let segk: Vec<(usize, usize, bool)> = seg.iter().copied().filter(|sg| {
            if nn == 1 { return true; }
            let (i, j) = (pts[sg.0], pts[sg.1]);
            let (mx, my) = ((i.0 + j.0) / 2.0 + 0.013, (i.1 + j.1) / 2.0 + 0.017);
            apoiado(piso, sg.2, if sg.2 { i.0 } else { i.1 }, if sg.2 { i.1 } else { i.0 }, if sg.2 { j.1 } else { j.0 })
                || [-0.08, 0.08].iter().any(|d| if sg.2 { dentro(piso, i.0 + d, my) } else { dentro(piso, mx, i.1 + d) })
        }).collect();
        for sg in &segk { topo[sg.0] = k; topo[sg.1] = k; }
    // painéis de laje: células dos eixos, unidas quando não há viga entre elas
    let tem_viga = |vert: bool, fixo: f64, a: f64, b: f64| { let m = (a + b) / 2.0; segk.iter().any(|s| s.2 == vert && {
        let (i, j) = (pts[s.0], pts[s.1]);
        if vert { (i.0 - fixo).abs() < 0.05 && m > i.1 && m < j.1 } else { (i.1 - fixo).abs() < 0.05 && m > i.0 && m < j.0 } }) };
    let mut cel: Vec<(usize, usize)> = Vec::new();
    for i in 0..xs.len() - 1 { for j in 0..ys.len() - 1 { let (cx, cy) = ((xs[i] + xs[i + 1]) / 2.0 + 0.013, (ys[j] + ys[j + 1]) / 2.0 + 0.017);
        let no_vao = k + 1 < nn && vao_esc.is_some_and(|d| cx > d.x && cx < d.x + d.l && cy > d.y && cy < d.y + d.p);
        if dentro(piso, cx, cy) && !no_vao { cel.push((i, j)); } } }
    let mut grupo: Vec<usize> = (0..cel.len()).collect();
    for a in 0..cel.len() { for b in 0..cel.len() {
        let ((i, j), (m, l)) = (cel[a], cel[b]);
        let junta = (m == i + 1 && l == j && !tem_viga(true, xs[m], ys[j], ys[j + 1])) || (l == j + 1 && m == i && !tem_viga(false, ys[l], xs[i], xs[i + 1]));
        if junta { let (de, para) = (grupo[b], grupo[a]); for g in grupo.iter_mut() { if *g == de { *g = para; } } }
    } }
    let mut paineis: Vec<Laje> = Vec::new();
    for g in 0..cel.len() {
        let c: Vec<_> = (0..cel.len()).filter(|&a| grupo[a] == g).map(|a| cel[a]).collect();
        if c.is_empty() { continue; }
        paineis.push(Laje { continua: [false; 4], mneg: (0.0, 0.0), sup: ((8, 0.2), (8, 0.2)), varanda: false, nivel: k, h: 0.0, qsd: 0.0, g: 0.0, q: 0.0, x0: c.iter().map(|q| xs[q.0]).fold(f64::MAX, f64::min), x1: c.iter().map(|q| xs[q.0 + 1]).fold(f64::MIN, f64::max),
            y0: c.iter().map(|q| ys[q.1]).fold(f64::MAX, f64::min), y1: c.iter().map(|q| ys[q.1 + 1]).fold(f64::MIN, f64::max), msd: (0.0, 0.0), esp: ((8, 0.2), (8, 0.2)), flecha: (0.0, 1.0), fenda: (0.0, 1.0) });
    }

    // lajes maciças: a espessura cresce até resistência, flecha e fendas verificarem
    let lmax_curto = paineis.iter().map(|l| (l.x1 - l.x0).min(l.y1 - l.y0)).fold(0.0, f64::max);
    // onde há piso por cima: sobrecarga de habitação (2,0) e paredes divisórias; senão, cobertura
    for l in &mut paineis {
        let (cx, cy) = ((l.x0 + l.x1) / 2.0 + 0.013, (l.y0 + l.y1) / 2.0 + 0.017);
        let piso_acima = k + 1 < nn && dentro(&pisos[k + 1], cx, cy);
        // varanda no piso de cima: 5,0 kN/m² (RSA art. 36, tomada em todo o painel por segurança)
        l.varanda = k + 1 < nn && pisos[k + 1].divisoes.iter().any(|v| v.tipo == "varanda" && cx > v.x && cx < v.x + v.l && cy > v.y && cy < v.y + v.p);
        l.q = if l.varanda { 5.0 } else if piso_acima { 2.0 } else { sobrecarga };
        l.g = if piso_acima { 1.5 + 1.0 } else { REVEST };
    }
    // continuidade: um bordo é contínuo se os painéis vizinhos o cobrem em pelo menos 70 %
    let caixas: Vec<(f64, f64, f64, f64)> = paineis.iter().map(|l| (l.x0, l.x1, l.y0, l.y1)).collect();
    for l in &mut paineis {
        let cob_y = |x: f64, lado_esq: bool| caixas.iter().filter(|c| (if lado_esq { c.1 } else { c.0 } - x).abs() < 0.05).map(|c| (c.3.min(l.y1) - c.2.max(l.y0)).max(0.0)).sum::<f64>() / (l.y1 - l.y0);
        let cob_x = |y: f64, lado_baixo: bool| caixas.iter().filter(|c| (if lado_baixo { c.3 } else { c.2 } - y).abs() < 0.05).map(|c| (c.1.min(l.x1) - c.0.max(l.x0)).max(0.0)).sum::<f64>() / (l.x1 - l.x0);
        l.continua = [cob_y(l.x0, true) > 0.7, cob_y(l.x1, false) > 0.7, cob_x(l.y0, true) > 0.7, cob_x(l.y1, false) > 0.7];
    }
    let mut h_laje = teto((lmax_curto / 30.0).max(0.12), 0.01);
    loop {
        let d = h_laje - cob - 0.008;
        let mut todas = true;
        for l in &mut paineis {
            let g = BETAO * h_laje + l.g;
            let (qsd, qserv) = (n.gama_g * g + n.gama_q * l.q, g + l.q);
            l.qsd = qsd;
            let (a, b) = (l.x1 - l.x0, l.y1 - l.y0);
            let kx = b.powi(4) / (a.powi(4) + b.powi(4)); // repartição de Rankine-Grashof, para flecha e fendas
            let c = coeficientes(a, b, l.continua);
            let lc = a.min(b);
            l.msd = (c.0 * qsd * lc * lc, c.1 * qsd * lc * lc);
            l.mneg = (if l.continua[0] || l.continua[1] { c.2 * qsd * lc * lc } else { 0.0 }, if l.continua[2] || l.continua[3] { c.3 * qsd * lc * lc } else { 0.0 });
            let base = |m: f64| flexao(&n, m, 1.0, d).unwrap_or(f64::NAN).max(n.rho_min * d);
            let mut reforco = 1.0;
            loop {
                let (mx, my) = (malha(base(l.msd.0) * reforco), malha(base(l.msd.1) * reforco));
                l.esp = (mx, my);
                // armadura superior nos bordos contínuos; a mínima nos restantes
                l.sup = (malha(base(l.mneg.0)), malha(base(l.mneg.1)));
                let (asx, asy) = (area(mx.0) / mx.1, area(my.0) / my.1);
                // flecha pela faixa do vão menor; fendas nas duas direcções
                let (vao, k, as_, ms) = if a <= b { (a, kx, asx, mx) } else { (b, 1.0 - kx, asy, my) };
                let _ = ms;
                l.flecha = verif::flecha(&n, qserv * k, vao, 1.0, h_laje, d, as_);
                let fx = verif::fenda(&n, qserv * kx * a * a / 8.0, 1.0, h_laje, d, asx, mx.0, mx.1, cob, ambiente);
                let fy = verif::fenda(&n, qserv * (1.0 - kx) * b * b / 8.0, 1.0, h_laje, d, asy, my.0, my.1, cob, ambiente);
                l.fenda = if fx.0 > fy.0 { fx } else { fy };
                let ok = l.flecha.0 <= l.flecha.1 && l.fenda.0 <= l.fenda.1;
                if ok || reforco > 1.7 { todas &= ok; break; }
                reforco *= 1.1;
            }
        }
        // os apoios também têm de resistir sem armadura de compressão
        todas &= paineis.iter().all(|l| flexao(&n, l.mneg.0.max(l.mneg.1), 1.0, d).is_some());
        if todas || h_laje >= 0.22 {
            if !todas { alertas.push("laje não verifica flecha ou fendas: acrescentar viga ou usar outra solução".to_string()); }
            break;
        }
        h_laje += 0.01;
    }
    for l in &mut paineis { l.h = h_laje; l.g += BETAO * h_laje; }

    // cargas nas vigas (áreas de influência), pesos próprios e platibanda
    let mut wsd = vec![0.0; segk.len()]; // kN totais de cálculo
    let mut wsv = vec![0.0; segk.len()]; // kN totais de serviço
    let mut wsq = vec![0.0; segk.len()]; // parte variável do serviço
    let ends: Vec<((f64, f64), (f64, f64))> = segk.iter().map(|s| (pts[s.0], pts[s.1])).collect();
    for l in &paineis {
        let (a, b) = (l.x1 - l.x0, l.y1 - l.y0);
        let (curto, longo) = (a.min(b), a.max(b));
        let at_curto = curto * curto / 4.0;
        let at_longo = curto * (2.0 * longo - curto) / 4.0;
        let lados = [(false, l.y0, l.x0, l.x1), (false, l.y1, l.x0, l.x1), (true, l.x0, l.y0, l.y1), (true, l.x1, l.y0, l.y1)];
        let cobre = |k: usize, s: usize| { let (vert, fixo, u0, u1) = lados[k]; let (i, j) = ends[s];
            if segk[s].2 != vert { return 0.0; }
            let (f, c0, c1) = if vert { (i.0, i.1, j.1) } else { (i.1, i.0, j.0) };
            if (f - fixo).abs() > 0.05 { return 0.0; }
            (c1.min(u1) - c0.max(u0)).max(0.0) };
        let com: Vec<usize> = (0..4).filter(|&k| (0..segk.len()).any(|s| cobre(k, s) > 0.01)).collect();
        let parte = |k: usize| if (lados[k].3 - lados[k].2 - curto).abs() < 1e-6 { at_curto } else { at_longo };
        let soma: f64 = com.iter().map(|&k| parte(k)).sum();
        carga += l.qsd * a * b;
        for &k in &com {
            let tot: f64 = (0..segk.len()).map(|s| cobre(k, s)).sum();
            for s in 0..segk.len() {
                let f = cobre(k, s) / tot * parte(k) / soma * a * b;
                wsd[s] += l.qsd * f;
                wsv[s] += (l.g + l.q) * f;
                wsq[s] += l.q * f;
            }
        }
    }
    // a escada (lanços e patamar) descarrega nas vigas que contornam o vão
    if let (Some(d), Some(esc)) = (vao_esc, &escada_geo) {
        if k + 1 < nn {
            let (g, q) = esc.cargas();
            let bordo: Vec<f64> = (0..segk.len()).map(|s| { let (i, j) = ends[s];
                if segk[s].2 { if (i.0 - d.x).abs() < 0.05 || (i.0 - d.x - d.l).abs() < 0.05 { (j.1.min(d.y + d.p) - i.1.max(d.y)).max(0.0) } else { 0.0 } }
                else if (i.1 - d.y).abs() < 0.05 || (i.1 - d.y - d.p).abs() < 0.05 { (j.0.min(d.x + d.l) - i.0.max(d.x)).max(0.0) } else { 0.0 } }).collect();
            let tot: f64 = bordo.iter().sum();
            if tot > 0.1 {
                carga += (n.gama_g * g + n.gama_q * q) * esc.area();
                for s in 0..segk.len() { wsd[s] += (n.gama_g * g + n.gama_q * q) * esc.area() * bordo[s] / tot; wsv[s] += (g + q) * esc.area() * bordo[s] / tot; wsq[s] += q * esc.area() * bordo[s] / tot; }
            } else { alertas.push("escada: não há vigas à volta do vão para receber os lanços".to_string()); }
        }
    }
    let (ex0, ey0, ex1, ey1) = envolvente(piso);
    let bw = 0.20;
    for (s, &(a, b, vert)) in segk.iter().enumerate() {
        let (i, j) = ends[s];
        let vao = (j.0 - i.0).hypot(j.1 - i.1);
        let mut h = teto((vao / 12.0).max(0.30), 0.05);
        let fora = if vert { (i.0 - ex0).abs() < 0.05 || (i.0 - ex1).abs() < 0.05 } else { (i.1 - ey0).abs() < 0.05 || (i.1 - ey1).abs() < 0.05 };
        // parede do andar de cima assente nesta viga, ou platibanda
        let (fixo, c0, c1) = if vert { (i.0, i.1, j.1) } else { (i.1, i.0, j.0) };
        let parede_acima = k + 1 < nn && apoiado(&pisos[k + 1], vert, fixo, c0, c1);
        let parapeito = if parede_acima { PAREDES } else if fora { 2.0 } else { 0.0 };
        let mut reforco = 1.0;
        loop {
            let pp = bw * (h - h_laje) * BETAO + parapeito;
            let w = wsd[s] / vao + n.gama_g * pp;
            let msd = w * vao * vao / 8.0;
            let vsd = w * vao / 2.0;
            let d = h - cob - 0.015;
            let as_ = flexao(&n, msd, bw, d);
            if (as_.is_none() || vao / h > 20.0 || vsd > n.vrd_max(bw, d)) && h < 0.8 { h += 0.05; continue; }
            if as_.is_none() { alertas.push(format!("viga com vão {vao:.2} m não verifica")); }
            let inf = varoes(as_.unwrap_or(0.0).max(n.rho_min * bw * d) * reforco);
            let a_inf = verif::area_varoes(inf.0, inf.1);
            let ws = wsv[s] / vao + pp;
            let flecha = verif::flecha(&n, ws, vao, bw, h, d, a_inf);
            let s_varoes = (bw - 2.0 * cob) / (inf.0.max(2) - 1) as f64;
            let fenda = verif::fenda(&n, ws * vao * vao / 8.0, bw, h, d, a_inf, inf.1, s_varoes, cob, ambiente);
            if flecha.0 > flecha.1 || fenda.0 > fenda.1 {
                if h < 0.55 { h += 0.05; continue; }
                if reforco < 1.8 { reforco *= 1.1; continue; }
                alertas.push(format!("viga com vão {vao:.2} m não verifica flecha ou fendas"));
            }
            let sup = varoes(flexao(&n, w * vao * vao / 12.0, bw, d).unwrap_or(0.0).max(n.rho_min * bw * d));
            let estribos = n.estribos(vsd, bw, d, a_inf, 2.0 * area(6));
            carga += n.gama_g * pp * vao;
            wsd[s] = w * vao;
            wsv[s] += pp * vao;
            vigas.push(Viga { m_apoio: 0.0, m_apoio_pos: 0.0, vertical: vert, nivel: k, a, b, vao, h, w, msd, inf, sup, vsd, estribos, flecha, fenda });
            break;
        }
    }

    wsd_v.extend(wsd); wsv_v.extend(wsv); wsq_v.extend(wsq);
    h_niveis.push(h_laje);
    lajes.append(&mut paineis);
    }
    let (ex0, ey0, ex1, ey1) = envolvente(p);
    let h_laje = h_niveis.iter().copied().fold(0.0, f64::max);
    let (mut wsd, mut wsv) = (wsd_v, wsv_v);

    // acções horizontais por piso e por direcção (valores característicos)
    let altura = |i: usize| PILAR_H + PISO * topo[i] as f64;
    let pp_pilar = |l: f64, h: f64| l * l * h * BETAO;
    // paredes do rés-do-chão, assentes nas vigas de fundação
    let no_chao = |a: usize, b: usize, vert: bool| nn == 1 || { let (i, j) = (pts[a], pts[b]); apoiado(&pisos[0], vert, if vert { i.0 } else { i.1 }, if vert { i.1 } else { i.0 }, if vert { j.1 } else { j.0 }) };
    let chao: Vec<(usize, usize, f64)> = seg.iter().filter(|s| no_chao(s.0, s.1, s.2)).map(|s| (s.0, s.1, (pts[s.0].0 - pts[s.1].0).hypot(pts[s.0].1 - pts[s.1].1))).collect();
    let seg_chao_vert: Vec<bool> = seg.iter().filter(|s| no_chao(s.0, s.1, s.2)).map(|s| s.2).collect();
    let z: Vec<f64> = std::iter::once(0.0).chain((0..nn).map(|k| PILAR_H + PISO * k as f64)).collect();
    let beta = op.coef_sismico.unwrap_or(match zonas.0 { 1 => 0.16, 2 => 0.11, _ => 0.05 });
    let q_vento = op.vento_kpa.unwrap_or(match zonas.1 { 1 => 1.99, 2 => 1.13, 3 => 0.59, _ => 0.22 });
    // peso sísmico de cada piso: cargas das vigas mais meios pilares
    let pesos: Vec<f64> = (0..nn).map(|k| vigas.iter().enumerate().filter(|v| v.1.nivel == k).map(|(s, _)| wsv[s]).sum::<f64>()
        + (0..pts.len()).filter(|&i| topo[i] >= k).map(|i| pp_pilar(0.25, if topo[i] == k { PISO / 2.0 } else { PISO })).sum::<f64>()).collect();
    let total: f64 = pesos.iter().sum();
    let momento: f64 = pesos.iter().zip(&z[1..]).map(|(g, h)| g * h).sum();
    let fs: Vec<f64> = pesos.iter().zip(&z[1..]).map(|(g, h)| beta * total * g * h / momento).collect();
    // vento: largura exposta perpendicular à direcção, faixa de cada piso e platibanda no último
    let fv = |largura: f64| -> Vec<f64> { (0..nn).map(|k| q_vento * 1.3 * largura * if k + 1 == nn { PISO / 2.0 + 0.8 } else { PISO }).collect() };
    let (fx, fy) = (fv(ey1 - ey0), fv(ex1 - ex0));
    let sismo: f64 = fs.iter().sum();
    let vento: f64 = fx.iter().sum::<f64>().max(fy.iter().sum());

    // iteração: o pórtico depende das secções, e as secções dos esforços do pórtico
    let secoes = [0.20, 0.25, 0.30, 0.35, 0.40, 0.45, 0.50, 0.55, 0.60];
    let mut escolhas: Vec<(f64, u32)> = vec![(0.20, 12); pts.len()];
    let pp_viga_extra = |dh: f64, vao: f64| 0.2 * dh * BETAO * vao;
    // comprimento de encurvadura em nós móveis (EN 1992-1-1, 5.8.3.2, expressão 5.16): base encastrada (k = 0,1);
    // no topo, k = rigidez do pilar (mais o de cima) sobre a das vigas, na pior direcção. Rigidezes fendilhadas.
    let encurvadura = |i: usize, lado: f64, vigas: &[Viga]| -> f64 {
        let ei = 0.7 * lado.powi(4) / 12.0;
        let pilar = ei / PILAR_H + if topo[i] > 0 { ei / PISO } else { 0.0 };
        let mut factor = 1.0f64;
        for vert in [false, true] {
            let vig: f64 = vigas.iter().filter(|v| v.nivel == 0 && v.vertical == vert && (v.a == i || v.b == i)).map(|v| 4.0 * 0.5 * 0.2 * v.h.powi(3) / 12.0 / v.vao).sum();
            let k2 = (pilar / vig.max(1e-12)).clamp(0.1, 10.0);
            let k1 = 0.1;
            factor = factor.max((1.0 + 10.0 * k1 * k2 / (k1 + k2)).sqrt()).max((1.0 + k1 / (1.0 + k1)) * (1.0 + k2 / (1.0 + k2)));
        }
        factor * PILAR_H
    };
    // verificação desviada (art. 61): devolve (pior razão, N, M total, MRd) e o comprimento de encurvadura
    let verificar = |i: usize, lado: f64, fi: u32, pedidos: &[crate::portico::Pedido], l0: f64| -> (f64, f64, f64, f64) {
        let d1 = cob + 0.006 + fi as f64 / 2000.0;
        let k_eta = if n.familia == crate::normas::Familia::RsaRebap { 0.4 / 0.85 } else { 0.34 };
        let mut pior = (0.0, 0.0, 0.0, 1.0);
        for q in pedidos {
            let nsd = q.n + n.gama_g * pp_pilar(lado, altura(i));
            let eta = (k_eta * n.sigma_c * lado * lado / nsd.max(1.0)).min(1.0);
            let e = (l0 / 300.0).max(0.02) + l0.powi(2) / 10.0 * 0.005 / lado * eta;
            let Some(mr) = momento_resistente(&n, lado, d1, fi, nsd.max(0.0)) else { return (9.9, nsd, q.m, 0.0) };
            let m = q.m + nsd.max(0.0) * e;
            let razao = (m + q.outro) / mr.max(1e-6);
            if razao > pior.0 { pior = (razao, nsd, m, mr); }
        }
        pior
    };
    let mut resposta;
    let mut volta = 0;
    loop {
        let ve: Vec<crate::portico::VigaE> = vigas.iter().enumerate().map(|(s, v)| crate::portico::VigaE { a: v.a, b: v.b, vertical: v.vertical, nivel: v.nivel, h: v.h, w: v.w, ws: v.w * wsv[s] / wsd[s], wg: v.w * (wsv[s] - wsq_v[s]) / wsd[s] }).collect();
        let lados: Vec<f64> = escolhas.iter().map(|e| e.0).collect();
        resposta = crate::portico::Edificio { pts: &pts, topo: &topo, vigas: &ve, lados: &lados, z: &z, ecm: n.ecm, vento: [fx.clone(), fy.clone()], sismo: [fs.clone(), fs.clone()], eta: 2.5 }.analisar();
        if resposta.singular { alertas.push("o pórtico não verifica o equilíbrio (mecanismo): rever pilares e vigas".to_string()); break; }
        let mut mudou = false;
        for (s, v) in vigas.iter_mut().enumerate() {
            let env = resposta.vigas[s];
            let pede = env.apoio.max(env.apoio_pos).max(env.vao);
            while (flexao(&n, pede, 0.2, v.h - cob - 0.015).is_none() || env.v > n.vrd_max(0.2, v.h - cob - 0.015)) && v.h < 0.8 - 1e-9 {
                let extra = pp_viga_extra(0.05, v.vao);
                v.h += 0.05; v.w += n.gama_g * extra / v.vao; wsd[s] += n.gama_g * extra; wsv[s] += extra; carga += n.gama_g * extra;
                mudou = true;
            }
        }
        // secção única em todos os pilares: secções desiguais concentram a força horizontal nos mais grossos.
        // Cada pilar escolhe apenas o diâmetro; a secção cresce quando algum não verifica nem com o maior.
        let mut idx = secoes.iter().position(|&l| l == escolhas[0].0).unwrap_or(0);
        let varao = |i: usize, l: f64| [12u32, 16, 20, 25].into_iter().filter(|&fi| fi <= 16 || l >= 0.25).find(|&fi| 4.0 * area(fi) >= n.as_min_pilar(l * l, resposta.n_base[i]) && verificar(i, l, fi, &resposta.pilares[i], encurvadura(i, l, &vigas)).0 <= 1.0 && encurvadura(i, l, &vigas) / (l / 12f64.sqrt()) <= 140.0);
        while idx + 1 < secoes.len() && (0..pts.len()).any(|i| varao(i, secoes[idx]).is_none()) { idx += 1; }
        for i in 0..pts.len() {
            let nova = (secoes[idx], varao(i, secoes[idx]).unwrap_or(25));
            if nova != escolhas[i] { escolhas[i] = nova; mudou = true; }
        }
        volta += 1;
        if !mudou || volta >= 8 { if mudou { alertas.push("o dimensionamento do pórtico não convergiu em 8 voltas".to_string()); } break; }
    }
    // armaduras das vigas pela envolvente
    for (s, v) in vigas.iter_mut().enumerate() {
        let env = resposta.vigas[s];
        let d = v.h - cob - 0.015;
        let precisa = |m: f64| flexao(&n, m, 0.2, d).map(|a| a.max(n.rho_min * 0.2 * d));
        match (precisa(env.apoio.max(v.w * v.vao * v.vao / 12.0)), precisa(env.vao.max(env.apoio_pos))) {
            (Some(sup), Some(inf)) => {
                v.sup = varoes(sup);
                // a armadura inferior mantém pelo menos a do vão simplesmente apoiado (flecha e fendas)
                if verif::area_varoes(v.inf.0, v.inf.1) < inf { v.inf = varoes(inf); }
            }
            _ => alertas.push(format!("viga com vão {:.2} m não verifica os esforços do pórtico: aumentar a secção", v.vao)),
        }
        v.msd = v.msd.max(env.vao);
        v.m_apoio = env.apoio; v.m_apoio_pos = env.apoio_pos;
        v.vsd = env.v.max(v.w * v.vao / 2.0);
        v.estribos = n.estribos(v.vsd, 0.2, d, verif::area_varoes(v.inf.0, v.inf.1), 2.0 * area(6));
    }
    let deriva = resposta.deriva;
    for (d, nome) in [(0, "x"), (1, "y")] {
        if deriva[d].0 > 0.015 { alertas.push(format!("deslocamento entre pisos de {:.1} % na direcção {nome}, acima de 1,5 %: aumentar pilares ou juntar paredes resistentes", 100.0 * deriva[d].0)); }
        if deriva[d].1 > 0.2 { alertas.push(format!("estrutura muito flexível na direcção {nome} (índice de 2.ª ordem {:.2}): aumentar pilares", deriva[d].1)); }
    }

    // momentos na base: vão para as vigas de fundação dessa direcção; sem viga, ficam na sapata
    let ligadas: Vec<[usize; 2]> = (0..pts.len()).map(|i| [false, true].map(|d| chao.iter().enumerate().filter(|(s, v)| (v.0 == i || v.1 == i) && seg_chao_vert[*s] == d).count())).collect();
    let mut med_base = vec![[0.0f64; 2]; pts.len()];
    for (i, p) in resposta.pilares.iter().enumerate() {
        for q in p.iter().filter(|q| q.base) { med_base[i][q.dir] = med_base[i][q.dir].max(q.m); med_base[i][1 - q.dir] = med_base[i][1 - q.dir].max(q.outro); }
    }
    let fund: Vec<VigaFund> = chao.iter().zip(&seg_chao_vert).map(|(v, &vert)| {
        let d = vert as usize;
        let med = [v.0, v.1].iter().map(|&i| med_base[i][d] / ligadas[i][d].max(1) as f64).fold(0.0, f64::max);
        // armadura igual em cima e em baixo (o momento inverte com o sentido da acção)
        let mut h = 0.30;
        let as_ = loop {
            let dd = h - 0.05;
            match flexao(&n, med, 0.2, dd) { Some(a) if a <= 0.012 * 0.2 * dd || h >= 0.6 => break a.max(n.rho_min * 0.2 * dd), _ => h += 0.05 }
        };
        let (fi, nb) = [(10u32, 2u32), (12, 2), (10, 3), (12, 3), (16, 2), (16, 3), (20, 3)].into_iter().find(|&(fi, nb)| area(fi) * nb as f64 >= as_).unwrap_or((20, 4));
        VigaFund { a: v.0, b: v.1, vertical: vert, vao: v.2, med, h, fi, n: nb }
    }).collect();

    let mut paredes_sapata = Vec::new();
    let mut pilares: Vec<Pilar> = Vec::new();
    let mut reaccao = 0.0;
    let mut corte_base = (0.0, 0.0);
    for (i, &(x, y)) in pts.iter().enumerate() {
        let (lado, fi) = escolhas[i];
        let (razao, _, msd, mrd) = verificar(i, lado, fi, &resposta.pilares[i], encurvadura(i, lado, &vigas));
        if razao > 1.0 { alertas.push(format!("pilar em ({x:.2}; {y:.2}) não verifica")); }
        let lambda = encurvadura(i, lado, &vigas) / (lado / 12f64.sqrt());
        let nsd = resposta.n_base[i] + n.gama_g * pp_pilar(lado, altura(i));
        let barras = (4, fi);
        let nsv = resposta.n_base_serv[i] + pp_pilar(lado, altura(i));
        let paredes_no_pilar: f64 = chao.iter().filter(|v| v.0 == i || v.1 == i).map(|v| PAREDES * v.2 / 2.0).sum();
        carga += n.gama_g * pp_pilar(lado, altura(i));
        reaccao += nsd;
        // sapata: cresce até a tensão de ponta (com o momento da base) e o derrube verificarem
        let fica = |d: usize, m: f64| if ligadas[i][d] > 0 { 0.0 } else { m / 1.5 };
        let base: Vec<(f64, f64, bool)> = resposta.pilares[i].iter().filter(|q| q.base).map(|q| ((q.n / 1.5).max(1.0) + paredes_no_pilar, fica(q.dir, q.m) + fica(1 - q.dir, q.outro), q.lateral)).collect();
        let mut sapata = teto((1.1 * (nsv + paredes_no_pilar) / solo).sqrt().max(0.70), 0.05);
        let tensao = |b: f64, nk: f64, mk: f64| { let e = mk / nk; if e <= b / 6.0 { nk / (b * b) * (1.0 + 6.0 * e / b) } else if e < b / 2.0 { 2.0 * nk / (3.0 * b * (b / 2.0 - e)) } else { f64::INFINITY } };
        while sapata < 3.0 && base.iter().any(|&(nk, mk, lat)| tensao(sapata, nk, mk) > solo * if lat { 1.25 } else { 1.1 } || mk / nk > sapata / 3.0) { sapata += 0.05; }
        if sapata >= 3.0 - 1e-9 { alertas.push(format!("sapata em ({x:.2}; {y:.2}) não verifica a tensão no solo com o momento da base")); }
        // majoração da flexão e do punçoamento pela excentricidade
        let majora = base.iter().map(|&(nk, mk, _)| 1.0 + 3.0 * mk / nk / sapata).fold(1.0, f64::max).min(2.0);
        let mut hs = teto(((sapata - lado) / 4.0 + 0.05).max(0.25), 0.05);
        let cons = (sapata - lado) / 2.0 + 0.15 * lado;
        let m = majora * (nsd + n.gama_g * paredes_no_pilar) / sapata * cons * cons / 2.0;
        let (as_, punc, ok_v) = loop {
            let d = hs - 0.06;
            let as_ = flexao(&n, m, sapata, d).unwrap_or(0.0).max(n.rho_min * sapata * d);
            let punc = verif::punconamento(&n, majora * nsd, sapata, lado, d, as_ / sapata);
            let v = majora * nsd / sapata * ((sapata - lado) / 2.0 - d).max(0.0);
            // peças sem estribos: factor 0,6 (1,6 - d) >= 0,6 do art. 53
            let k = if n.familia == crate::normas::Familia::RsaRebap { (1.6 - d).max(1.0) } else { 1.0 };
            let ok_v = v <= n.vrd_c(sapata, d, as_) * k;
            if (punc <= 1.0 && ok_v) || hs >= 0.80 { break (as_, punc, ok_v); }
            hs += 0.05;
        };
        if punc > 1.0 || !ok_v { alertas.push(format!("sapata em ({x:.2}; {y:.2}) não verifica ao corte ou punçoamento")); }
        pilares.push(Pilar { altura: altura(i), x, y, n_serv: nsv + paredes_no_pilar, nsd, msd, mrd, lado, barras, cintas: n.cintas(lado, fi), cint_fi: 6, curto: None, punc, lambda, sapata, hs, malha: malha(as_ / sapata), conj: None });
        paredes_sapata.push(paredes_no_pilar);
    }
    // deslizamento: atrito betão-solo 0,4 sobre as cargas permanentes
    let peso_base: f64 = pilares.iter().map(|p| p.n_serv).sum();
    corte_base.0 = sismo.max(vento); corte_base.1 = 0.4 * peso_base * 0.8;
    if corte_base.0 * 1.5 > corte_base.1 { alertas.push(format!("deslizamento global: força horizontal {:.0} kN contra atrito disponível {:.0} kN", corte_base.0, corte_base.1)); }
    let apoios: Vec<sapatas::Apoio> = pilares.iter().enumerate().map(|(i, p)| sapatas::Apoio { x: p.x, y: p.y, lado: p.lado, n_serv: p.n_serv, nsd: p.nsd + n.gama_g * paredes_sapata[i], sapata: p.sapata }).collect();
    let mut conjuntas = Vec::new();
    for (k, g) in sapatas::agrupar(&apoios, solo).into_iter().enumerate() {
        let (lx, ly) = (g.x1 - g.x0, g.y1 - g.y0);
        let ao_longo_x = lx >= ly;
        let (l, b) = if ao_longo_x { (lx, ly) } else { (ly, lx) };
        let cargas: Vec<(f64, f64)> = g.pilares.iter().map(|&i| (if ao_longo_x { apoios[i].x - g.x0 } else { apoios[i].y - g.y0 }, apoios[i].nsd)).collect();
        let total: f64 = cargas.iter().map(|c| c.1).sum();
        let lado = g.pilares.iter().map(|&i| apoios[i].lado).fold(0.0, f64::max);
        let cons = (b - lado) / 2.0 + 0.15 * lado;
        let mt = total / b * cons * cons / 2.0; // kNm em todo o comprimento
        let mut h = teto(((b - lado) / 4.0 + 0.05).max(0.35), 0.05);
        let (inf, sup, trans, msd, punc) = loop {
            let d = h - 0.06;
            let (mp, mn, _, v) = sapatas::esforcos(l, &cargas, lado / 2.0 + d);
            let as_ = |m: f64, larg: f64, d: f64| flexao(&n, m, larg, d).map(|a| a.max(n.rho_min * larg * d) / larg);
            let (ai, asup, at) = (as_(mp, b, d), as_(-mn, b, d), as_(mt / l, 1.0, d - 0.012));
            let punc = g.pilares.iter().map(|&i| verif::punconamento(&n, apoios[i].nsd, b.min(l), apoios[i].lado, d, ai.unwrap_or(0.0))).fold(0.0, f64::max);
            let serve = ai.is_some() && asup.is_some() && punc <= 1.0 && v <= n.vrd_c(b, d, ai.unwrap_or(0.0) * b);
            if serve || h >= 0.80 {
                if !serve { alertas.push(format!("sapata conjunta SC{} não verifica com 80 cm", k + 1)); }
                break (malha(ai.unwrap_or(0.0)), malha(asup.unwrap_or(0.0)), malha(at.unwrap_or(0.0)), (mp, -mn), punc);
            }
            h += 0.05;
        };
        for &i in &g.pilares { pilares[i].conj = Some(k); pilares[i].hs = h; pilares[i].punc = punc; }
        conjuntas.push(Conjunta { pilares: g.pilares, x0: g.x0, y0: g.y0, x1: g.x1, y1: g.y1, h, ao_longo_x, msd, inf, sup, trans, punc });
    }
    if (carga - reaccao).abs() > 0.01 * carga { alertas.push(format!("desequilíbrio na descida de cargas: {carga:.0} e {reaccao:.0} kN")); }
    let qsd = lajes.iter().map(|l| l.qsd).fold(0.0, f64::max);
    let h_viga = vigas.iter().map(|v| v.h).fold(0.30, f64::max);
    for p in pilares.iter_mut() {
        if !corte_pilar(p, &n, cob, PILAR_H - h_viga) { alertas.push(format!("pilar em ({:.2}; {:.2}) não verifica ao corte: aumentar a secção", p.x, p.y)); }
    }
    if op.sigma_adm_kpa.is_none() && matches!(op.solo.as_str(), "argila_mole" | "areia_solta") {
        alertas.push("solo fraco: as sapatas calculadas não são de confiar sem estudo geotécnico (indicar sigma_adm_kpa)".to_string());
    }
    // escada: dimensionada com os pilares já definidos
    let escada = vao_esc.zip(escada_geo).filter(|_| nn > 1).map(|(d, g)| crate::escada_estrutura::calcular(&g, &n, cob, ambiente, solo, &pilares, (nn - 1) as u32, (d.x, d.y, d.l, d.p)));
    if let Some(x) = &escada {
        alertas.extend(x.alertas.iter().cloned());
        for &i in &x.curtos {
            let p = &mut pilares[i];
            if !pilar_curto(p, &n, cob, PISO / 2.0 - x.vp.v.h) { alertas.push(format!("pilar curto em ({:.2}; {:.2}): a biela de corte não verifica; separar a viga de patamar do pilar ou aumentar a secção", p.x, p.y)); }
        }
    }
    for (k, h) in h_niveis.iter().enumerate() { if nn > 1 && lajes.iter().all(|l| l.nivel != k) { alertas.push(format!("sem laje no nível do {}", nome_piso(k))); } let _ = h; }
    let mut e = Estrutura { accoes: (0..nn).map(|k| (z[k + 1], fs[k], fx[k], fy[k])).collect(), beta, q_vento, sec: None, fund, conjuntas, escada, niveis: nn, h_niveis, norma: n, solo, sobrecarga, zonas, h_laje, qsd, recobrimento: cob, ambiente, mapa: Vec::new(), pilares, vigas, lajes, carga, reaccao, forca_h: (sismo, vento), deriva, alertas, quant: Vec::new() };
    e.sec = Some(crate::secundarios::calcular(p, &e, q_vento));
    e.mapa = crate::armaduras::mapa(&e);
    e.quant = quantidades(&e);
    e
}

/// (elemento, betão m³, aço kg do mapa com 10 % de desperdício, cofragem m²)
fn quantidades(e: &Estrutura) -> Vec<(&'static str, f64, f64, f64)> {
    let aco = |el: &str| e.mapa.iter().filter(|b| b.elem == el).map(|b| b.kg()).sum::<f64>() * 1.1;
    let mut s = ("Sapatas", 0.0, aco("Sapatas"), 0.0);
    let mut c = ("Pilares", 0.0, aco("Pilares"), 0.0);
    for p in &e.pilares {
        if p.conj.is_none() { s.1 += p.sapata * p.sapata * p.hs; s.3 += 4.0 * p.sapata * p.hs; }
        c.1 += p.lado * p.lado * p.altura; c.3 += 4.0 * p.lado * p.altura;
    }
    for g in &e.conjuntas { let (lx, ly) = (g.x1 - g.x0, g.y1 - g.y0); s.1 += lx * ly * g.h; s.3 += 2.0 * (lx + ly) * g.h; }
    let mut v = ("Vigas", 0.0, aco("Vigas"), 0.0);
    let mut f = ("Vigas de fundação", 0.0, aco("Vigas de fundação"), 0.0);
    for q in &e.vigas {
        let h = e.h_niveis[q.nivel];
        v.1 += 0.2 * (q.h - h) * q.vao; v.3 += (0.2 + 2.0 * (q.h - h)) * q.vao;
    }
    for q in &e.fund { f.1 += 0.2 * q.h * q.vao; f.3 += 2.0 * q.h * q.vao; }
    let mut l = ("Lajes", 0.0, aco("Lajes"), 0.0);
    for q in &e.lajes { let a = (q.x1 - q.x0) * (q.y1 - q.y0); l.1 += a * q.h; l.3 += a; }
    let mut r = vec![s, f, c, v, l];
    if let Some(x) = &e.sec {
        let lv: f64 = x.lintels.iter().map(|q| 0.15 * q.h * q.comp * q.quantos as f64).sum();
        let lc: f64 = x.lintels.iter().map(|q| (0.15 + 2.0 * q.h) * q.comp * q.quantos as f64).sum();
        r.push(("Lintéis", lv, aco("Lintéis"), lc));
        let p = &x.platibanda;
        r.push(("Platibanda", p.pilaretes as f64 * 0.15 * 0.15 * p.altura + p.perimetro * 0.15 * 0.10, aco("Platibanda"), p.pilaretes as f64 * 0.6 * p.altura + p.perimetro * 0.35));
        let t = &x.reservatorio;
        r.push(("Base do reservatório", t.lado * t.lado * t.h, aco("Base do reservatório"), 4.0 * t.lado * t.h));
    }
    if let Some(x) = &e.escada { r.push(("Escada", x.volume(), aco("Escada"), x.pisos as f64 * 2.0 * x.largura * (x.n as f64 * x.b.hypot(x.e) + x.patamar) + x.pisos as f64 * x.vao_vigas * (0.4 + x.vp.v.h * 2.0 + x.vc.v.h * 2.0))); }
    r
}

/// Valores indicativos (ordem de grandeza da BS 8004) para começar; não substituem o ensaio do terreno.
pub fn tensao_presumida(solo: &str) -> Option<f64> {
    Some(match solo { "rocha" => 600.0, "cascalho_denso" => 300.0, "areia_densa" => 250.0, "areia_media" => 100.0, "areia_solta" => 50.0,
        "argila_rija" => 150.0, "argila_media" => 75.0, "argila_mole" => 40.0, _ => return None })
}

fn n2(v: f64) -> String { format!("{v:.2}").replace('.', ",") }
fn ms(m: (u32, f64)) -> String { format!("Ø{}//{}", m.0, n2(m.1)) }

impl Estrutura {
    pub fn csv(&self) -> String {
        let mut s = format!("Elemento;Betão {} (m3);Aço {} (kg);Cofragem (m2)\n", self.norma.betao, self.norma.aco);
        let mut t = (0.0, 0.0, 0.0);
        for q in &self.quant { let _ = writeln!(s, "{};{};{:.0};{}", q.0, n2(q.1), q.2, n2(q.3)); t = (t.0 + q.1, t.1 + q.2, t.2 + q.3); }
        let _ = writeln!(s, "TOTAL;{};{:.0};{}", n2(t.0), t.1, n2(t.2));
        s
    }
}

pub fn folhas(p: &Projecto, e: &Estrutura) -> Vec<(String, String)> {
    let (x0, y0, x1, y1) = envolvente(p);
    let ymin = p.divisoes.iter().fold(y0, |a, d| a.min(d.y));
    let cab = |f: &mut Folha, t: &str, sub: &str| { let m = f.w / 2.0; f.texto(m, 45.0, &format!("{} · {t}", p.nome), 30.0, "#111", "middle", true); f.texto(m, 75.0, sub, 15.0, "#555", "middle", false); };
    let base = |f: &mut Folha| for d in &p.divisoes { f.rect(d.x, d.y, d.l, d.p, r##"fill="none" stroke="#ccc" stroke-width="5""##); };
    let area = (x0 - 0.8, ymin - 0.8, x1 + 0.8, y1);

    let mut saida: Vec<(String, String)> = Vec::new();
    for k in 0..e.niveis {
    let piso = p.piso(k);
    let onde = if e.niveis == 1 { "de cobertura".to_string() } else if k + 1 == e.niveis { "de cobertura".to_string() } else { format!("do tecto do {}", nome_piso(k)) };
    let mut f = Folha::nova(area, 100.0);
    for d in &piso.divisoes { f.rect(d.x, d.y, d.l, d.p, r##"fill="none" stroke="#ccc" stroke-width="5""##); }
    if let Some(d) = piso.divisoes.iter().find(|d| d.tipo == "escada" && k + 1 < e.niveis) {
        f.linha(&[(d.x, d.y), (d.x + d.l, d.y + d.p)], "#c62828", 2.0, "8 6");
        f.linha(&[(d.x, d.y + d.p), (d.x + d.l, d.y)], "#c62828", 2.0, "8 6");
        f.rotulo(d.x + d.l / 2.0, d.y + 0.25, "VÃO DA ESCADA", 14.0, "#c62828", "middle");
    }
    for (i, l) in e.lajes.iter().enumerate().filter(|l| l.1.nivel == k) {
        let (cx, cy) = ((l.x0 + l.x1) / 2.0, (l.y0 + l.y1) / 2.0);
        f.rotulo(cx, cy + 0.12, &if l.x1 - l.x0 > 2.0 { format!("L{} · h={} cm", i + 1, (l.h * 100.0).round()) } else { format!("L{}", i + 1) }, 19.0, "#1565c0", "middle");
        if l.x1 - l.x0 > 2.0 { f.rotulo(cx, cy - 0.12, &format!("x {} · y {}", ms(l.esp.0), ms(l.esp.1)), 16.0, "#555", "middle"); }
    }
    for (i, v) in e.vigas.iter().enumerate().filter(|v| v.1.nivel == k) {
        let (a, b) = (&e.pilares[v.a], &e.pilares[v.b]);
        f.linha(&[(a.x, a.y), (b.x, b.y)], "#8d4a12", 8.0, "");
        let (mx, my) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        let t = format!("V{} 20×{}", i + 1, (v.h * 100.0).round());
        if (a.x - b.x).abs() < 0.05 { let (u, w) = (f.x(mx) - 8.0, f.y(my)); let _ = write!(f.s, r##"<text transform="translate({u:.0},{w:.0}) rotate(-90)" font-size="17" text-anchor="middle" font-weight="bold" fill="#8d4a12">{t}</text>"##); }
        else { f.rotulo(mx, my + 0.08, &t, 17.0, "#8d4a12", "middle"); }
    }
    for (i, c) in e.pilares.iter().enumerate().filter(|c| c.1.altura + 0.01 >= PILAR_H + PISO * k as f64) {
        f.rect(c.x - c.lado / 2.0, c.y - c.lado / 2.0, c.lado, c.lado, r##"fill="#111""##);
        f.rotulo(c.x + 0.14, c.y - 0.24, &format!("P{}", i + 1), 18.0, "#c62828", "start");
    }
    cab(&mut f, "Planta estrutural", &format!("Vigas, pilares e laje {onde} · pré-dimensionamento"));
    let h1 = f.y(ymin - 0.8) + 40.0;
    let suf = if e.niveis == 1 { String::new() } else { format!(" {}", k + 1) };
    saida.push((format!("Planta estrutural{suf}"), f.fechar(h1)));
    }

    let mut f = Folha::nova((area.0, area.1, area.2, area.3 + 0.6), 100.0);
    base(&mut f);
    for (i, v) in e.fund.iter().enumerate() {
        let (a, b) = (&e.pilares[v.a], &e.pilares[v.b]);
        f.linha(&[(a.x, a.y), (b.x, b.y)], "#8d4a12", 5.0, "10 5");
        let (mx, my) = ((a.x + b.x) / 2.0, (a.y + b.y) / 2.0);
        if v.vao > 1.2 { f.rotulo(mx, my + 0.08, &format!("VF{}", i + 1), 14.0, "#8d4a12", "middle"); }
    }
    for (i, c) in e.pilares.iter().enumerate() {
        if c.conj.is_none() {
            f.rect(c.x - c.sapata / 2.0, c.y - c.sapata / 2.0, c.sapata, c.sapata, r##"fill="#e3f2fd" fill-opacity="0.6" stroke="#1565c0" stroke-width="2""##);
            f.rotulo(c.x, c.y - c.sapata / 2.0 - 0.16, &format!("S{} {}×{}", i + 1, n2(c.sapata), n2(c.sapata)), 16.0, "#1565c0", "middle");
        }
    }
    for (k, g) in e.conjuntas.iter().enumerate() {
        f.rect(g.x0, g.y0, g.x1 - g.x0, g.y1 - g.y0, r##"fill="#fff3e0" fill-opacity="0.7" stroke="#e65100" stroke-width="2.5""##);
        f.rotulo((g.x0 + g.x1) / 2.0, g.y0 - 0.16, &format!("SC{} {}×{}×{}", k + 1, n2(g.x1 - g.x0), n2(g.y1 - g.y0), n2(g.h)), 16.0, "#e65100", "middle");
    }
    for (i, c) in e.pilares.iter().enumerate() {
        f.rect(c.x - c.lado / 2.0, c.y - c.lado / 2.0, c.lado, c.lado, r##"fill="#111""##);
        if c.conj.is_some() { f.rotulo(c.x + 0.14, c.y - 0.24, &format!("P{}", i + 1), 16.0, "#c62828", "start"); }
    }
    cab(&mut f, "Planta de fundações", &format!("Sapatas e vigas de fundação · solo admitido {:.0} kPa (confirmar no local)", e.solo));
    let h2 = f.y(ymin - 0.8) + 40.0;
    let fund = f.fechar(h2);

    saida.push(("Planta de fundacoes".to_string(), fund));
    saida
}

#[cfg(test)]
mod testes {
    /// Verificação por cálculo inverso: a armadura calculada devolve o momento pedido.
    #[test]
    fn flexao_fecha() {
        let (m, b, d) = (60.0, 0.20, 0.41);
        let a = super::flexao(&crate::normas::RSA_REBAP, m, b, d).unwrap();
        let x = a * crate::normas::RSA_REBAP.fyd / (crate::normas::RSA_REBAP.sigma_c * b);
        assert!((a * crate::normas::RSA_REBAP.fyd * (d - x / 2.0) - m).abs() < 0.01);
    }

    /// EC2, viga 20x41 com 60 kNm: z/d e área conferidos à mão (mu = 0,126; As = 3,61 cm2).
    #[test]
    fn eurocodigo_viga() {
        let a = super::flexao(&crate::normas::EUROCODIGO, 60.0, 0.20, 0.41).unwrap();
        assert!((a * 1e4 - 3.61).abs() < 0.03, "{}", a * 1e4);
    }
    /// REBAP, mesma viga: mu = 0,157; As = 4,60 cm2.
    #[test]
    fn rebap_viga() {
        let a = super::flexao(&crate::normas::RSA_REBAP, 60.0, 0.20, 0.41).unwrap();
        assert!((a * 1e4 - 4.60).abs() < 0.03, "{}", a * 1e4);
    }
}

#[cfg(test)]
mod testes_interaccao {
    /// Em flexão simples o pilar resiste perto de As·fyd·(d − d'); com compressão moderada resiste mais.
    #[test]
    fn interaccao() {
        let n = &crate::normas::RSA_REBAP;
        let m0 = super::momento_resistente(n, 0.30, 0.05, 16, 0.0).unwrap();
        let as_fyd = 2.0 * super::area(16) * n.fyd;
        assert!(m0 > 0.9 * as_fyd * 0.20 && m0 < 1.25 * as_fyd * 0.25, "{m0}");
        assert!(super::momento_resistente(n, 0.30, 0.05, 16, 300.0).unwrap() > m0);
        assert!(super::momento_resistente(n, 0.20, 0.05, 10, 900.0).is_none());
    }
}

#[cfg(test)]
mod testes_lajes {
    /// Valores de tabela: painel interior quadrado 0,024 / 0,031; simplesmente apoiado ≈ 0,055.
    #[test]
    fn coeficientes_bs8110() {
        let c = super::coeficientes(4.0, 4.0, [true; 4]);
        assert!((c.0 - 0.024).abs() < 0.001 && (c.2 - 0.031).abs() < 0.001, "{c:?}");
        let c = super::coeficientes(4.0, 4.0, [false; 4]);
        assert!((c.0 - 0.055).abs() < 0.002 && c.2 > 0.0, "{c:?}");
    }
}

#[cfg(test)]
mod testes_curto {
    #[test]
    fn pilar_curto_aperta_as_cintas() {
        let n = crate::normas::Norma::clone(&crate::normas::RSA_REBAP);
        let mut p = super::Pilar { altura: 3.6, x: 0.0, y: 0.0, n_serv: 200.0, nsd: 300.0, msd: 20.0, mrd: 40.0, lado: 0.25, barras: (4, 12), cintas: 0.15, cint_fi: 6, curto: None, lambda: 40.0, punc: 0.5, sapata: 1.0, hs: 0.3, malha: (10, 0.15), conj: None };
        assert!(super::pilar_curto(&mut p, &n, 0.025, 1.2));
        let (_, v, vmax) = p.curto.unwrap();
        assert!(p.cint_fi == 8 && p.cintas <= 0.09 + 1e-9 && v > 40.0 && v < vmax);
    }
}
