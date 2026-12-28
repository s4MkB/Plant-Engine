//! Cortes A-A e B-B gerados do projecto e da estrutura calculada.
use crate::caderno::{linha, rect, texto, Pagina, AH, AW, AX, AY};
use crate::comum::envolvente;
use crate::escada::PISO;
use crate::estrutura::Estrutura;
use crate::{fechada, segmento, Divisao, Projecto, PAREDE};
use std::fmt::Write;

const P: f64 = 0.30; // rés-do-chão acima do terreno
const H: f64 = 2.80; // pé-direito (até à laje de 0,20 com revestimentos)

struct Vao { nivel: usize, seg: (f64, f64, f64, f64), peitoril: f64, topo: f64 }

fn vaos(projecto: &Projecto) -> Vec<Vao> {
    let mut v = Vec::new();
    for p in &projecto.pisos_todos() {
        let d = |id: &str| p.divisoes.iter().find(|d| d.id == id).expect("divisão");
        for q in &p.portas { if let Some(seg) = segmento(d(&q.de), &q.lado, q.pos, q.largura) { v.push(Vao { nivel: p.nivel, seg, peitoril: 0.0, topo: 2.2 }); } }
        for j in &p.janelas {
            let q = d(&j.de);
            if let Some(seg) = segmento(q, &j.lado, j.pos, j.largura) { v.push(Vao { nivel: p.nivel, seg, peitoril: if q.tipo == "wc" { 1.6 } else { 1.0 }, topo: 2.2 }); }
        }
    }
    v
}

/// Intervalo de uma divisão na direcção do plano (`ao_longo_y`: plano x = c) e na perpendicular.
fn eixos(d: &Divisao, ao_longo_y: bool) -> ((f64, f64), (f64, f64)) {
    if ao_longo_y { ((d.y, d.y + d.p), (d.x, d.x + d.l)) } else { ((d.x, d.x + d.l), (d.y, d.y + d.p)) }
}

/// Posição do plano: passa pela escada se houver; senão onde corta mais divisões e vãos.
fn escolher(projecto: &Projecto, ao_longo_y: bool) -> f64 {
    let (x0, y0, x1, y1) = envolvente(projecto);
    let (a, b) = if ao_longo_y { (x0, x1) } else { (y0, y1) };
    let vaos = vaos(projecto);
    let escada = projecto.divisoes.iter().find(|d| d.tipo == "escada" && projecto.n_pisos() > 1);
    let nota = |c: f64| {
        let salas = projecto.todas_divisoes().filter(|d| { let t = eixos(d, ao_longo_y).1; fechada(d) && c > t.0 + 0.2 && c < t.1 - 0.2 }).count();
        let abertos = vaos.iter().filter(|v| { let (s0, s1, t0) = if ao_longo_y { (v.seg.0, v.seg.2, v.seg.1 - v.seg.3) } else { (v.seg.1, v.seg.3, v.seg.0 - v.seg.2) }; t0.abs() < 1e-6 && c > s0 + 0.1 && c < s1 - 0.1 }).count();
        let na_escada = escada.map_or(false, |d| { let t = eixos(d, ao_longo_y).1; c > t.0 + 0.2 && c < t.0 + (t.1 - t.0) * 0.45 });
        salas * 2 + abertos * 3 + if na_escada { 40 } else { 0 }
    };
    let n = ((b - a) / 0.05) as usize;
    (1..n).map(|i| a + i as f64 * 0.05).fold((0, (a + b) / 2.0), |m, c| { let v = nota(c); if v > m.0 { (v, c) } else { m } }).1
}

/// (x do corte A-A, y do corte B-B)
pub fn posicoes(projecto: &Projecto) -> (f64, f64) { (escolher(projecto, true), escolher(projecto, false)) }

