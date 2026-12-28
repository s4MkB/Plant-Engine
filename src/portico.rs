//! Pórticos planos por rigidez directa (3 graus de liberdade por nó). Unidades kN e m.
//! Momentos das barras: positivos = tracção na fibra inferior (vigas).

#[derive(Clone, Copy)]
pub struct Barra { pub i: usize, pub j: usize, pub ea: f64, pub ei: f64, /// carga vertical para baixo, kN/m (só em vigas horizontais)
    pub w: f64 }

/// Esforços nos extremos: normal (compressão positiva), transverso e momento flector em i e em j.
#[derive(Clone, Copy, Default)]
pub struct Esforco { pub n: f64, pub vi: f64, pub vj: f64, pub mi: f64, pub mj: f64 }

pub struct Solucao { pub u: Vec<[f64; 3]>, pub barras: Vec<Esforco> }

fn locais(l: f64, ea: f64, ei: f64) -> [[f64; 6]; 6] {
    let (a, b, c, d, e) = (ea / l, 12.0 * ei / l.powi(3), 6.0 * ei / (l * l), 4.0 * ei / l, 2.0 * ei / l);
    [[a, 0.0, 0.0, -a, 0.0, 0.0], [0.0, b, c, 0.0, -b, c], [0.0, c, d, 0.0, -c, e],
     [-a, 0.0, 0.0, a, 0.0, 0.0], [0.0, -b, -c, 0.0, b, -c], [0.0, c, e, 0.0, -c, d]]
}
fn rotacao(cx: f64, cz: f64) -> [[f64; 6]; 6] {
    let mut t = [[0.0; 6]; 6];
    for k in [0, 3] { t[k][k] = cx; t[k][k + 1] = cz; t[k + 1][k] = -cz; t[k + 1][k + 1] = cx; t[k + 2][k + 2] = 1.0; }
    t
}

/// `nos`: (x, z). `fixos`: nós encastrados. `forcas`: (nó, força horizontal).
pub fn resolver(nos: &[(f64, f64)], barras: &[Barra], fixos: &[usize], forcas: &[(usize, f64)]) -> Option<Solucao> {
    let ng = nos.len() * 3;
    let mut k = vec![vec![0.0; ng + 1]; ng];
    for &(no, h) in forcas { k[no * 3][ng] += h; }
    let geo = |b: &Barra| { let (a, c) = (nos[b.i], nos[b.j]); let l = (c.0 - a.0).hypot(c.1 - a.1); (l, (c.0 - a.0) / l, (c.1 - a.1) / l) };
    // forças de encastramento perfeito (locais) da carga distribuída
    let fep = |b: &Barra, l: f64| [0.0, b.w * l / 2.0, b.w * l * l / 12.0, 0.0, b.w * l / 2.0, -b.w * l * l / 12.0];
    for b in barras {
        let (l, cx, cz) = geo(b);
        let (kl, t) = (locais(l, b.ea, b.ei), rotacao(cx, cz));
        let dof: Vec<usize> = [b.i, b.j].iter().flat_map(|&n| [3 * n, 3 * n + 1, 3 * n + 2]).collect();
        let f = fep(b, l);
        for r in 0..6 {
            for c in 0..6 { let mut v = 0.0; for p in 0..6 { for q in 0..6 { v += t[p][r] * kl[p][q] * t[q][c]; } } k[dof[r]][dof[c]] += v; }
            for p in 0..6 { k[dof[r]][ng] -= t[p][r] * f[p]; }
        }
    }
    for &n in fixos { for d in 3 * n..3 * n + 3 { for c in 0..=ng { k[d][c] = 0.0; } for r in 0..ng { k[r][d] = 0.0; } k[d][d] = 1.0; } }
    // eliminação de Gauss com escolha de pivô
    for c in 0..ng {
        let p = (c..ng).max_by(|&a, &b| k[a][c].abs().total_cmp(&k[b][c].abs()))?;
        if k[p][c].abs() < 1e-9 { return None; }
        k.swap(c, p);
        for r in c + 1..ng {
            let f = k[r][c] / k[c][c];
            if f != 0.0 { for q in c..=ng { k[r][q] -= f * k[c][q]; } }
        }
    }
    let mut x = vec![0.0; ng];
    for r in (0..ng).rev() { let s: f64 = (r + 1..ng).map(|c| k[r][c] * x[c]).sum(); x[r] = (k[r][ng] - s) / k[r][r]; }
    let esf = barras.iter().map(|b| {
        let (l, cx, cz) = geo(b);
        let (kl, t) = (locais(l, b.ea, b.ei), rotacao(cx, cz));
        let g: Vec<f64> = [b.i, b.j].iter().flat_map(|&n| [x[3 * n], x[3 * n + 1], x[3 * n + 2]]).collect();
        let ul: Vec<f64> = (0..6).map(|r| (0..6).map(|c| t[r][c] * g[c]).sum()).collect();
        let f = fep(b, l);
        let s: Vec<f64> = (0..6).map(|r| (0..6).map(|c| kl[r][c] * ul[c]).sum::<f64>() + f[r]).collect();
        Esforco { n: s[0], vi: s[1], vj: s[4], mi: -s[2], mj: s[5] }
    }).collect();
    Some(Solucao { u: (0..nos.len()).map(|n| [x[3 * n], x[3 * n + 1], x[3 * n + 2]]).collect(), barras: esf })
}


