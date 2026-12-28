//! Memórias de cálculo das instalações eléctricas e de águas e esgotos.
use crate::caderno::Pagina;
use crate::comum::Loica;
use crate::electrica::{curva, icc_min, dimensionar, mm2_txt, queda, Circuito, DISJUNTORES, F_GRUPO, F_TEMP, IZ2, IZ3};
use crate::memoria::{n, Texto};
use crate::Projecto;

fn piso_curto(k: usize) -> String { if k == 0 { "r/c".into() } else { format!("{k}.º") } }

/// Factores de simultaneidade (apontamentos UFRJ, Brasil): iluminação e tomadas por potência total.
fn f_gerais(w: f64) -> f64 {
    let t = [0.86, 0.75, 0.66, 0.59, 0.52, 0.45, 0.40, 0.35, 0.31, 0.27];
    if w > 10000.0 { 0.24 } else { t[((w / 1000.0).ceil().max(1.0) as usize) - 1] }
}
/// Circuitos dedicados, por número de circuitos.
fn f_dedicados(k: usize) -> f64 { [1.0, 1.0, 1.0, 0.84, 0.76, 0.70, 0.65, 0.60, 0.57, 0.54, 0.52][k.min(10)] }
/// A tabela por escalões não pode fazer descer a procura quando se acrescenta carga.
pub fn procura_gerais(w: f64) -> f64 {
    let anteriores = (1..=10).map(|i| i as f64 * 1000.0).filter(|&v| v < w).map(|v| v * f_gerais(v)).fold(0.0, f64::max);
    (w * f_gerais(w)).max(anteriores)
}

pub struct Entrada { pub cabo_ok: bool, pub procura: f64, pub trifasico: bool, pub ib: f64, pub disj: u32, pub mm2: f64, pub compr: f64, pub du: f64, pub contratar: f64 }

pub fn entrada(p: &Projecto, quadros: &[Vec<Circuito>]) -> Entrada {
    let todos: Vec<&Circuito> = quadros.iter().flatten().collect();
    let gerais: f64 = todos.iter().filter(|c| !c.dedicado).map(|c| c.w).sum();
    let ded: Vec<&&Circuito> = todos.iter().filter(|c| c.dedicado).collect();
    let procura = procura_gerais(gerais) + ded.iter().map(|c| c.w).sum::<f64>() * f_dedicados(ded.len());
    let compartimentos = p.todas_divisoes().filter(|d| ["sala", "quarto", "cozinha"].contains(&d.tipo.as_str())).count();
    let minimo: f64 = if compartimentos > 6 { 10.35 } else if compartimentos >= 2 { 6.9 } else { 3.45 };
    let trifasico = procura / 230.0 > 45.0;
    let ib = if trifasico { procura / (3f64.sqrt() * 400.0) } else { procura / 230.0 };
    let disj = DISJUNTORES.into_iter().find(|&d| d as f64 >= ib).unwrap_or(80);
    let compr = p.casa.y + 3.0;
    let tabela = if trifasico { IZ3 } else { IZ2 };
    let (mm2, du) = tabela.into_iter().filter(|t| t.0 >= 6.0).map(|(s, iz)| {
        let du = if trifasico { 3f64.sqrt() * ib * 23.7 / s * compr / 1000.0 / 400.0 } else { queda(ib, compr, s) / 230.0 } * 100.0;
        (s, iz, du)
    }).find(|&(_, iz, du)| disj as f64 <= iz * F_TEMP && du <= 1.5).map(|t| (t.0, t.2)).unwrap_or((25.0, 0.0));
    let cabo_ok = du > 0.0;
    let kva = if trifasico { 3f64.sqrt() * 400.0 * disj as f64 } else { 230.0 * disj as f64 } / 1000.0;
    Entrada { cabo_ok, procura, trifasico, ib, disj, mm2, compr, du, contratar: minimo.max(kva) }
}

