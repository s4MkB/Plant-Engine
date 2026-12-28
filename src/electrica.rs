//! Planta eléctrica gerada a partir do projecto.
use crate::comum::*;
use crate::{segmento, Divisao, Projecto};
use std::fmt::Write;

#[derive(Clone)]
pub struct Circuito { pub id: String, pub serve: String, pub pontos: usize, pub mm2: f64, pub disj: u32,
    /// potência considerada (W), comprimento até ao ponto mais afastado (m) e se é alimentação dedicada
    pub w: f64, pub compr: f64, pub dedicado: bool, pub luz: bool, pub ib: f64, pub iz: f64, pub du: f64 }

/// Iz (A) de cobre/PVC em conduta, método B1, 2 condutores carregados, 30 °C (RTIEBT quadro 52-C1).
pub const IZ2: [(f64, f64); 7] = [(1.5, 17.5), (2.5, 24.0), (4.0, 32.0), (6.0, 41.0), (10.0, 57.0), (16.0, 76.0), (25.0, 101.0)];
/// O mesmo com 3 condutores carregados (quadro 52-C3).
pub const IZ3: [(f64, f64); 7] = [(1.5, 15.5), (2.5, 21.0), (4.0, 28.0), (6.0, 36.0), (10.0, 50.0), (16.0, 68.0), (25.0, 89.0)];
pub const DISJUNTORES: [u32; 9] = [10, 16, 20, 25, 32, 40, 50, 63, 80];
/// Factores de correcção: 40 °C (quadro 52-D1) e dois circuitos na mesma conduta (quadro 52-E1).
pub const F_TEMP: f64 = 0.87;
pub const F_GRUPO: f64 = 0.80;

/// Queda de tensão (V) monofásica: 2·I·R·L com R = 23,7/S Ω/km.
pub fn queda(i: f64, l: f64, s: f64) -> f64 { 2.0 * i * 23.7 / s * l / 1000.0 }

/// Escolhe disjuntor, secção e verifica Ib ≤ In ≤ Iz e a queda de tensão. `du_entrada` em %.
pub fn dimensionar(c: &mut Circuito, du_entrada: f64) -> bool {
    c.ib = c.w / 230.0 / if c.serve.starts_with("AC") { 0.8 } else { 1.0 };
    c.disj = DISJUNTORES.into_iter().find(|&d| d >= c.disj && d as f64 >= c.ib).unwrap_or(80);
    let limite = if c.luz { 3.0 } else { 5.0 };
    for (s, iz) in IZ2 {
        if s < c.mm2 { continue; }
        let iz = iz * F_TEMP * F_GRUPO;
        let du = queda(if c.luz || c.dedicado { c.ib } else { c.disj as f64 }, c.compr, s) / 230.0 * 100.0;
        if c.disj as f64 <= iz && du + du_entrada <= limite { c.mm2 = s; c.iz = iz; c.du = du; return true; }
    }
    false
}

/// Impedâncias admitidas no ponto de ligação (Ω): o distribuidor não as publica, confirmar na EDM.
/// Máxima corrente 6 kA (poder de corte) e mínima 1 kA (disparo no extremo).
pub const Z_FONTE_MAX_ICC: f64 = 230.0 / 6000.0;
pub const Z_FONTE_MIN_ICC: f64 = 0.95 * 230.0 / 1000.0;
/// Corrente de curto-circuito mínima (A) no extremo: fonte, alimentação (s0, l0) e circuito (s, l), a quente.
pub fn icc_min(s0: f64, l0: f64, s: f64, l: f64) -> f64 { 0.95 * 230.0 / (Z_FONTE_MIN_ICC + 2.0 * 23.7 / 1000.0 * (l0 / s0 + l / s)) }
/// Curva do disjuntor que dispara instantaneamente com essa corrente (C: 10·In; B: 5·In).
pub fn curva(icc: f64, disj: u32) -> Option<&'static str> { if icc >= 10.0 * disj as f64 { Some("C") } else if icc >= 5.0 * disj as f64 { Some("B") } else { None } }
/// Pontos mínimos de tomada pelo perímetro (NBR 5410, 9.5.2.2.1).
pub fn tomadas_minimas(tipo: &str, l: f64, p: f64) -> usize {
    let per = 2.0 * (l + p);
    match tipo { "cozinha" | "lavandaria" => (per / 3.5).ceil() as usize, "sala" | "quarto" | "suite" | "escritorio" => (per / 5.0).ceil() as usize,
        "wc" | "varanda" => 1, "escada" => 0, _ => if l * p <= 6.0 { 1 } else { (per / 5.0).ceil() as usize } }
}