/// Viga do edifício: pilares a e b, direcção, nível, secção (b fixo 0,20) e cargas de cálculo e de serviço (kN/m).
pub struct VigaE { pub a: usize, pub b: usize, pub vertical: bool, pub nivel: usize, pub h: f64, pub w: f64, pub ws: f64, /// só cargas permanentes
    pub wg: f64 }
/// Envolvente de uma viga: momento máximo de apoio (tracção em cima), positivo no apoio e no vão, e transverso.
#[derive(Clone, Copy, Default)]
pub struct EnvViga { pub apoio: f64, pub apoio_pos: f64, pub vao: f64, pub v: f64 }
/// Esforços num extremo de pilar: N, momento na direcção do caso e momento gravítico na outra; `lateral` marca vento ou sismo.
#[derive(Clone, Copy)]
pub struct Pedido { pub n: f64, pub m: f64, pub outro: f64, pub base: bool, pub lateral: bool, pub dir: usize }
pub struct Resposta { pub vigas: Vec<EnvViga>, pub pilares: Vec<Vec<Pedido>>, pub n_base: Vec<f64>, pub n_base_serv: Vec<f64>,
    /// por direcção: (deslocamento entre pisos relativo máximo, índice de 2.ª ordem θ máximo)
    pub deriva: [(f64, f64); 2], pub singular: bool }

pub struct Edificio<'a> { pub pts: &'a [(f64, f64)], pub topo: &'a [usize], pub vigas: &'a [VigaE], pub lados: &'a [f64],
    /// cotas dos nós: [0, tecto do r/c, tecto do 1.º, ...]
    pub z: &'a [f64], pub ecm: f64,
    /// forças características por piso, [direcção x, direcção y]
    pub vento: [Vec<f64>; 2], pub sismo: [Vec<f64>; 2],
    /// factor de ductilidade a repor nos deslocamentos sísmicos
    pub eta: f64 }

struct Modelo { nos: Vec<(f64, f64)>, barras: Vec<Barra>, fixos: Vec<usize>, cols: Vec<(usize, usize, usize)>, vigas: Vec<(usize, usize)>, mestre: Vec<usize>, posicao: Vec<f64> }