fn folha(projecto: &Projecto, e: &Estrutura, ao_longo_y: bool, c: f64, nome: &str) -> Pagina {
    let pisos = projecto.pisos_todos();
    let nn = pisos.len();
    let vaos = vaos(projecto);
    let (x0, y0, x1, y1) = envolvente(projecto);
    let (a0, a1) = if ao_longo_y {
        (projecto.todas_divisoes().fold(y0, |m, d| m.min(d.y)), projecto.todas_divisoes().fold(y1, |m, d| m.max(d.y + d.p)))
    } else { (projecto.todas_divisoes().fold(x0, |m, d| m.min(d.x)), projecto.todas_divisoes().fold(x1, |m, d| m.max(d.x + d.l))) };
    let cobertura = P + H + PISO * (nn - 1) as f64 + 0.20;
    let prof = e.pilares.iter().map(|q| 0.40 + q.hs).fold(0.65, f64::max);
    let (zmin, zmax) = (-prof - 0.15, cobertura + 0.52);
    let n = [50u32, 75, 100, 125, 150, 200].into_iter().find(|&n| (a1 - a0 + 2.0) * 1000.0 / (n as f64) < AW - 40.0 && (zmax - zmin) * 1000.0 / (n as f64) < AH - 70.0).unwrap_or(200);
    let f = 1000.0 / n as f64;
    let ox = AX + (AW - (a1 - a0) * f) / 2.0 - a0 * f + 8.0;
    let oy = AY + (AH - (zmax - zmin) * f) / 2.0 + zmax * f;
    let (u, z) = (|v: f64| ox + v * f, |v: f64| oy - v * f);
    let mut s = String::new();
    let caixa = |s: &mut String, u0: f64, u1: f64, z0: f64, z1: f64, est: &str| { if u1 > u0 && z1 > z0 { rect(s, u(u0), z(z1), (u1 - u0) * f, (z1 - z0) * f, est); } };
    const BETAO: &str = r##"fill="#3b3b3b" stroke="#000" stroke-width="0.25""##;
    const PAR: &str = r##"fill="#c9c4ba" stroke="#000" stroke-width="0.35""##;
    const VISTO: &str = r##"fill="none" stroke="#666" stroke-width="0.18""##;

    // terreno e enchimento
    linha(&mut s, u(a0 - 1.0), z(0.0), u(a1 + 1.0), z(0.0), 0.6, "#000");
    let mut t = a0 - 1.0;
    while t < a1 + 0.9 { linha(&mut s, u(t), z(0.0), u(t - 0.12), z(-0.12), 0.18, "#555"); t += 0.18; }

    // fundações cortadas ou junto ao plano
    for q in &e.pilares {
        let (ao, trans) = if ao_longo_y { (q.y, q.x) } else { (q.x, q.y) };
        if (trans - c).abs() > (q.sapata / 2.0).max(0.6) { continue; }
        let cortada = (trans - c).abs() <= q.sapata / 2.0;
        let est = if cortada { BETAO } else { r##"fill="none" stroke="#444" stroke-width="0.25" stroke-dasharray="1.6 1""## };
        caixa(&mut s, ao - q.sapata / 2.0 - 0.05, ao + q.sapata / 2.0 + 0.05, -0.40 - q.hs - 0.05, -0.40 - q.hs, VISTO);
        caixa(&mut s, ao - q.sapata / 2.0, ao + q.sapata / 2.0, -0.40 - q.hs, -0.40, est);
        caixa(&mut s, ao - q.lado / 2.0, ao + q.lado / 2.0, -0.40, P - 0.10, VISTO);
    }

    for (k, piso) in pisos.iter().enumerate() {
        let zb = P + PISO * k as f64;
        let teto = zb + H;
        let cortadas: Vec<&Divisao> = piso.divisoes.iter().filter(|d| { let t = eixos(d, ao_longo_y).1; fechada(d) && c > t.0 && c < t.1 }).collect();
        // o que se vê: vãos nas paredes do fundo das divisões cortadas
        for d in &cortadas {
            let fundo = eixos(d, ao_longo_y).1 .1;
            let (s0, s1) = eixos(d, ao_longo_y).0;
            for v in vaos.iter().filter(|v| v.nivel == k) {
                let (pos, i0, i1, recto) = if ao_longo_y { (v.seg.0, v.seg.1, v.seg.3, (v.seg.0 - v.seg.2).abs() < 1e-6) } else { (v.seg.1, v.seg.0, v.seg.2, (v.seg.1 - v.seg.3).abs() < 1e-6) };
                if recto && (pos - fundo).abs() < 1e-6 && i0 >= s0 - 1e-6 && i1 <= s1 + 1e-6 {
                    caixa(&mut s, i0, i1, zb + v.peitoril, zb + v.topo, VISTO);
                    caixa(&mut s, i0 + 0.05, i1 - 0.05, zb + v.peitoril + if v.peitoril > 0.0 { 0.05 } else { 0.0 }, zb + v.topo - 0.05, VISTO);
                }
            }
        }
        // pavimentos e lajes
        for d in &cortadas {
            let (s0, s1) = eixos(d, ao_longo_y).0;
            if k == 0 {
                caixa(&mut s, s0, s1, 0.0, P - 0.12, r##"fill="#e8dfcf" stroke="#000" stroke-width="0.18""##);
                caixa(&mut s, s0, s1, P - 0.12, P, BETAO);
            }
            if d.tipo != "escada" || k + 1 == nn { caixa(&mut s, s0, s1, teto + 0.20 - e.h_laje, teto + 0.20, BETAO); }
        }
        // paredes cortadas, com vãos, lintéis e vigas
        let mut paredes: Vec<f64> = cortadas.iter().flat_map(|d| { let s = eixos(d, ao_longo_y).0; [s.0, s.1] }).collect();
        paredes.sort_by(f64::total_cmp);
        paredes.dedup_by(|a, b| (*a - *b).abs() < 1e-3);
        for &w in &paredes {
            let viga = e.vigas.iter().filter(|v| v.nivel == k && v.vertical != ao_longo_y).filter(|v| {
                let (a, b) = (&e.pilares[v.a], &e.pilares[v.b]);
                let (pos, i0, i1) = if ao_longo_y { (a.y, a.x.min(b.x), a.x.max(b.x)) } else { (a.x, a.y.min(b.y), a.y.max(b.y)) };
                (pos - w).abs() < 0.2 && c >= i0 - 1e-6 && c <= i1 + 1e-6
            }).map(|v| v.h).next();
            let base = teto + 0.20 - viga.unwrap_or(e.h_laje);
            let aberto = vaos.iter().filter(|v| v.nivel == k).find(|v| {
                let (pos, i0, i1, recto) = if ao_longo_y { (v.seg.1, v.seg.0, v.seg.2, (v.seg.1 - v.seg.3).abs() < 1e-6) } else { (v.seg.0, v.seg.1, v.seg.3, (v.seg.0 - v.seg.2).abs() < 1e-6) };
                recto && (pos - w).abs() < 1e-6 && c > i0 && c < i1
            });
            let (e0, e1) = (w - PAREDE / 2.0, w + PAREDE / 2.0);
            match aberto {
                Some(v) => {
                    caixa(&mut s, e0, e1, zb, zb + v.peitoril, PAR);
                    let lintel = (zb + v.topo + 0.15).min(base);
                    caixa(&mut s, e0, e1, zb + v.topo, lintel, BETAO);
                    caixa(&mut s, e0, e1, lintel, base, PAR);
                    if v.peitoril > 0.0 { for d in [-0.02, 0.02] { linha(&mut s, u(w + d), z(zb + v.peitoril), u(w + d), z(zb + v.topo), 0.18, "#1565c0"); } }
                }
                None => caixa(&mut s, e0, e1, zb, base, PAR),
            }
            if let Some(h) = viga { caixa(&mut s, w - 0.10, w + 0.10, teto + 0.20 - h, teto + 0.20, BETAO); }
            if k == 0 { caixa(&mut s, w - 0.10, w + 0.10, -0.30, P - 0.12, BETAO); }
        }
        // escada: degraus cortados a cheio, restantes em vista
        if k + 1 < nn {
            for d in piso.divisoes.iter().filter(|d| d.tipo == "escada") {
                let Ok(g) = crate::escada::dimensionar(d) else { continue };
                for (u0, u1, v0, v1, h) in g.degraus() {
                    let (a, b) = (g.xy(u0, v0), g.xy(u1, v1));
                    let (px, py) = ((a.0.min(b.0), a.0.max(b.0)), (a.1.min(b.1), a.1.max(b.1)));
                    let (ao, trans) = if ao_longo_y { (py, px) } else { (px, py) };
                    if c > trans.1 { continue; }
                    let est = if c >= trans.0 { BETAO } else { VISTO };
                    caixa(&mut s, ao.0, ao.1, zb + h - 0.18, zb + h, est);
                }
            }
        }
        for d in &cortadas {
            let (s0, s1) = eixos(d, ao_longo_y).0;
            if s1 - s0 > 1.2 && d.tipo != "escada" { texto(&mut s, u((s0 + s1) / 2.0), z(zb + 1.25), &d.nome.to_uppercase(), 2.8, "middle", true); }
        }
        // platibanda sobre as paredes exteriores sem piso por cima
        let de_cima: Vec<(f64, f64)> = pisos.get(k + 1).map_or(vec![], |q| q.divisoes.iter().filter(|d| { let t = eixos(d, ao_longo_y).1; fechada(d) && c > t.0 && c < t.1 }).map(|d| eixos(d, ao_longo_y).0).collect());
        for &w in &paredes {
            let lados = [w - 0.3, w + 0.3].map(|m| cortadas.iter().any(|d| { let s = eixos(d, ao_longo_y).0; m > s.0 && m < s.1 }));
            if lados[0] == lados[1] || de_cima.iter().any(|s| w >= s.0 - 1e-6 && w <= s.1 + 1e-6) { continue; }
            caixa(&mut s, w - PAREDE / 2.0, w + PAREDE / 2.0, teto + 0.20, teto + 0.65, PAR);
            caixa(&mut s, w - 0.11, w + 0.11, teto + 0.65, teto + 0.72, BETAO);
        }
    }

    // cotas de nível e verticais
    let dir = u(a1) + 14.0;
    let mut niveis = vec![(-prof, "base das sapatas"), (0.0, "terreno"), (P, "rés-do-chão")];
    for k in 1..nn { niveis.push((P + PISO * k as f64, "piso")); }
    niveis.push((cobertura, "cobertura"));
    niveis.push((cobertura + 0.52, "platibanda"));
    for (h, nome) in &niveis {
        linha(&mut s, u(a1) + 4.0, z(*h), dir + 3.0, z(*h), 0.18, "#000");
        let t = format!("{}{:.2} {nome}", if *h > 0.001 { "+" } else if *h < -0.001 { "-" } else { "±" }, h.abs()).replace('.', ",");
        let _ = write!(s, r##"<text x="{:.2}" y="{:.2}" font-size="2.4">▽ {t}</text>"##, dir - 8.0, z(*h) - 0.8);
    }
    let esq = u(a0) - 10.0;
    let cotas: Vec<f64> = niveis.iter().map(|n| n.0).collect();
    linha(&mut s, esq, z(cotas[0]), esq, z(cotas[cotas.len() - 1]), 0.18, "#000");
    for w in cotas.windows(2) {
        for h in w { linha(&mut s, esq - 1.0, z(*h) + 1.0, esq + 1.0, z(*h) - 1.0, 0.35, "#000"); }
        if (w[1] - w[0]) * f > 4.0 { let m = (z(w[0]) + z(w[1])) / 2.0; let _ = write!(s, r#"<text transform="translate({:.2},{m:.2}) rotate(-90)" font-size="2.5" text-anchor="middle">{}</text>"#, esq - 1.0, format!("{:.2}", w[1] - w[0]).replace('.', ",")); }
    }
    texto(&mut s, AX + AW / 2.0, AY + AH - 16.0, &format!("CORTE {nome}-{nome} ({} = {} m)", if ao_longo_y { "x" } else { "y" }, format!("{c:.2}").replace('.', ",")), 5.0, "middle", true);
    texto(&mut s, AX + AW / 2.0, AY + AH - 8.0, "Escuro: betão armado cortado. Claro: alvenaria cortada. Traço fino: em vista. Profundidade das sapatas a confirmar com o terreno.", 2.6, "middle", false);
    Pagina { codigo: "A-09".into(), titulo: format!("Corte {nome}-{nome}"), especialidade: "Arquitectura", escala: format!("1:{n}"), corpo: s }
}

pub fn folhas(p: &Projecto, e: &Estrutura) -> Vec<Pagina> {
    let (a, b) = posicoes(p);
    vec![folha(p, e, true, a, "A"), folha(p, e, false, b, "B")]
}