pub fn electrica(p: &Projecto, quadros: &[Vec<Circuito>]) -> Vec<Pagina> {
    let e = entrada(p, quadros);
    // refaz as quedas de tensão com a queda real da alimentação
    let quadros: Vec<Vec<(Circuito, bool)>> = quadros.iter().map(|q| q.iter().map(|c| { let mut c = c.clone(); let ok = dimensionar(&mut c, e.du); (c, ok) }).collect()).collect();
    let mut x = Texto::novo();
    x.titulo("1. Objecto e normas");
    x.p(&format!("Dimensionamento da instalação eléctrica de baixa tensão de \"{}\", 230/400 V, 50 Hz. Lei 12/2022; licenciamento: Decreto 60/2021; técnicos: Decreto 51/2013. Decreto 67/2011 trata redes de distribuição BT, não equivale a regras de instalação interior. Cálculos preliminares com RTIEBT Portugal e critérios NBR 5410 Brasil; aplicabilidade nacional não demonstrada. Confirmar requisitos do distribuidor, da entidade licenciadora e normas NM aplicáveis.", p.nome));
    x.titulo("2. Critérios");
    for t in ["Sobrecarga: Ib ≤ In ≤ Iz (disjuntores modulares, I2 = 1,45 In).", "Iz: cobre, PVC, em conduta (método B1), quadros 52-C1 e 52-C3.",
        "No máximo 8 pontos por circuito; climatizadores, fogão, máquina e termoacumulador em circuitos próprios.",
        "Queda de tensão desde a origem: 3 % na iluminação e 5 % nos restantes usos.", "Diferenciais de 30 mA; terra TT com resistência inferior a 100 Ω."] { x.p(&format!("· {t}")); }
    x.f(&format!("Iz corrigido = Iz × {} (40 °C) × {} (2 circuitos por tubo)", n(F_TEMP, 2), n(F_GRUPO, 2)));
    x.f("ΔU = 2 · I · (23,7 / S) · L / 1000   (monofásico)");
    x.titulo("3. Potências admitidas");
    x.tabela(&[2.0, 1.6], &["Utilização", "Potência"], &[
        vec!["Iluminação por compartimento".into(), "100 VA até 6 m², +60 VA por 4 m²".into()],
        vec!["Tomadas gerais".into(), "100 VA".into()], vec!["Tomadas de cozinha (3) e WC".into(), "600 VA".into()],
        vec!["Fogão eléctrico (hipótese)".into(), "5 000 W".into()], vec!["Máquina de lavar (hipótese)".into(), "2 200 W".into()],
        vec!["Termoacumulador (hipótese)".into(), "2 000 W".into()], vec!["Climatizador (hipótese, cos φ 0,8)".into(), "1 200 W".into()]]);
    x.titulo("4. Circuitos");
    let linhas: Vec<Vec<String>> = quadros.iter().enumerate().flat_map(|(k, q)| q.iter().map(move |(c, ok)| {
        vec![format!("{} {}", piso_curto(k), c.id), c.pontos.to_string(), n(c.w, 0), n(c.ib, 1), c.disj.to_string(), mm2_txt(c.mm2), if *ok { n(c.iz, 1) } else { "REVER".into() }, n(c.compr, 0), n(c.du + e.du, 1)]
    })).collect();
    x.tabela(&[1.1, 0.6, 0.9, 0.6, 0.6, 0.6, 0.8, 0.6, 0.8], &["Circ.", "Pts", "W", "Ib A", "In A", "mm²", "Iz A", "L m", "ΔU %"], &linhas);
    x.p("O serviço de cada circuito está na planta eléctrica do piso. L é a distância estimada do quadro ao ponto mais afastado, somada de 2,5 m de descidas; ΔU inclui a alimentação.");
    x.titulo("5. Alimentação e potência a contratar");
    let total: f64 = quadros.iter().flatten().map(|c| c.0.w).sum();
    x.f(&format!("Potência instalada = {} W", n(total, 0)));
    x.f(&format!("Potência de procura = {} W", n(e.procura, 0)));
    x.f(&format!("Ib = {} A ({})", n(e.ib, 1), if e.trifasico { "trifásico, 400 V" } else { "monofásico, 230 V" }));
    x.f(&format!("Disjuntor geral {} A; cabo {} mm², L = {} m, ΔU = {} %", e.disj, mm2_txt(e.mm2), n(e.compr, 0), n(e.du, 1)));
    x.f(&format!("Potência a contratar: pelo menos {} kVA", n(e.contratar, 2)));
    if e.trifasico { x.p("A procura excede 45 A em monofásico: prever alimentação trifásica e equilibrar os circuitos pelas três fases."); }
    if !e.cabo_ok { x.p("REVER: nenhum cabo de alimentação da tabela cumpre corrente e queda de tensão; o valor de 25 mm² é apenas indicativo."); }
    x.p("Confirmar junto da EDM os escalões de potência contratada, o esquema de terra e a corrente de curto-circuito no ponto de ligação.");
    x.titulo("6. Protecções e terra");
    x.p(&format!("Condutor de protecção com a secção do de fase até 16 mm². Ligação equipotencial principal com o mínimo de 6 mm². Condutor de terra de {} mm² e eléctrodo vertical de diâmetro igual ou superior a 15 mm. Medir a resistência de terra e o isolamento (500 V, pelo menos 0,5 MΩ) antes de ligar.", mm2_txt(e.mm2.max(16.0))));
    x.titulo("7. Curto-circuito");
    x.p("Hipóteses, a confirmar na EDM: no ponto de ligação a corrente de curto-circuito fica entre 1 kA e 6 kA. Disjuntores com poder de corte de 6 kA. No extremo de cada circuito a corrente mínima tem de disparar o disjuntor instantaneamente (curva C: 10 In; curva B: 5 In).");
    let cc: Vec<Vec<String>> = quadros.iter().enumerate().flat_map(|(k, q)| q.iter().map(move |(c, _)| {
        let icc = icc_min(e.mm2, e.compr, c.mm2, c.compr);
        // energia admissível do cabo com corte em 0,1 s: (115·S)² ≥ I²·t
        let termico = (115.0 * c.mm2).powi(2) >= 6000.0f64.min(icc).powi(2) * 0.1;
        vec![format!("{} {}", piso_curto(k), c.id), n(icc, 0), c.disj.to_string(), curva(icc, c.disj).filter(|_| termico).map_or("REVER".into(), String::from)]
    })).collect();
    x.tabela(&[1.2, 1.0, 0.8, 0.8], &["Circ.", "Icc mín. A", "In A", "Curva"], &cc);
    x.paginas("ME", "Memória de cálculo eléctrica", "Electricidade")
}