pub fn mm2_txt(s: f64) -> String { if s.fract() > 0.0 { format!("{s:.1}").replace('.', ",") } else { format!("{s:.0}") } }

fn simbolo(f: &mut Folha, x: f64, y: f64, c: &str, cor: &str, letra: &str) {
    f.circulo(x, y, 10.0, cor, "#fff");
    let (a, b) = (f.x(x), f.y(y));
    f.texto(a, b + 4.0, letra, 11.0, "#fff", "middle", true);
    f.texto(a, b + 23.0, c, 12.0, cor, "middle", true);
}
fn luz(f: &mut Folha, x: f64, y: f64, c: &str) {
    f.circulo(x, y, 13.0, "#fff5b8", "#111");
    let d = 9.0 / f.k;
    f.linha(&[(x - d, y - d), (x + d, y + d)], "#111", 1.5, "");
    f.linha(&[(x - d, y + d), (x + d, y - d)], "#111", 1.5, "");
    let (a, b) = (f.x(x), f.y(y));
    f.texto(a, b + 29.0, c, 13.0, "#8a6d00", "middle", true);
}
fn interruptor(f: &mut Folha, x: f64, y: f64, n: &str, alvos: &[(f64, f64)]) {
    let (cx, cy) = (f.x(x), f.y(y));
    for &(ax, ay) in alvos {
        let (ax, ay) = (f.x(ax), f.y(ay));
        let _ = write!(f.s, r##"<path d="M{cx:.0},{cy:.0} Q{:.0},{:.0} {ax:.0},{ay:.0}" fill="none" stroke="#1565c0" stroke-width="1.3" stroke-dasharray="6 4"/>"##, (cx + ax) / 2.0 + 18.0, (cy + ay) / 2.0 - 18.0);
    }
    let _ = write!(f.s, r##"<rect x="{:.0}" y="{:.0}" width="20" height="20" rx="3" fill="#1565c0"/>"##, cx - 10.0, cy - 10.0);
    f.texto(cx, cy + 5.0, n, 12.0, "#fff", "middle", true);
}

/// `n` pontos espaçados no perímetro, longe das portas.
fn no_perimetro(d: &Divisao, n: usize, portas: &[(f64, f64, f64, f64)]) -> Vec<(f64, f64)> {
    let mut c = Vec::new();
    let passo = 0.1;
    let lados = [("frente", d.l), ("dir", d.p), ("fundo", d.l), ("esq", d.p)];
    for (i, (lado, comp)) in lados.into_iter().enumerate() {
        let mut u = 0.85;
        while u < comp - 0.85 {
            let u2 = if i >= 2 { comp - u } else { u };
            let q = na_parede(d, lado, u2, 0.14);
            if !perto_de_porta(portas, q.0, q.1, if lado == "frente" && d.tipo == "sala" { 1.15 } else { 0.55 }) { c.push(q); }
            u += passo;
        }
    }
    (0..n).filter_map(|i| c.get((2 * i + 1) * c.len() / (2 * n)).copied()).collect()
}

fn luzes(d: &Divisao) -> Vec<(f64, f64)> {
    let (cx, cy) = (d.x + d.l / 2.0, d.y + d.p / 2.0);
    if d.tipo == "corredor" || d.tipo == "escada" { return if d.p >= d.l { vec![(cx, d.y + d.p * 0.25), (cx, d.y + d.p * 0.75)] } else { vec![(d.x + d.l * 0.25, cy), (d.x + d.l * 0.75, cy)] }; }
    if d.l * d.p > 18.0 { if d.l >= d.p { vec![(d.x + d.l * 0.28, cy), (d.x + d.l * 0.72, cy)] } else { vec![(cx, d.y + d.p * 0.28), (cx, d.y + d.p * 0.72)] } }
    else { vec![(cx, cy)] }
}

pub fn desenhar(p: &Projecto, loicas: &[Loica]) -> (String, Vec<Circuito>) {
    let (x0, y0, x1, y1) = envolvente(p);
    let ymin = p.divisoes.iter().fold(y0, |a, d| a.min(d.y));
    let mut f = Folha::nova((x0 - 0.6, ymin - 0.4, x1 + 0.9, y1), 100.0);
    let portas = portas(p);
    f.fundo_casa(p);
    f.escadas(p);
    for (v, cor, w) in p.janelas.iter().map(|j| (segmento(div(p, &j.de), &j.lado, j.pos, j.largura), "#7fb2dd", 3.0))
        .chain(p.portas.iter().map(|q| (segmento(div(p, &q.de), &q.lado, q.pos, q.largura), "#c9a27e", 2.0))) {
        if let Some(s) = v { let t = [(s.0, s.1), (s.2, s.3)]; f.linha(&t, "#fff", 9.0, ""); f.linha(&t, cor, w, ""); }
    }
    for d in &p.divisoes { f.rotulo(d.x + d.l / 2.0, d.y + d.p * 0.68, &d.nome.to_uppercase(), if d.tipo == "corredor" { 10.0 } else { 14.0 }, "#666", "middle"); }

    // agrupamento dos circuitos de luz e tomadas
    let mut circ: Vec<Circuito> = Vec::new();
    let mut novo = |serve: &str, mm2: &str, disj: &str| { let id = String::new();
        let luz = serve.starts_with("Luz"); let dedicado = serve.starts_with("AC") || ["Fogão", "Máquina", "Termo"].iter().any(|t| serve.starts_with(t));
        circ.push(Circuito { id, serve: serve.into(), pontos: 0, mm2: mm2.replace(',', ".").parse().unwrap(), disj: disj.trim_end_matches(" A").parse().unwrap(), w: 0.0, compr: 0.0, dedicado, luz, ib: 0.0, iz: 0.0, du: 0.0 }); circ.len() - 1 };
    let luz_dia = novo("Luz: sala, cozinha, varanda, exterior", "1,5", "10 A");
    let luz_noite = novo("Luz: quartos, WC, corredor", "1,5", "10 A");
    let t_sala = novo("Tomadas: sala e varanda", "2,5", "16 A");
    let quartos: Vec<&Divisao> = p.divisoes.iter().filter(|d| d.tipo == "quarto").collect();
    let t_quartos: Vec<usize> = quartos.chunks(2).map(|g| novo(&format!("Tomadas: {}", g.iter().map(|d| d.nome.as_str()).collect::<Vec<_>>().join(" e ")), "2,5", "16 A")).collect();
    let t_resto = novo("Tomadas: WC e corredor", "2,5", "16 A");
    let t_coz = novo("Tomadas: cozinha", "2,5", "16 A");
    let fogao = novo("Fogão eléctrico", "4", "25 A");
    let maquina = novo("Máquina de lavar roupa", "2,5", "16 A");
    let termo = novo("Termoacumulador", "2,5", "16 A");
    let climas: Vec<usize> = p.divisoes.iter().filter(|d| d.tipo == "sala" || d.tipo == "quarto").map(|d| novo(&format!("AC: {}", d.nome), "2,5", "16 A")).collect();
    // quadro junto à porta de entrada; serve de origem aos comprimentos
    let quadro = p.portas.iter().find(|q| q.para == "fora" && q.lado == "frente").map(|q| (div(p, &q.de), q.pos + q.largura + 0.55));
    let origem = quadro.map(|(d, u)| na_parede(d, "frente", u, 0.06)).unwrap_or(((x0 + x1) / 2.0, y0));
    let mut actual: Vec<usize> = (0..circ.len()).collect();
    // cada circuito leva no máximo 8 pontos (RTIEBT 801.5): ao nono abre-se outro igual
    let mut usar = |circ: &mut Vec<Circuito>, c: usize, x: f64, y: f64, w: f64| -> String {
        if circ[actual[c]].pontos >= 8 {
            let mut novo = circ[actual[c]].clone();
            novo.id = String::new(); novo.pontos = 0; novo.w = 0.0; novo.compr = 0.0;
            circ.push(novo); actual[c] = circ.len() - 1;
        }
        let usados = circ.iter().filter(|c| !c.id.is_empty()).count();
        let q = &mut circ[actual[c]];
        if q.id.is_empty() { q.id = format!("C{}", usados + 1); }
        q.pontos += 1; q.w += w;
        q.compr = q.compr.max((x - origem.0).abs() + (y - origem.1).abs() + 2.5);
        q.id.clone()
    };

    // interruptores e luzes
    for d in &p.divisoes {
        let c = if matches!(d.tipo.as_str(), "sala" | "cozinha" | "varanda") { luz_dia } else { luz_noite };
        let ls = luzes(d);
        let entrada = p.portas.iter().find(|q| q.para == d.id).or_else(|| p.portas.iter().find(|q| q.de == d.id));
        if d.tipo == "corredor" || d.tipo == "escada" {
            for q in [ (d.x + 0.16, d.y + 0.25), (d.x + 0.16, d.y + d.p - 0.25) ] { interruptor(&mut f, q.0, q.1, "SE", &ls); }
        } else if let Some(s) = entrada.and_then(|q| segmento(div(p, &q.de), &q.lado, q.pos, q.largura)) {
            let horiz = (s.1 - s.3).abs() < 1e-6;
            let prende = |x: f64, y: f64| (x.clamp(d.x + 0.16, d.x + d.l - 0.16), y.clamp(d.y + 0.16, d.y + d.p - 0.16));
            let mut q = if horiz { prende(s.2 + 0.22, s.1) } else { prende(s.0, s.3 + 0.22) };
            if perto_de_porta(&portas, q.0, q.1, 0.12) { q = if horiz { prende(s.0 - 0.22, s.1) } else { prende(s.0, s.1 - 0.22) }; }
            interruptor(&mut f, q.0, q.1, if ls.len() > 1 { "S2" } else { "S" }, &ls);
        }
        // iluminação: 100 VA até 6 m² e mais 60 VA por cada 4 m² completos (NBR 5410)
        let area = d.l * d.p;
        let va = 100.0 + if area > 6.0 { 60.0 * ((area - 6.0) / 4.0).floor() } else { 0.0 };
        let cada = va / ls.len().max(1) as f64;
        for q in ls { let id = usar(&mut circ, c, q.0, q.1, cada); luz(&mut f, q.0, q.1, &id); }
    }
    // luz exterior nas portas de serviço
    for q in p.portas.iter().filter(|q| q.para == "fora" && q.lado != "frente") {
        let d = div(p, &q.de);
        let u = na_parede(d, &q.lado, q.pos + q.largura / 2.0, -0.35);
        let id = usar(&mut circ, luz_dia, u.0, u.1, 100.0); luz(&mut f, u.0, u.1, &id);
    }
    // tomadas
    for d in &p.divisoes {
        let (c, q) = match d.tipo.as_str() { "sala" => (t_sala, 5), "varanda" => (t_sala, 1), "quarto" => (t_quartos[quartos.iter().position(|q| q.id == d.id).unwrap_or(0) / 2], 4), "wc" => (t_resto, 1), "corredor" => (t_resto, 1), "cozinha" => (t_coz, 6), "escada" => (t_resto, 0), _ => (t_resto, 2) };
        let pts = if d.tipo == "wc" {
            // junto ao lavatório, longe do chuveiro
            loicas.iter().filter(|l| l.div == d.id && l.tipo == "Lv").map(|l| (l.x, d.y + 0.14)).collect()
        } else { no_perimetro(d, q.max(tomadas_minimas(&d.tipo, d.l, d.p)), &portas) };
        // tomadas: cozinha 600 VA nas três primeiras, restantes 100 VA (NBR 5410)
        for (i, (x, y)) in pts.into_iter().enumerate() { let va = if d.tipo == "cozinha" && i < 3 || d.tipo == "wc" { 600.0 } else { 100.0 }; let id = usar(&mut circ, c, x, y, va); simbolo(&mut f, x, y, &id, "#c62828", "T"); }
    }
    // alimentações dedicadas
    if let Some(d) = p.divisoes.iter().find(|d| d.tipo == "cozinha") {
        let q = na_parede(d, "fundo", d.l - 0.7, 0.14);
        let id = usar(&mut circ, fogao, q.0, q.1, 5000.0); simbolo(&mut f, q.0, q.1, &id, "#6a1b9a", "D");
    }
    if let Some(l) = loicas.iter().find(|l| l.tipo == "MR") { let id = usar(&mut circ, maquina, l.x, l.y, 2200.0); simbolo(&mut f, l.x, l.y, &id, "#6a1b9a", "D"); }
    if let Some(d) = p.divisoes.iter().rev().find(|d| d.tipo == "wc") {
        let q = (d.x + d.l * 0.6, d.y + 0.14);
        let id = usar(&mut circ, termo, q.0, q.1, 2000.0); simbolo(&mut f, q.0, q.1, &id, "#6a1b9a", "D");
    }
    for (d, &c) in p.divisoes.iter().filter(|d| d.tipo == "sala" || d.tipo == "quarto").zip(&climas) {
        let lado = ["fundo", "esq", "dir", "frente"].into_iter().find(|l| !livres(p, d, l).is_empty()).unwrap_or("fundo");
        let comp = if lado == "esq" || lado == "dir" { d.p } else { d.l };
        let q = na_parede(d, lado, comp - 0.55, 0.14);
        let q = if perto_de_porta(&portas, q.0, q.1, 0.3) { na_parede(d, lado, 0.55, 0.14) } else { q };
        let id = usar(&mut circ, c, q.0, q.1, 1200.0); simbolo(&mut f, q.0, q.1, &id, "#00695c", "A");
    }
    if let Some((d, u)) = quadro {
        let (x, y) = na_parede(d, "frente", u, 0.06);
        f.rect(x, y, 0.44, 0.24, r##"fill="#111""##);
        f.rotulo(x + 0.22, y + 0.06, if p.nivel == 0 { "QE" } else { "QP" }, 13.0, "#fff", "middle");
    }
    circ.retain(|c| c.pontos > 0);
    circ.sort_by_key(|c| c.id[1..].parse::<u32>().unwrap_or(0));
    // o quadro parcial do andar soma 3 m de coluna
    for c in &mut circ { c.compr += 3.0 * p.nivel as f64; dimensionar(c, 1.0); }

    let meio = f.w / 2.0;
    f.texto(meio, 45.0, &format!("{} · Planta eléctrica · {}", p.nome, crate::nome_piso(p.nivel)), 30.0, "#111", "middle", true);
    f.texto(meio, 75.0, "Estudo preliminar · 230 V, 50 Hz · validar com técnico inscrito", 16.0, "#555", "middle", false);
    let mut y = f.y(ymin - 0.4) + 45.0;
    let _ = write!(f.s, "<!--corte:{:.0}-->", y - 28.0);
    for (cor, t) in [("#fff5b8", "Ponto de luz"), ("#1565c0", "Interruptor: S simples · S2 duplo · SE comutador de escada"), ("#c62828", "T: tomada com terra"), ("#6a1b9a", "D: alimentação dedicada"), ("#00695c", "A: ar condicionado (previsão)"), ("#111", "QE: quadro eléctrico")] {
        let _ = write!(f.s, r##"<circle cx="68" cy="{:.0}" r="9" fill="{cor}" stroke="#111"/>"##, y - 5.0);
        f.texto(88.0, y, t, 15.0, "#111", "start", false); y += 26.0;
    }
    y += 20.0;
    let col = [60.0, 130.0, 600.0, 690.0, 790.0, 890.0];
    for (x, t) in col.iter().zip(["N.º", "Serve", "Pontos", "mm²", "Disj.", "Dif."]) { f.texto(*x, y, t, 15.0, "#111", "start", true); }
    y += 26.0;
    for (i, c) in circ.iter().enumerate() {
        let dif = if i % 2 == 0 { "ID1" } else { "ID2" };
        for (x, t) in col.iter().zip([c.id.as_str(), &c.serve, &c.pontos.to_string(), &mm2_txt(c.mm2), &format!("{} A", c.disj), dif]) { f.texto(*x, y, t, 15.0, "#111", "start", false); }
        y += 24.0;
    }
    y += 12.0;
    for t in ["ID1 e ID2: diferenciais 30 mA. Terra em todos os circuitos; resistência < 100 Ω.", "Alturas propostas: interruptor 1,10 m; tomada 0,30 m; bancada 1,10 a 1,20 m.",
        "WC: sem tomadas junto ao duche. Potência a contratar a confirmar pelo cálculo e pela EDM.", "Secções, protecções e quedas de tensão: ver a memória de cálculo eléctrica. Traçado de tubos a definir em obra."] {
        f.texto(60.0, y, t, 14.0, "#333", "start", false); y += 22.0;
    }
    (f.fechar(y + 30.0), circ)
}

#[cfg(test)]
mod testes {
    #[test]
    fn curto_circuito_e_tomadas() {
        let i = super::icc_min(16.0, 8.0, 2.5, 20.0);
        assert!(i > 160.0 && i < 1000.0, "{i}");
        assert_eq!(super::curva(i, 16), Some("C"));
        assert_eq!(super::curva(100.0, 16), Some("B"));
        assert_eq!(super::curva(50.0, 16), None);
        assert_eq!(super::tomadas_minimas("cozinha", 3.0, 4.0), 4);
        assert_eq!(super::tomadas_minimas("sala", 5.0, 4.0), 4);
    }
}
