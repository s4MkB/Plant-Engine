//! Sapatas conjuntas: quando duas sapatas isoladas se sobrepõem, passam a uma só, rectangular e centrada na resultante.

/// Pilar visto pela fundação: posição, lado, carga de serviço, carga de cálculo e lado da sapata isolada.
#[derive(Clone, Copy)]
pub struct Apoio { pub x: f64, pub y: f64, pub lado: f64, pub n_serv: f64, pub nsd: f64, pub sapata: f64 }

pub struct Grupo { pub pilares: Vec<usize>, pub x0: f64, pub y0: f64, pub x1: f64, pub y1: f64 }

fn teto(v: f64) -> f64 { (v / 0.05 - 1e-9).ceil() * 0.05 }

fn caixa(a: &[Apoio], idx: &[usize], solo: f64) -> Grupo {
    let n: f64 = idx.iter().map(|&i| a[i].n_serv).sum();
    let xr = idx.iter().map(|&i| a[i].x * a[i].n_serv).sum::<f64>() / n;
    let yr = idx.iter().map(|&i| a[i].y * a[i].n_serv).sum::<f64>() / n;
    let meia = |f: &dyn Fn(&Apoio) -> f64| idx.iter().map(|&i| f(&a[i]) + a[i].lado / 2.0 + 0.20).fold(0.35, f64::max);
    let (mut lx, mut ly) = (2.0 * meia(&|p| (p.x - xr).abs()), 2.0 * meia(&|p| (p.y - yr).abs()));
    let nec = 1.1 * n / solo;
    if lx * ly < nec {
        // alarga o lado menor até à área necessária, sem o tornar maior que o outro
        let lado = nec.sqrt();
        if lx >= ly { if nec / lx <= lx { ly = nec / lx } else { lx = lado; ly = lado } }
        else if nec / ly <= ly { lx = nec / ly } else { lx = lado; ly = lado }
    }
    let (lx, ly) = (teto(lx), teto(ly));
    Grupo { pilares: idx.to_vec(), x0: xr - lx / 2.0, y0: yr - ly / 2.0, x1: xr + lx / 2.0, y1: yr + ly / 2.0 }
}

/// Funde sucessivamente as sapatas que se sobrepõem. Devolve só os grupos com dois ou mais pilares.
pub fn agrupar(a: &[Apoio], solo: f64) -> Vec<Grupo> {
    let mut g: Vec<Grupo> = a.iter().enumerate().map(|(i, p)| Grupo { pilares: vec![i], x0: p.x - p.sapata / 2.0, y0: p.y - p.sapata / 2.0, x1: p.x + p.sapata / 2.0, y1: p.y + p.sapata / 2.0 }).collect();
    loop {
        let par = (0..g.len()).flat_map(|i| (i + 1..g.len()).map(move |j| (i, j)))
            .find(|&(i, j)| g[i].x0 < g[j].x1 - 1e-6 && g[j].x0 < g[i].x1 - 1e-6 && g[i].y0 < g[j].y1 - 1e-6 && g[j].y0 < g[i].y1 - 1e-6);
        let Some((i, j)) = par else { break };
        let mut idx = g.remove(j).pilares;
        idx.extend(g.remove(i).pilares);
        idx.sort();
        g.push(caixa(a, &idx, solo));
    }
    g.retain(|x| x.pilares.len() > 1);
    g.sort_by_key(|x| x.pilares[0]);
    g
}

/// Sapata rígida como viga invertida: momento máximo (tracção em baixo), mínimo (tracção em cima), momento final
/// (deve ser nulo: equilíbrio) e esforço transverso fora da zona `livre` de cada carga.
pub fn esforcos(comp: f64, cargas: &[(f64, f64)], livre: f64) -> (f64, f64, f64, f64) {
    let total: f64 = cargas.iter().map(|c| c.1).sum();
    let e = cargas.iter().map(|c| c.0 * c.1).sum::<f64>() / total - comp / 2.0;
    let (a, b) = (total / comp * (1.0 - 6.0 * e / comp), total / comp * 12.0 * e / (comp * comp)); // q(x) = a + b·x
    let (mut mp, mut mn, mut fim, mut v) = (0.0f64, 0.0f64, 0.0, 0.0f64);
    for k in 0..=400 {
        let x = comp * k as f64 / 400.0;
        let m = a * x * x / 2.0 + b * x * x * x / 6.0 - cargas.iter().filter(|c| c.0 < x).map(|c| c.1 * (x - c.0)).sum::<f64>();
        mp = mp.max(m); mn = mn.min(m); fim = m;
        if cargas.iter().all(|c| (c.0 - x).abs() > livre) {
            v = v.max((a * x + b * x * x / 2.0 - cargas.iter().filter(|c| c.0 < x).map(|c| c.1).sum::<f64>()).abs());
        }
    }
    (mp, mn, fim, v)
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn junta_e_equilibra() {
        let p = |x| Apoio { x, y: 0.0, lado: 0.3, n_serv: 300.0, nsd: 450.0, sapata: 1.8 };
        let g = agrupar(&[p(0.0), p(1.6)], 100.0);
        assert_eq!(g.len(), 1);
        let l = g[0].x1 - g[0].x0;
        assert!(l * (g[0].y1 - g[0].y0) >= 1.1 * 600.0 / 100.0 - 1e-6);
        let (mp, mn, fim, _) = esforcos(l, &[(0.0 - g[0].x0, 450.0), (1.6 - g[0].x0, 450.0)], 0.4);
        assert!(fim.abs() < 0.5 && mp >= 0.0 && mn <= 0.0, "{mp} {mn} {fim}");
    }
}