/// (caudal de água L/s, descarga L/min, diâmetro mínimo do ramal de esgoto mm): Decreto 15/2004, anexos 4, 14 e 19.
/// Poços absorventes Ø 1,5 m: (número, profundidade útil de cada) para 33 L/m²/dia, máximo 3 m.
pub fn pocos(pessoas: f64) -> (usize, f64) {
    let fundo = 0.9 * pessoas * 125.0 / 33.0 / (std::f64::consts::PI * 1.5);
    let n = (fundo / 3.0).ceil().max(1.0);
    (n as usize, fundo / n)
}
pub fn louca(tipo: &str) -> (f64, f64, u32, &'static str) {
    match tipo {
        "Sn" => (0.10, 90.0, 90, "Sanita com autoclismo"),
        "Lv" => (0.10, 30.0, 40, "Lavatório"),
        "Ch" => (0.15, 30.0, 40, "Chuveiro"),
        "LL" => (0.20, 30.0, 50, "Lava-louça"),
        _ => (0.20, 60.0, 50, "Máquina de lavar roupa"),
    }
}
/// Caudal de cálculo de água (L/s) e de esgoto (L/min): ajustes usados em Portugal.
pub fn qc_agua(qa: f64) -> f64 { if qa < 0.3 { qa } else { 0.55 * qa.powf(0.52) } }
pub fn qc_esgoto(qa: f64) -> f64 { 7.3497 * qa.powf(0.5352) }
/// Capacidade a meia secção (L/s), Manning-Strickler.
pub fn meia_seccao(d: f64, i: f64) -> f64 { let a = std::f64::consts::PI * d * d / 8.0; a * (d / 4.0f64).powf(2.0 / 3.0) * i.sqrt() / 0.011 * 1000.0 }