impl Edificio<'_> {
    /// Junta todos os pórticos de uma direcção num só modelo plano, ligados em cada piso por bielas rígidas (diafragma).
    fn modelo(&self, dir_y: bool) -> Modelo {
        let fixo = |i: usize| if dir_y { self.pts[i].0 } else { self.pts[i].1 };
        let corre = |i: usize| if dir_y { self.pts[i].1 } else { self.pts[i].0 };
        let mut ordem: Vec<usize> = (0..self.pts.len()).collect();
        ordem.sort_by(|&a, &b| fixo(a).total_cmp(&fixo(b)).then(corre(a).total_cmp(&corre(b))));
        let mut linhas: Vec<Vec<usize>> = Vec::new();
        for i in ordem { match linhas.last_mut() { Some(l) if (fixo(l[0]) - fixo(i)).abs() < 0.05 => l.push(i), _ => linhas.push(vec![i]) } }
        let mut m = Modelo { nos: Vec::new(), barras: Vec::new(), fixos: Vec::new(), cols: Vec::new(), vigas: Vec::new(), mestre: Vec::new(), posicao: self.pts.iter().enumerate().map(|(i, _)| fixo(i)).collect() };
        let mut no = vec![Vec::new(); self.pts.len()];
        for (f, l) in linhas.iter().enumerate() {
            for &i in l {
                for k in 0..=self.topo[i] + 1 { no[i].push(m.nos.len()); m.nos.push((corre(i) + 1000.0 * f as f64, self.z[k])); }
                m.fixos.push(no[i][0]);
                let a = self.lados[i];
                for k in 0..=self.topo[i] {
                    m.cols.push((i, k, m.barras.len()));
                    // rigidez fendilhada: 0,7 EI nos pilares
                    m.barras.push(Barra { i: no[i][k], j: no[i][k + 1], ea: self.ecm * a * a, ei: 0.7 * self.ecm * a.powi(4) / 12.0, w: 0.0 });
                }
            }
        }
        for (v, q) in self.vigas.iter().enumerate().filter(|q| q.1.vertical == dir_y) {
            m.vigas.push((v, m.barras.len()));
            // 0,5 EI nas vigas
            m.barras.push(Barra { i: no[q.a][q.nivel + 1], j: no[q.b][q.nivel + 1], ea: self.ecm * 0.2 * q.h, ei: 0.5 * self.ecm * 0.2 * q.h.powi(3) / 12.0, w: 0.0 });
        }
        for k in 1..self.z.len() {
            let com: Vec<&Vec<usize>> = linhas.iter().filter(|l| l.iter().any(|&i| self.topo[i] + 1 >= k)).collect();
            let pontas: Vec<(usize, usize)> = com.iter().map(|l| { let v: Vec<usize> = l.iter().copied().filter(|&i| self.topo[i] + 1 >= k).collect(); (no[v[0]][k], no[v[v.len() - 1]][k]) }).collect();
            for w in pontas.windows(2) { m.barras.push(Barra { i: w[0].1, j: w[1].0, ea: 1e10, ei: 0.0, w: 0.0 }); }
            // dentro de cada linha, o diafragma também une os pilares sem viga nessa direcção
            for l in &com { let v: Vec<usize> = l.iter().copied().filter(|&i| self.topo[i] + 1 >= k).collect();
                for w in v.windows(2) { m.barras.push(Barra { i: no[w[0]][k], j: no[w[1]][k], ea: 1e8, ei: 0.0, w: 0.0 }); } }
            m.mestre.push(pontas.first().map_or(0, |p| p.0));
        }
        m
    }

    pub fn analisar(&self) -> Resposta {
        let np = self.pts.len();
        let mut r = Resposta { vigas: vec![EnvViga::default(); self.vigas.len()], pilares: vec![Vec::new(); np], n_base: vec![0.0; np], n_base_serv: vec![0.0; np], deriva: [(0.0, 0.0); 2], singular: false };
        let modelos = [self.modelo(false), self.modelo(true)];
        // gravidade: [cálculo, serviço] em cada direcção
        let mut grav: Vec<Vec<Solucao>> = Vec::new();
        for m in &modelos {
            let mut v = Vec::new();
            for t in 0..3 {
                let mut b = m.barras.clone();
                for &(q, i) in &m.vigas { b[i].w = [self.vigas[q].w, self.vigas[q].ws, self.vigas[q].wg][t]; }
                match resolver(&m.nos, &b, &m.fixos, &[]) { Some(s) => v.push(s), None => { r.singular = true; return r; } }
            }
            grav.push(v);
        }
        // N e momento gravíticos de cada troço de pilar, por direcção e tipo de carga
        let col = |d: usize, t: usize, i: usize, k: usize| { let m = &modelos[d]; let b = m.cols.iter().find(|c| c.0 == i && c.1 == k).unwrap().2; grav[d][t].barras[b] };
        for i in 0..np { r.n_base[i] = col(0, 0, i, 0).n + col(1, 0, i, 0).n; r.n_base_serv[i] = col(0, 1, i, 0).n + col(1, 1, i, 0).n; }
        for d in 0..2 {
            let m = &modelos[d];
            let (pmin, pmax) = m.posicao.iter().fold((f64::MAX, f64::MIN), |a, &x| (a.0.min(x), a.1.max(x)));
            // RSA art. 32.2: torção acidental pelo factor 1 + 0,6 x/a
            let torcao = |i: usize| 1.0 + 0.6 * (m.posicao[i] - (pmin + pmax) / 2.0).abs() / (pmax - pmin).max(1.0);
            // casos: (gravidade usada, forças, factor nas forças, é sismo)
            // gravidade 2: só permanentes (mínimo esforço normal com vento ou sismo)
            let casos: [(usize, Option<&Vec<f64>>, f64, bool); 9] = [(0, None, 0.0, false),
                (2, Some(&self.vento[d]), 1.5, false), (2, Some(&self.vento[d]), -1.5, false), (2, Some(&self.sismo[d]), 1.5, true), (2, Some(&self.sismo[d]), -1.5, true),
                (0, Some(&self.vento[d]), 1.5, false), (0, Some(&self.vento[d]), -1.5, false), (1, Some(&self.sismo[d]), 1.5, true), (1, Some(&self.sismo[d]), -1.5, true)];
            for (t, forcas, fator, sismico) in casos {
                let lateral = forcas.is_some();
                let mut b = m.barras.clone();
                for &(q, i) in &m.vigas { b[i].w = [self.vigas[q].w, self.vigas[q].ws, self.vigas[q].wg][t]; }
                let mut amp = 1.0;
                let sol;
                let esf: Vec<Esforco> = if let Some(fk) = forcas {
                    let cargas: Vec<(usize, f64)> = fk.iter().enumerate().map(|(k, &h)| (m.mestre[k], h * fator)).collect();
                    // só as forças, para medir deslocamentos e 2.ª ordem
                    let Some(h) = resolver(&m.nos, &m.barras, &m.fixos, &cargas) else { r.singular = true; return r };
                    let (mut deriva, mut teta) = (0.0f64, 0.0f64);
                    for k in 1..self.z.len() {
                        let u = |k: usize| if k == 0 { 0.0 } else { h.u[m.mestre[k - 1]][0] };
                        let (delta, alt) = ((u(k) - u(k - 1)).abs() / 1.5 * if sismico { self.eta } else { 1.0 }, self.z[k] - self.z[k - 1]);
                        let p: f64 = (0..np).filter(|&i| self.topo[i] + 1 >= k).map(|i| col(d, 1, i, k - 1).n + col(1 - d, 1, i, k - 1).n).sum();
                        let v: f64 = fk[k - 1..].iter().sum::<f64>().abs();
                        deriva = deriva.max(delta / alt);
                        if v > 0.01 { teta = teta.max(p * delta / (v * alt)); }
                    }
                    r.deriva[d] = (r.deriva[d].0.max(deriva), r.deriva[d].1.max(teta));
                    if teta > 0.1 { amp = 1.0 / (1.0 - teta.min(0.3)); }
                    let Some(s) = resolver(&m.nos, &b, &m.fixos, &cargas) else { r.singular = true; return r };
                    sol = s;
                    // gravidade mais a parte lateral ampliada pela torção e pela 2.ª ordem
                    sol.barras.iter().enumerate().map(|(n, e)| {
                        let g = grav[d][t].barras[n];
                        let dono = m.cols.iter().find(|c| c.2 == n).map(|c| c.0).or_else(|| m.vigas.iter().find(|v| v.1 == n).map(|v| self.vigas[v.0].a));
                        let f = amp * dono.map_or(1.0, torcao);
                        let mix = |g: f64, e: f64| g + (e - g) * f;
                        Esforco { n: mix(g.n, e.n), vi: mix(g.vi, e.vi), vj: mix(g.vj, e.vj), mi: mix(g.mi, e.mi), mj: mix(g.mj, e.mj) }
                    }).collect()
                } else { grav[d][t].barras.clone() };
                for &(q, i) in &m.vigas {
                    let (e, v) = (esf[i], &self.vigas[q]);
                    let l = m.nos[m.barras[i].j].0 - m.nos[m.barras[i].i].0;
                    let w = [v.w, v.ws, v.wg][t];
                    // momento ao longo do vão: M(x) = Mi + Vi·x - w·x²/2
                    let x = (e.vi / w.max(1e-9)).clamp(0.0, l);
                    let vao = e.mi + e.vi * x - w * x * x / 2.0;
                    let env = &mut r.vigas[q];
                    env.apoio = env.apoio.max(-e.mi).max(-e.mj);
                    env.apoio_pos = env.apoio_pos.max(e.mi).max(e.mj);
                    env.vao = env.vao.max(vao);
                    env.v = env.v.max(e.vi.abs()).max(e.vj.abs());
                }
                for &(i, k, b_) in &m.cols {
                    let (e, o) = (esf[b_], col(1 - d, t, i, k));
                    for (m_, outro, base) in [(e.mi, o.mi, k == 0), (e.mj, o.mj, false)] {
                        r.pilares[i].push(Pedido { n: e.n + o.n, m: m_.abs(), outro: outro.abs(), base, lateral, dir: d });
                    }
                }
            }
        }
        r
    }
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Consola vertical: δ = H·h³/3EI e M = H·h na base.
    #[test]
    fn consola() {
        let s = resolver(&[(0.0, 0.0), (0.0, 3.0)], &[Barra { i: 0, j: 1, ea: 1e6, ei: 1000.0, w: 0.0 }], &[0], &[(1, 10.0)]).unwrap();
        assert!((s.u[1][0] - 10.0 * 27.0 / 3000.0).abs() < 1e-9);
        assert!((s.barras[0].mi.abs() - 30.0).abs() < 1e-9);
    }
    /// Viga biencastrada: -wL²/12 nos apoios e reacções wL/2.
    #[test]
    fn biencastrada() {
        let s = resolver(&[(0.0, 0.0), (4.0, 0.0)], &[Barra { i: 0, j: 1, ea: 1e6, ei: 1000.0, w: 12.0 }], &[0, 1], &[]).unwrap();
        let b = s.barras[0];
        assert!((b.mi + 16.0).abs() < 1e-9 && (b.mj + 16.0).abs() < 1e-9 && (b.vi - 24.0).abs() < 1e-9 && (b.vj - 24.0).abs() < 1e-9);
    }
}
#[cfg(test)]
mod comparacao {
    /// Pórtico de 2 vãos e 2 pisos; os números são impressos para comparar com o PyNite.
    #[test]
    fn dois_vaos_dois_pisos() {
        use super::*;
        let xs = [0.0, 4.0, 9.0];
        let nos: Vec<(f64, f64)> = [0.0, 3.3, 6.3].iter().flat_map(|&z| xs.iter().map(move |&x| (x, z))).collect();
        let mut b = Vec::new();
        for k in 0..2 { for i in 0..3 { b.push(Barra { i: k * 3 + i, j: (k + 1) * 3 + i, ea: 1.2e6, ei: 2800.0, w: 0.0 }); } }
        for k in 1..3 { for i in 0..2 { b.push(Barra { i: k * 3 + i, j: k * 3 + i + 1, ea: 2.4e6, ei: 9000.0, w: 22.0 }); } }
        let s = resolver(&nos, &b, &[0, 1, 2], &[(3, 15.0), (6, 25.0)]).unwrap();
        for e in &s.barras { println!("{:.3} {:.3} {:.3}", e.n, e.mi.abs(), e.mj.abs()); }
        println!("drift {:.6}", s.u[6][0]);
    }
}
