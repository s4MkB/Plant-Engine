//! Folhas de pormenor da escada: cortes dos dois lanços, planta e cortes transversais,
//! vigas, sapata de arranque e mapa de ferros com formas e medidas.
use crate::comum::Folha;
use crate::escada::Escada;
use crate::escada_estrutura::{ferros, Ferro, Projecto, Viga};
use crate::estrutura::Estrutura;

/// Píxeis por metro dos cortes.
pub const K: f64 = 260.0;
const VERM: &str = "#c62828";
const AZUL: &str = "#1565c0";

fn n2(v: f64) -> String { format!("{v:.2}").replace('.', ",") }
fn n1(v: f64) -> String { format!("{v:.1}").replace('.', ",") }
fn cm(v: f64) -> String { format!("{:.0}", v * 100.0) }

fn cota_h(f: &mut Folha, a: f64, b: f64, z: f64, t: &str) {
    f.linha(&[(a, z), (b, z)], "#111", 1.2, "");
    for x in [a, b] { f.linha(&[(x, z - 0.04), (x, z + 0.04)], "#111", 1.2, ""); }
    f.rotulo((a + b) / 2.0, z - 0.09, t, 13.0, "#111", "middle");
}
fn cota_v(f: &mut Folha, x: f64, a: f64, b: f64, t: &str) {
    f.linha(&[(x, a), (x, b)], "#111", 1.2, "");
    for z in [a, b] { f.linha(&[(x - 0.04, z), (x + 0.04, z)], "#111", 1.2, ""); }
    f.rotulo(x - 0.05, (a + b) / 2.0, t, 13.0, "#111", "end");
}
fn betao(f: &mut Folha, pts: &[(f64, f64)]) {
    let d: Vec<String> = pts.iter().map(|&(a, z)| format!("{:.1},{:.1}", f.x(a), f.y(z))).collect();
    f.s += &format!(r##"<polygon points="{}" fill="#eee" stroke="#222" stroke-width="2"/>"##, d.join(" "));
}
/// Chamada com a referência do ferro, ligada ao ponto `de`.
fn chamada(f: &mut Folha, de: (f64, f64), para: (f64, f64), t: &str, cor: &str) {
    f.linha(&[de, para], cor, 0.8, "3 3");
    f.circulo(de.0, de.1, 2.5, cor, cor);
    f.rotulo(para.0, para.1, t, 14.0, cor, "start");
}
fn meio(fe: &Ferro, t: f64) -> (f64, f64) {
    let alvo = t * fe.comp();
    let mut s = 0.0;
    for w in fe.pts.windows(2) {
        let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
        if s + l >= alvo { let k = (alvo - s) / l.max(1e-9); return (w[0].0 + (w[1].0 - w[0].0) * k, w[0].1 + (w[1].1 - w[0].1) * k); }
        s += l;
    }
    *fe.pts.last().unwrap()
}
fn rotulo_ferro(p: &Projecto, fe: &Ferro) -> String {
    let s = if fe.ref_ == "E1" || fe.ref_ == "E2" || fe.ref_ == "E5" { p.principal.1 } else { p.superior.1 };
    format!("{} Ø{}//{} ({} un.)", fe.ref_, fe.fi, n2(s), fe.por_lanco)
}

fn corte_lanco(titulo: &str, p: &Projecto, segundo: bool) -> String {
    let (b, e, n, h) = (p.b, p.e, p.n, p.h);
    let cos = b / b.hypot(e);
    let dv = h / cos;
    let comp = n as f64 * b;
    let topo = (n + 1) as f64 * e;
    let fim = comp + p.patamar;
    let (xa, xb) = if segundo { (-p.patamar - 1.0, comp + 1.5) } else { (-1.0, fim + 1.3) };
    let mut f = Folha::nova((xa, -0.95, xb, topo + 0.75), K);
    let meio_f = f.w / 2.0;
    f.texto(meio_f, 40.0, &format!("{titulo} · Escada: corte pelo {} lanço", if segundo { "2.º" } else { "1.º" }), 26.0, "#111", "middle", true);
    f.texto(meio_f, 68.0, &format!("Laje de {} cm · recobrimento {} cm · medidas dos ferros pelo eixo", cm(h), cm(p.c)), 15.0, "#555", "middle", false);
    let u_k = |z: f64| (z + dv) * b / e;
    if !segundo {
        let mut pts = vec![(0.0, 0.0)];
        for i in 0..n { pts.push((i as f64 * b, (i + 1) as f64 * e)); pts.push(((i + 1) as f64 * b, (i + 1) as f64 * e)); }
        pts.extend([(comp, topo), (fim, topo), (fim, topo - h), (u_k(topo - h), topo - h), (dv * b / e, 0.0)]);
        betao(&mut f, &pts);
        // viga de patamar e sapata de arranque
        betao(&mut f, &[(fim, topo), (fim + 0.2, topo), (fim + 0.2, topo - p.vp.v.h), (fim, topo - p.vp.v.h)]);
        let (s0, s1) = (dv * b / e / 2.0 - p.sapata.b / 2.0, dv * b / e / 2.0 + p.sapata.b / 2.0);
        betao(&mut f, &[(s0, -0.25), (s1, -0.25), (s1, -0.25 - p.sapata.h), (s0, -0.25 - p.sapata.h)]);
        betao(&mut f, &[(-0.02, 0.0), (dv * b / e, 0.0), (dv * b / e, -0.25), (-0.02, -0.25)]);
        f.linha(&[(s0 + 0.05, -0.25 - p.sapata.h + 0.05), (s1 - 0.05, -0.25 - p.sapata.h + 0.05)], VERM, 2.5, "");
        for i in 0..p.sapata.long { let x = s0 + 0.07 + (p.sapata.b - 0.14) * i as f64 / (p.sapata.long - 1) as f64; f.circulo(x, -0.25 - p.sapata.h + 0.065, 3.5, VERM, VERM); }
        f.linha(&[(xa + 0.3, 0.0), (-0.02, 0.0)], "#795548", 2.0, "");
        f.rotulo(xa + 0.3, 0.05, "pavimento ±0,00", 12.0, "#795548", "start");
        f.rotulo(s1 + 0.08, -0.40, &format!("SE: sapata {}×{} cm", cm(p.sapata.b), cm(p.sapata.h)), 13.0, "#111", "start");
        f.rotulo(fim + 0.3, topo - 0.2, &format!("VP {}×{}", 20, cm(p.vp.v.h)), 13.0, "#111", "start");
        cota_h(&mut f, 0.0, comp, -0.68, &format!("{n} cobertores × {} = {} m", n2(b), n2(comp)));
        cota_h(&mut f, comp, fim, -0.68, &format!("patamar {}", n2(p.patamar)));
        cota_h(&mut f, 0.0, fim, -0.90, &format!("vão de cálculo {} m", n2(p.laje.vao)));
        cota_v(&mut f, -0.6, 0.0, topo, &format!("{} × {} = {}", n + 1, n2(e * 100.0), n2(topo)));
    } else {
        let mut pts = vec![(-p.patamar, 0.0), (0.0, 0.0)];
        for i in 0..n { pts.push((i as f64 * b, (i + 1) as f64 * e)); pts.push(((i + 1) as f64 * b, (i + 1) as f64 * e)); }
        pts.extend([(comp, topo), (comp + 0.2, topo), (comp + 0.2, topo - p.vc.v.h), (comp, topo - p.vc.v.h)]);
        pts.push((comp, comp * e / b - dv));
        pts.extend([(u_k(-h), -h), (-p.patamar, -h)]);
        betao(&mut f, &pts);
        betao(&mut f, &[(-p.patamar - 0.2, 0.0), (-p.patamar, 0.0), (-p.patamar, -p.vp.v.h), (-p.patamar - 0.2, -p.vp.v.h)]);
        betao(&mut f, &[(comp + 0.2, topo), (comp + 1.1, topo), (comp + 1.1, topo - 0.12), (comp + 0.2, topo - 0.12)]);
        f.rotulo(comp + 0.3, topo + 0.05, "piso de chegada", 12.0, "#555", "start");
        f.rotulo(comp + 0.3, topo - 0.30, &format!("VC {}×{}", 20, cm(p.vc.v.h)), 13.0, "#111", "start");
        f.rotulo(-p.patamar - 0.2, -p.vp.v.h - 0.08, &format!("VP 20×{}", cm(p.vp.v.h)), 13.0, "#111", "start");
        cota_h(&mut f, -p.patamar, 0.0, -0.68, &format!("patamar {}", n2(p.patamar)));
        cota_h(&mut f, 0.0, comp, -0.68, &format!("{n} × {} = {}", n2(b), n2(comp)));
        cota_v(&mut f, -p.patamar - 0.55, 0.0, topo, &format!("{} × {} = {}", n + 1, n2(e * 100.0), n2(topo)));
    }
    let lista = if segundo { &p.lanco2 } else { &p.lanco1 };
    for fe in lista.iter() { f.linha(&fe.pts, if fe.ref_ <= "E2" || fe.ref_ == "E5" { VERM } else { AZUL }, 3.0, ""); }
    // distribuição (pontos) e varão de canto em cada degrau
    let cc = p.c + p.principal.0 as f64 / 1000.0 + 0.004;
    let passo = p.distrib.1 * cos;
    let mut u = dv * b / e + 0.08;
    while u < comp { f.circulo(u, u * e / b - dv + cc / cos, 3.0, VERM, VERM); u += passo; }
    let (pa, pb, zl) = if segundo { (-p.patamar + 0.1, -0.05, -h) } else { (comp + 0.1, fim - 0.05, topo - h) };
    let mut u = pa;
    while u < pb { f.circulo(u, zl + cc, 3.0, VERM, VERM); u += p.distrib.1; }
    for i in 0..n { f.circulo(i as f64 * b + p.c, (i + 1) as f64 * e - p.c, 3.0, AZUL, AZUL); }
    // chamadas
    for (k, fe) in lista.iter().enumerate() {
        let de = meio(fe, match fe.ref_ { "E1" => 0.55, "E2" => 0.15, "E5" => 0.6, "E3" => 0.8, "E4" => 0.2, "E6" => 0.75, _ => 0.2 });
        let para = if segundo {
            [(comp * 0.55, comp * 0.55 * e / b - dv - 0.25), (-p.patamar + 0.1, topo * 0.55), (comp * 0.15, topo + 0.3)][k]
        } else {
            [(comp * 0.55, comp * 0.55 * e / b - dv - 0.25), (fim - 0.3, topo - 0.65), (-0.45, e * 5.0), (fim - 0.9, topo + 0.3)][k]
        };
        chamada(&mut f, de, para, &rotulo_ferro(p, fe), if fe.ref_ <= "E2" || fe.ref_ == "E5" { VERM } else { AZUL });
    }
    let d0 = if segundo { -p.patamar + 0.3 } else { comp + 0.45 };
    chamada(&mut f, (d0, zl + cc), (d0 - if segundo { 0.0 } else { 0.1 }, zl - 0.22), &format!("E8 Ø{}//{}", p.distrib.0, n2(p.distrib.1)), VERM);
    chamada(&mut f, (2.0 * b + p.c, 3.0 * e - p.c), (b * 0.4, 3.0 * e + 0.62), "E9 1Ø6 por degrau", AZUL);
    let y = f.y(-1.08) + 14.0;
    f.texto(40.0, y, &if segundo { format!("E5 é contínuo na quebra de baixo (o esforço aperta-o contra o betão). Na chegada entra na viga e dobra para o piso, com {} m de amarração.", n2(amarracao_de(p))) }
        else { format!("Na quebra de cima os ferros E1 e E2 cruzam-se (nunca dobrar um só ferro pela face de baixo). Amarração {} m.", n2(amarracao_de(p))) }, 14.0, "#111", "start", false);
    f.fechar(y + 20.0)
}
fn amarracao_de(p: &Projecto) -> f64 { p.lanco1[0].pts[3].0 - p.lanco1[0].pts[2].0 }

fn seccao_viga(f: &mut Folha, x: f64, z: f64, nome: &str, v: &Viga, c: f64) {
    let h = v.v.h;
    betao(f, &[(x, z), (x + 0.2, z), (x + 0.2, z - h), (x, z - h)]);
    f.rect(x + c, z - h + c, 0.2 - 2.0 * c, h - 2.0 * c, r##"fill="none" stroke="#1565c0" stroke-width="2""##);
    for i in 0..v.inf.0 { let px = x + c + 0.012 + (0.2 - 2.0 * c - 0.024) * i as f64 / (v.inf.0 - 1) as f64; f.circulo(px, z - h + c + 0.012, 4.0, VERM, VERM); }
    for px in [x + c + 0.012, x + 0.2 - c - 0.012] { f.circulo(px, z - c - 0.012, 4.0, VERM, VERM); }
    let k = if nome == "VP" { ("VP1", "VP2", "VP3") } else { ("VC1", "VC2", "VC3") };
    f.rotulo(x + 0.1, z + 0.07, &format!("{nome} 20×{}", cm(h)), 15.0, "#111", "middle");
    f.rotulo(x + 0.26, z - 0.07, &format!("{}: 2Ø10", k.1), 13.0, "#111", "start");
    f.rotulo(x + 0.26, z - h / 2.0, &format!("{}: Ø6//{}", k.2, n2(v.estribos)), 13.0, "#111", "start");
    f.rotulo(x + 0.26, z - h + 0.04, &format!("{}: {}Ø{}", k.0, v.inf.0, v.inf.1), 13.0, "#111", "start");
}

fn planta(titulo: &str, p: &Projecto, g: &Escada) -> String {
    let comp = p.n as f64 * p.b;
    let total = if g.ao_longo_y { g.p } else { g.l };
    let lt = if g.ao_longo_y { g.l } else { g.p };
    let ini = total - p.patamar - comp;
    let mut f = Folha::nova((-0.9, -2.45, total + 0.6, lt + 0.55), 230.0);
    let m = f.w / 2.0;
    f.texto(m, 40.0, &format!("{titulo} · Escada: planta de armaduras, cortes e vigas"), 26.0, "#111", "middle", true);
    f.rect(0.0, 0.0, total, lt, r##"fill="none" stroke="#222" stroke-width="3""##);
    // 1.º lanço em baixo, 2.º em cima; patamar à direita
    for (v0, sobe) in [(0.0, true), (lt - p.largura, false)] {
        for i in 0..=p.n { let u = ini + i as f64 * p.b; f.linha(&[(u, v0), (u, v0 + p.largura)], "#777", 1.2, ""); }
        let mut v = v0 + p.c;
        while v <= v0 + p.largura - p.c + 1e-6 { f.linha(&[(ini - 0.1, v), (total + 0.12, v)], VERM, 1.3, ""); v += p.principal.1; }
        let mut u = ini + 0.1;
        while u < ini + comp { f.linha(&[(u, v0 + p.c), (u, v0 + p.largura - p.c)], AZUL, 0.9, "5 3"); u += p.distrib.1; }
        f.rect(ini + comp / 2.0 - 0.45, v0 + p.largura / 2.0 - 0.04, 0.9, 0.14, r##"fill="#fff""##);
        f.rotulo(ini + comp / 2.0, v0 + p.largura / 2.0, if sobe { "1.º lanço · sobe →" } else { "2.º lanço · ← sobe" }, 16.0, "#111", "middle");
    }
    betao(&mut f, &[(total, -0.1), (total + 0.2, -0.1), (total + 0.2, lt + 0.1), (total, lt + 0.1)]);
    betao(&mut f, &[(ini - 0.2, -0.1), (ini, -0.1), (ini, lt + 0.1), (ini - 0.2, lt + 0.1)]);
    for x in [total] { for y in [-0.1, lt + 0.1] { f.rect(x - 0.025, y - 0.12, 0.25, 0.25, r##"fill="#444""##); } }
    f.rotulo(total + 0.27, lt / 2.0, "VP", 16.0, "#111", "start");
    f.rotulo(ini - 0.26, lt / 2.0, "VC / SE", 16.0, "#111", "end");
    cota_h(&mut f, ini, ini + comp, -0.3, &n2(comp));
    cota_h(&mut f, ini + comp, total, -0.3, &n2(p.patamar));
    cota_h(&mut f, 0.0, ini, -0.3, &n2(ini));
    cota_v(&mut f, -0.3, 0.0, p.largura, &n2(p.largura));
    cota_v(&mut f, -0.3, lt - p.largura, lt, &n2(p.largura));
    f.rotulo(total / 2.0, lt + 0.3, &format!("Principal Ø{}//{} (vermelho) · distribuição E8 Ø{}//{} (azul)", p.principal.0, n2(p.principal.1), p.distrib.0, n2(p.distrib.1)), 14.0, "#111", "middle");
    // corte transversal de um lanço
    let (cx, cz) = (0.0, -1.0);
    betao(&mut f, &[(cx, cz), (cx + p.largura, cz), (cx + p.largura, cz - p.h), (cx, cz - p.h)]);
    f.linha(&[(cx + p.c, cz - p.h + p.c + p.principal.0 as f64 / 1000.0 + 0.004), (cx + p.largura - p.c, cz - p.h + p.c + p.principal.0 as f64 / 1000.0 + 0.004)], AZUL, 2.5, "");
    let mut v = p.c;
    while v <= p.largura - p.c + 1e-6 { f.circulo(cx + v, cz - p.h + p.c + 0.005, 4.0, VERM, VERM); f.circulo(cx + v, cz - p.c - 0.005, 3.0, AZUL, AZUL); v += p.principal.1; }
    f.rotulo(cx + p.largura / 2.0, cz + 0.08, "Corte A-A (transversal ao lanço)", 15.0, "#111", "middle");
    cota_h(&mut f, cx, cx + p.largura, cz - p.h - 0.12, &n2(p.largura));
    cota_v(&mut f, cx - 0.08, cz - p.h, cz, &cm(p.h));
    seccao_viga(&mut f, p.largura + 0.45, -0.95, "VP", &p.vp, p.c);
    seccao_viga(&mut f, p.largura + 1.55, -0.95, "VC", &p.vc, p.c);
    // alçado da viga de patamar com estribos
    let z = -1.75;
    let l = p.vao_vigas;
    betao(&mut f, &[(0.0, z), (l, z), (l, z - p.vp.v.h), (0.0, z - p.vp.v.h)]);
    for x in [-0.2, l] { betao(&mut f, &[(x, z + 0.15), (x + 0.2, z + 0.15), (x + 0.2, z - p.vp.v.h - 0.2), (x, z - p.vp.v.h - 0.2)]); }
    let mut x = 0.05;
    while x < l - 0.03 { f.linha(&[(x, z - p.c), (x, z - p.vp.v.h + p.c)], AZUL, 1.2, ""); x += p.vp.estribos; }
    for y in [z - p.c - 0.01, z - p.vp.v.h + p.c + 0.01] { f.linha(&[(-0.15, y), (l + 0.15, y)], VERM, 2.5, ""); }
    f.rotulo(l / 2.0, z + 0.2, &format!("Alçado da viga de patamar (VC igual na armação) · estribos Ø6//{}", n2(p.vp.estribos)), 15.0, "#111", "middle");
    cota_h(&mut f, 0.0, l, z - p.vp.v.h - 0.28, &format!("vão {} m entre pilares", n2(l)));
    let y = f.y(-2.45) + 10.0;
    f.texto(40.0, y, "Os pilares das extremidades da VP recebem carga a meia altura do piso: cintar esses pilares em toda a altura com metade do afastamento das cintas.", 14.0, "#111", "start", false);
    f.fechar(y + 30.0)
}

fn mapa(titulo: &str, p: &Projecto) -> String {
    let linhas = ferros(p);
    let formas: Vec<&Ferro> = p.lanco1.iter().chain(&p.lanco2).collect();
    let mut s = String::new();
    let mut txt = |x: f64, y: f64, t: &str, tam: f64, forte: bool| s += &format!(r##"<text x="{x:.0}" y="{y:.0}" font-size="{tam}" font-weight="{}" fill="#111">{t}</text>"##, if forte { "bold" } else { "normal" });
    txt(40.0, 45.0, &format!("{titulo} · Escada: mapa de ferros e formas de dobragem"), 24.0, true);
    let cols = [40.0, 100.0, 540.0, 600.0, 670.0, 780.0, 880.0];
    let mut y = 90.0;
    for (x, t) in cols.iter().zip(["Ref.", "Função", "Ø", "N.º", "Comp. m", "Total m", "Peso kg"]) { txt(*x, y, t, 14.0, true); }
    let mut pesos: Vec<(u32, f64)> = Vec::new();
    for &(r, fun, fi, n, c) in &linhas {
        y += 22.0;
        let kg = (fi * fi) as f64 / 162.0 * n as f64 * c;
        match pesos.iter_mut().find(|x| x.0 == fi) { Some(x) => x.1 += kg, None => pesos.push((fi, kg)) }
        for (x, t) in cols.iter().zip([r.to_string(), fun.to_string(), fi.to_string(), n.to_string(), n2(c), n1(n as f64 * c), n1(kg)]) { txt(*x, y, &t, 13.0, false); }
    }
    pesos.sort_by_key(|x| x.0);
    y += 28.0;
    let total: f64 = pesos.iter().map(|x| x.1).sum();
    txt(40.0, y, &format!("Por diâmetro: {}.", pesos.iter().map(|x| format!("Ø{} = {} kg", x.0, n1(x.1))).collect::<Vec<_>>().join(" · ")), 14.0, true);
    y += 22.0;
    txt(40.0, y, &format!("Total {} kg; com 10 % de desperdício {} kg.", n1(total), n1(total * 1.1)), 14.0, true);
    // formas: cada ferro redesenhado sozinho, com o comprimento de cada troço
    y += 40.0;
    txt(40.0, y, "Formas de dobragem (medidas em metros, pelo eixo do varão)", 17.0, true);
    y += 20.0;
    let mut desenhos = String::new();
    for (i, fe) in formas.iter().enumerate() {
        let (ox, oy) = (40.0 + (i % 2) as f64 * 460.0, y + (i / 2) as f64 * 190.0);
        let (x0, x1) = fe.pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.0), a.1.max(p.0)));
        let (z0, z1) = fe.pts.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.1), a.1.max(p.1)));
        let k = (340.0 / (x1 - x0).max(0.1)).min(100.0 / (z1 - z0).max(0.1));
        let pt = |p: (f64, f64)| (ox + 40.0 + (p.0 - x0) * k, oy + 150.0 - (p.1 - z0) * k);
        let d: Vec<String> = fe.pts.iter().map(|&q| { let a = pt(q); format!("{:.1},{:.1}", a.0, a.1) }).collect();
        desenhos += &format!(r##"<polyline points="{}" fill="none" stroke="#c62828" stroke-width="3" stroke-linejoin="round"/>"##, d.join(" "));
        for w in fe.pts.windows(2) {
            let l = (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1);
            if l < 0.03 { continue; }
            let (a, b) = (pt(w[0]), pt(w[1]));
            desenhos += &format!(r##"<text x="{:.0}" y="{:.0}" font-size="12" fill="#111" text-anchor="middle">{}</text>"##, (a.0 + b.0) / 2.0 + if (a.0 - b.0).abs() < 8.0 { 18.0 } else { 0.0 }, (a.1 + b.1) / 2.0 - 6.0, n2(l));
        }
        desenhos += &format!(r##"<text x="{ox:.0}" y="{:.0}" font-size="14" font-weight="bold" fill="#111">{} · Ø{} · total {} m</text>"##, oy + 20.0, fe.ref_, fe.fi, n2(fe.comp()));
    }
    s += &desenhos;
    let alt = y + formas.len().div_ceil(2) as f64 * 190.0 + 20.0;
    format!(r##"<svg xmlns="http://www.w3.org/2000/svg" width="1000" height="{alt:.0}" font-family="DejaVu Sans, sans-serif"><rect width="100%" height="100%" fill="#fff"/>{s}</svg>"##)
}

/// Lista de (nome, SVG) das folhas; vazia se não houver escada.
pub fn desenhar(titulo: &str, e: &Estrutura, g: &Escada) -> Vec<(&'static str, String)> {
    let Some(p) = e.escada.as_ref() else { return Vec::new() };
    vec![("Escada 1 corte do primeiro lanco", corte_lanco(titulo, p, false)), ("Escada 2 corte do segundo lanco", corte_lanco(titulo, p, true)),
        ("Escada 3 planta e vigas", planta(titulo, p, g)), ("Escada 4 mapa de ferros", mapa(titulo, p))]
}