pub fn hidraulica(p: &Projecto, loicas: &[Vec<Loica>]) -> Vec<Pagina> {
    let nn = p.n_pisos();
    let quartos = p.todas_divisoes().filter(|d| d.tipo == "quarto").count();
    let pessoas = (2 * quartos) as f64;
    let consumo = pessoas * 125.0;
    let todas: Vec<(usize, &Loica)> = loicas.iter().enumerate().flat_map(|(k, v)| v.iter().map(move |l| (k, l))).collect();
    let torneira = 0.30;
    let qa: f64 = todas.iter().map(|(_, l)| louca(l.tipo).0).sum::<f64>() + torneira;
    let qc = qc_agua(qa);
    // diâmetro interior do tronco: velocidade entre 0,5 m/s e o menor de 2,0 e 0,16·D^0,714
    let vel = |d: f64| qc / 1000.0 / (std::f64::consts::PI * (d / 1000.0).powi(2) / 4.0);
    let di = [16.0, 20.0, 26.0, 33.0, 42.0].into_iter().find(|&d| vel(d) <= 2.0f64.min(0.16 * f64::powf(d, 0.714))).unwrap_or(42.0);
    let u = vel(di);
    let j = 0.00056 * u.powf(1.75) * (di / 1000.0).powf(-1.25);
    let compr = p.casa.y + todas.iter().map(|(_, l)| l.x.abs() + l.y.abs()).fold(0.0, f64::max) + 3.0 * (nn - 1) as f64;
    let dh = j * compr * 1.25;
    let altura = 3.0 * (nn - 1) as f64 + 2.2;
    let sobra = 150.0 / 9.81 - altura - dh - 20.0 / 9.81; // mca no ponto mais desfavorável
    let mut x = Texto::novo();
    x.titulo("1. Objecto e normas");
    x.p(&format!("Dimensionamento das redes de água e de esgotos de \"{}\". Decreto 15/2004 (redes prediais); Lei 9/2024 e Decreto 98/2024 (redes públicas, revoga 30/2003). As aproximações de simultaneidade e a fossa com referência NBR 7229 são critérios complementares a validar, não substituem os anexos nacionais. Pressão, consumo, chuva e solo ainda são hipóteses de estudo.", p.nome));
    x.titulo("2. Consumo e reservatório");
    x.f(&format!("Habitantes: 2 × {quartos} quartos = {}", n(pessoas, 0)));
    x.f(&format!("Consumo estimado = {} × 125 = {} L/dia (hipótese; confirmar dotação actual)", n(pessoas, 0), n(consumo, 0)));
    x.f(&format!("Reservatório: {} L (cerca de um dia; D15, art. 66)", n((consumo / 500.0).ceil() * 500.0, 0)));
    x.f(&format!("Água quente: {} a {} L acumulados, a 60 °C no máximo", n(30.0 * pessoas, 0), n(40.0 * pessoas, 0)));
    x.titulo("3. Aparelhos (anexos 4, 14 e 19)");
    let mut linhas: Vec<Vec<String>> = todas.iter().map(|(k, l)| { let a = louca(l.tipo); let nome = p.piso(*k).divisoes.iter().find(|d| d.id == l.div).map(|d| d.nome.clone()).unwrap_or_default();
        vec![piso_curto(*k), nome, a.3.to_string(), n(a.0, 2), n(a.1, 0), a.2.to_string()] }).collect();
    linhas.push(vec!["r/c".into(), "Exterior".into(), "Torneira de rega 15 mm".into(), n(torneira, 2), "-".into(), "-".into()]);
    x.tabela(&[0.5, 1.6, 1.9, 0.7, 0.8, 0.7], &["Piso", "Compartimento", "Aparelho", "L/s", "L/min", "DN esg."], &linhas);
    x.titulo("4. Água fria: caudal, diâmetro e pressão");
    x.f(&format!("Qa = {} L/s;  Qc = 0,55 · Qa^0,52 = {} L/s", n(qa, 2), n(qc, 2)));
    x.f(&format!("Diâmetro interior {} mm: U = {} m/s", n(di, 0), n(u, 2)));
    x.f(&format!("Flamant: J = 0,00056 · U^1,75 · D^-1,25 = {} m/m", n(j, 3)));
    x.f(&format!("Perdas = J × {} m × 1,25 = {} m", n(compr, 1), n(dh, 1)));
    x.f(&format!("Cenário hipotético 150 kPa na ligação: pressão residual estimada = {} m ({} kPa)", n(sobra, 1), n(sobra * 9.81, 0)));
    x.p("D15/2004 art. 13(2): 50–600 kPa nos dispositivos; 150–300 kPa recomendado. Art. 20: obter pressões mínima e máxima da entidade gestora. Este cenário não comprova conformidade.");
    if sobra * 9.81 < 150.0 {
        let qp = 1.2 * qc * 3.6; // m3/h
        let h = altura + dh + 150.0 / 9.81;
        let vaso = qp / (4.0 * 25.0) * (h + 10.0) / (h + 10.0 - (h - 2.0)) * 1000.0;
        x.p(&format!("Cenário abaixo da faixa recomendada: estudar alternativas de abastecimento; grupo de bombagem hipotético, a confirmar, Q = {} m³/h, H = {} m, e vaso de membrana de cerca de {} L (25 arranques/h).", n(qp, 1), n(h, 1), n((vaso / 10.0).ceil() * 10.0, 0)));
    } else { x.p("Neste cenário a pressão supera o limite inferior recomendado; confirmar também máximo e dados reais."); }
    x.titulo("5. Esgotos domésticos");
    let qd: f64 = todas.iter().map(|(_, l)| louca(l.tipo).1).sum();
    let qde = qc_esgoto(qd);
    x.f(&format!("Qa = {} L/min;  Qc = 7,3497 · Qa^0,5352 = {} L/min = {} L/s", n(qd, 0), n(qde, 0), n(qde / 60.0, 2)));
    let col = [(110u32, 0.103), (125, 0.118), (160, 0.152)].into_iter().find(|c| meia_seccao(c.1, 0.02) >= qde / 60.0).unwrap_or_else(|| { x.p("REVER: o caudal excede o colector DN160; dividir a rede."); (160, 0.152) });
    x.f(&format!("Colector DN{} a 2 %: a meia secção leva {} L/s", col.0, n(meia_seccao(col.1, 0.02), 1)));
    if nn > 1 {
        let qs: f64 = todas.iter().filter(|t| t.0 > 0).map(|(_, l)| louca(l.tipo).1).sum();
        let qsc = qc_esgoto(qs);
        x.f(&format!("Tubo de queda: Qc = {} L/min; D = 4,4205 · Q^(3/8) · (1/6)^(-5/8) = {} mm", n(qsc, 0), n(4.4205 * qsc.powf(0.375) * 6f64.powf(0.625), 0)));
        x.p("Adoptar DN110, prolongado 0,50 m acima da cobertura (art. 131). O sinal do expoente do anexo 21 deve ser conferido no original.");
    }
    x.p("Caixas de inspecção no início, nas mudanças de direcção ou declive e nas ligações, afastadas 15 m no máximo (art. 147). Caixa de gorduras na cozinha. Ramais com declive de 1 a 4 % (art. 110).");
    x.titulo("6. Águas pluviais");
    let cob = p.piso(nn - 1).divisoes.iter().map(|d| d.l * d.p).sum::<f64>();
    let i5 = 694.504 * 5f64.powf(-0.59383);
    let q = i5 * cob / 3600.0;
    let tq = 4.0;
    let dn = [(75, 2.00), (90, 3.25), (110, 5.63), (125, 7.94)].into_iter().find(|t| t.1 >= q / tq).unwrap_or_else(|| { x.p("REVER: o caudal pluvial excede quatro tubos DN125; aumentar o número de tubos de queda."); (125, 7.94) });
    x.f(&format!("I = 694,504 · t^-0,59383 = {} mm/h (Maputo, 5 anos, 5 min; anexo 16)", n(i5, 0)));
    x.f(&format!("Q = {} × {} m² / 3600 = {} L/s", n(i5, 0), n(cob, 0), n(q, 1)));
    x.f(&format!("{} tubos de queda DN{}: {} L/s cada, capacidade {} L/s", n(tq, 0), dn.0, n(q / tq, 1), n(dn.1, 2)));
    x.p("Fora de Maputo é preciso a curva de chuva do local. As pluviais não entram na fossa.");
    x.titulo("7. Fossa séptica");
    let dia = pessoas * 130.0;
    let t = if dia <= 1500.0 { 1.0 } else { 0.92 };
    let v = (1000.0 + pessoas * (130.0 * t + 97.0)).max(2000.0);
    let fundo = (v / 2000.0 * 10.0).ceil() / 10.0;
    x.f(&format!("V = 1000 + N·(C·T + K) = 1000 + {} × (130 × {} + 97) = {} L", n(pessoas, 0), n(t, 2), n(v, 0)));
    x.f(&format!("Adoptado 2,00 × 1,00 × {} m úteis (mínimo legal 2 m³)", n(fundo, 2)));
    x.p("Distâncias (art. 189): 1,50 m a edifícios e limites, 3,00 m a árvores grandes e condutas de água, 15 m a origens de água (30 m em areia).");
    x.titulo("8. Infiltração no solo");
    let df = 0.9 * consumo;
    let area = df / 33.0;
    x.f(&format!("Caudal = 0,9 × {} = {} L/dia", n(consumo, 0), n(df, 0)));
    x.f(&format!("Área necessária = {} / 33 L/m²/dia = {} m²", n(df, 0), n(area, 1)));
    let (np, prof) = pocos(pessoas);
    x.f(&format!("{np} poço(s) Ø 1,5 m com {} m de profundidade útil cada (máximo adoptado 3 m), afastados 4,5 m entre eixos", n(prof, 1)));
    x.f(&format!("ou valas: comprimento = {} m (2 faces × 0,60 m)", n(df / (2.0 * 0.6 * 33.0), 1)));
    x.p("A taxa de 33 L/m²/dia corresponde a areia fina e é uma hipótese: fazer ensaio de infiltração e medir o nível freático antes de escolher entre poço e valas.");
    x.paginas("MH", "Memória de cálculo de águas e esgotos", "Hidráulica")
}

#[cfg(test)]
mod testes {
    use super::*;
    /// Valores do exemplo resolvido nas notas de pesquisa.
    #[test]
    fn caudais_e_colector() {
        assert!((qc_agua(2.05) - 0.80).abs() < 0.01);
        assert!((qc_esgoto(360.0) - 172.0).abs() < 2.0);
        assert!((meia_seccao(0.103, 0.02) - 4.7).abs() < 0.2);
    }
    #[test]
    fn procura_nao_desce() {
        assert!(procura_gerais(8280.0) >= procura_gerais(7820.0));
    }
    #[test]
    fn circuito_respeita_iz_e_queda() {
        let mut c = Circuito { id: "C1".into(), serve: "Tomadas".into(), pontos: 8, mm2: 2.5, disj: 16, w: 2000.0, compr: 60.0, dedicado: false, luz: false, ib: 0.0, iz: 0.0, du: 0.0 };
        assert!(dimensionar(&mut c, 1.0));
        assert!(c.mm2 > 2.5 && c.disj as f64 <= c.iz && c.du <= 4.0);
    }
}
