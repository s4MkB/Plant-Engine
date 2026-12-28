//! Planta hidráulica: água fria e quente, esgotos, fossa, poço e pluviais.
use crate::comum::*;
use crate::Projecto;

const AZ: &str = "#1565c0"; const QU: &str = "#d32f2f"; const ES: &str = "#8d4a12"; const PL: &str = "#00897b";

/// Nos andares desenha só os ramais; contador, reservatório, fossa e poço ficam no rés-do-chão.
pub fn desenhar(p: &Projecto, loicas: &[Loica], quartos: usize) -> (String, Vec<String>) {
    let terreo = p.nivel == 0;
    let mut avisos = Vec::new();
    let t = &p.terreno;
    let lote = (-p.casa.x, -p.casa.y, t.largura - p.casa.x, t.profundidade - p.casa.y);
    let mut f = Folha::nova(lote, 75.0);
    let (x0, y0, x1, y1) = envolvente(p);
    f.rect(lote.0, lote.1, t.largura, t.profundidade, r##"fill="#f4f7f0" stroke="#555" stroke-width="2""##);
    f.fundo_casa(p);
    f.escadas(p);
    for d in &p.divisoes { f.rotulo(d.x + d.l * 0.35, d.y + d.p * 0.45, &d.nome, 13.0, "#777", "middle"); }

    // lado do colector: onde há mais louças e há espaço até à extrema
    let na_dir = loicas.iter().filter(|l| l.x > (x0 + x1) / 2.0).count() * 2 >= loicas.len();
    let s = if na_dir { 1.0 } else { -1.0 };
    let cx = if na_dir { x1 + 0.8 } else { x0 - 0.8 };
    let opos = if na_dir { x0 - 1.2 } else { x1 + 1.2 };
    let fora = if na_dir { lote.2 - cx } else { cx - lote.0 };
    if fora < 0.5 { avisos.push("Pouco espaço lateral para o colector e as caixas.".to_string()); }

    // fossa e poço no quintal
    let (moradores, per) = (2 * quartos, 125.0);
    let vol = 1000.0 + moradores as f64 * (130.0 + 97.0);
    let fundo_util = (vol / 2000.0 * 10.0).ceil() / 10.0;
    let fx = if na_dir { (cx - 0.8).min(lote.2 - 1.5) - 2.0 } else { (cx + 0.8).max(lote.0 + 1.5) };
    let fy = y1 + 2.5;
    let px = fx + 1.0;
    let py = fy + 4.0;
    // poços em fila no quintal, a 4,5 m entre eixos, do lado onde há lote
    let (np, _) = crate::instalacoes::pocos(moradores as f64);
    let sentido = if px + 4.5 * (np as f64 - 1.0) + 0.75 <= lote.2 - 1.5 { 1.0 } else { -1.0 };
    let pocos: Vec<f64> = (0..np).map(|i| px + sentido * 4.5 * i as f64).collect();
    if terreo && py + 0.75 > lote.3 - 1.5 { avisos.push(format!("Quintal curto: o poço absorvente fica a menos de 1,5 m da extrema (faltam {:.1} m).", py + 0.75 - (lote.3 - 1.5))); }
    if terreo && pocos.iter().any(|&x| x - 0.75 < lote.0 + 1.5 || x + 0.75 > lote.2 - 1.5) { avisos.push(format!("Os {np} poços absorventes não cabem em fila a 1,5 m das extremas: usar valas de infiltração.")); }

    // ramais de esgoto
    let mut caixas = vec![y1 + 1.2];
    for l in loicas {
        let (cor, w, tr) = if l.tipo == "Sn" { (ES, 5.0, "") } else { (ES, 2.0, "7 4") };
        let yr = match l.tipo { "Sn" => l.y - 0.45, "Lv" => l.y - 0.55, "Ch" => l.y - 0.45, _ => l.y };
        f.linha(&[(l.x, l.y), (l.x, yr), (cx, yr)], cor, w, tr);
        if l.tipo != "LL" { caixas.push(yr); }
    }
    caixas.sort_by(f64::total_cmp);
    caixas.dedup_by(|a, b| (*a - *b).abs() < 1.1);
    let fim = if terreo { fy + 0.5 } else { *caixas.last().unwrap() };
    let entrada = if na_dir { fx + 2.0 } else { fx };
    if terreo { f.linha(&[(cx, caixas[0]), (cx, fim), (entrada, fim)], ES, 6.0, ""); }
    else { f.linha(&[(cx, caixas[0]), (cx, fim)], ES, 6.0, ""); }
    if terreo {
    f.rect(fx, fy, 2.0, 1.0, r##"fill="#e9d5c3" stroke="#8d4a12" stroke-width="3""##);
    f.linha(&[(fx + 0.65, fy), (fx + 0.65, fy + 1.0)], ES, 2.0, "");
    let (lx, anc) = if na_dir { (fx - 0.15, "end") } else { (fx + 2.15, "start") };
    f.rotulo(lx, fy + 0.6, "Fossa séptica", 14.0, ES, anc);
    f.rotulo(lx, fy + 0.2, &format!("2,0 × 1,0 × {} m úteis", format!("{fundo_util:.1}").replace('.', ",")), 12.0, ES, anc);
    f.linha(&[(px, fy + 1.0), (px, py - 0.75)], ES, 5.0, "");
    let r = 0.75 * f.k;
    for (i, &x) in pocos.iter().enumerate() {
        if i > 0 { f.linha(&[(pocos[i - 1], py), (x, py)], ES, 4.0, ""); }
        f.circulo(x, py, r, "#efe3d6", ES);
    }
    f.rotulo(px, py - 1.1, &if np == 1 { "Poço absorvente Ø 1,5 m (provisório)".to_string() } else { format!("{np} poços absorventes Ø 1,5 m (provisórios)") }, 13.0, ES, "middle");
    } else { f.rotulo(cx + 0.4 * s, fim + 0.4, "TQ esgoto: desce ao rés-do-chão", 13.0, ES, if na_dir { "start" } else { "end" }); }
    for (i, &y) in caixas.iter().enumerate() {
        f.rect(cx - 0.25, y - 0.25, 0.5, 0.5, r##"fill="#fff" stroke="#8d4a12" stroke-width="3""##);
        f.rotulo(cx + 0.4 * s, y - 0.08, &format!("CI{}", i + 1), 13.0, ES, if na_dir { "start" } else { "end" });
    }
    if let Some(l) = loicas.iter().find(|l| l.tipo == "LL") {
        f.rect(cx - 0.25, l.y - 0.25, 0.5, 0.5, r##"fill="#ffe0b2" stroke="#8d4a12" stroke-width="3""##);
        f.rotulo(cx + 0.4 * s, l.y - 0.08, "CG", 13.0, ES, if na_dir { "start" } else { "end" });
    }

    // água fria: rua -> contador -> bomba -> reservatório -> casa
    let ry = y1 - 2.5;
    if terreo { f.linha(&[(opos, lote.1), (opos, ry)], AZ, 4.0, ""); }
    let tronco = p.divisoes.iter().find(|d| d.tipo == "corredor").map(|d| d.x + d.l * 0.4).unwrap_or((x0 + x1) / 2.0);
    let ys: Vec<f64> = loicas.iter().map(|l| l.y).collect();
    let (a, b) = ys.iter().fold((ry, ry), |m, &y| (m.0.min(y), m.1.max(y)));
    f.linha(&[(opos, ry), (tronco, ry)], AZ, 4.0, "");
    f.linha(&[(tronco, a), (tronco, b)], AZ, 4.0, "");
    for l in loicas { f.linha(&[(tronco, l.y), (l.x, l.y)], AZ, 2.0, ""); f.circulo(l.x, l.y, 5.0, AZ, AZ); }
    // água quente a partir do termoacumulador (lavatórios, chuveiros, lava-louça)
    if let Some(d) = p.divisoes.iter().rev().find(|d| d.tipo == "wc") {
        let te = (d.x + d.l * 0.6, d.y + 0.3);
        let tq = tronco + 0.18;
        for l in loicas.iter().filter(|l| matches!(l.tipo, "Lv" | "Ch" | "LL")) {
            f.linha(&[te, (tq, te.1), (tq, l.y - 0.14), (l.x, l.y - 0.14)], QU, 2.0, "9 3");
        }
        f.circulo(te.0, te.1, 11.0, "#fff", QU);
        f.rotulo(te.0, te.1 - 0.07, "TE", 11.0, QU, "middle");
    }
    let litros = ((moradores as f64 * per) / 500.0).ceil() * 500.0;
    if terreo {
    f.rect(opos - 0.5, ry - 0.5, 1.0, 1.0, r##"fill="#bbdefb" stroke="#1565c0" stroke-width="3""##);
    f.rotulo(opos, ry + 0.7, &format!("Reserv. {litros:.0} l"), 13.0, AZ, "middle");
    f.rect(opos - 0.3, ry - 1.4, 0.6, 0.5, r##"fill="#fff" stroke="#1565c0" stroke-width="2""##);
    f.rotulo(opos, ry - 1.22, "B", 13.0, AZ, "middle");
    f.circulo(opos, lote.1 + 0.5, 12.0, "#fff", AZ);
    f.rotulo(opos, lote.1 + 0.43, "C", 13.0, AZ, "middle");
    } else { f.rotulo(opos, ry + 0.3, "Sobe do rés-do-chão", 13.0, AZ, "middle"); }
    for l in loicas {
        f.rect(l.x - l.l / 2.0, l.y - l.h / 2.0, l.l, l.h, r##"fill="#fff" fill-opacity="0.75" stroke="#333" stroke-width="1.5""##);
        f.rotulo(l.x, l.y - 0.07, l.tipo, 11.0, "#333", "middle");
    }
    // pluviais
    for (x, y) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1)] { f.circulo(x, y, 9.0, PL, "#fff"); f.rotulo(x, y + 0.2, "TQ", 12.0, PL, "middle"); }

    let meio = f.w / 2.0;
    f.texto(meio, 45.0, &format!("{} · Planta hidráulica · {}", p.nome, crate::nome_piso(p.nivel)), 30.0, "#111", "middle", true);
    f.texto(meio, 75.0, "Água fria e quente, esgotos e pluviais · estudo preliminar", 16.0, "#555", "middle", false);
    let mut y = f.y(lote.1) + 30.0;
    f.texto(meio, y, "RUA", 16.0, "#111", "middle", true); y += 40.0;
    { use std::fmt::Write; let _ = write!(f.s, "<!--corte:{:.0}-->", y - 22.0); }
    for (cor, t, tr) in [(AZ, "Água fria: DN20–25; derivações DN15", ""), (QU, "Água quente (TE: termoacumulador): DN15, isolada, a 5 cm ou mais da fria", "9 3"),
        (ES, "Esgoto: sanitas e colector DN110, declive 2 %", ""), (ES, "Esgoto: lavatório e chuveiro DN40; lava-louça e máquina DN50", "7 4"), (PL, "TQ: tubos de queda pluviais, separados do esgoto", "3 5")] {
        f.s += &format!(r#"<line x1="60" y1="{a}" x2="110" y2="{a}" stroke="{cor}" stroke-width="4" stroke-dasharray="{tr}"/>"#, a = y - 5.0);
        f.texto(125.0, y, t, 15.0, "#111", "start", false); y += 25.0;
    }
    y += 10.0;
    let mut notas = vec![
        format!("{moradores} pessoas × {per:.0} l/dia. Reservatório de {litros:.0} l."),
        format!("Fossa: V = 1000 + {moradores} × (130 + 97) = {vol:.0} l (NBR 7229, limpeza de 2 em 2 anos)."),
        "Poços absorventes: número e profundidade na memória; dependem do ensaio de infiltração.".into(),
        "Confirmar: inclinação do terreno para o fundo; poços/furos a 15 m ou mais (30 m em areia).".into(),
        "Havendo rede pública de esgotos, ligar a ela em vez de fazer fossa.".into()];
    notas.extend(avisos.iter().map(|a| format!("AVISO: {a}")));
    for n in notas { f.texto(60.0, y, &n, 14.0, "#222", "start", false); y += 22.0; }
    (f.fechar(y + 30.0), avisos)
}
