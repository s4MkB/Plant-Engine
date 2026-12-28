//! Opções de ocupação de um lote para um pedido com várias habitações: gera arranjos, mede o que cabe,
//! classifica e justifica. São esquemas de implantação (volumes), não plantas.
use crate::comum::Folha;
use crate::memoria::n;
use crate::Terreno;
use serde::Deserialize;

#[derive(Deserialize, Clone)]
pub struct Unidade {
    pub nome: String,
    /// 0 quartos = estúdio/kitnet
    #[serde(default)] pub quartos: u32,
    #[serde(default)] pub suites: u32,
    #[serde(default)] pub garagem: u32,
    #[serde(default)] pub lavandaria: bool,
    #[serde(default = "um")] pub quantas: u32,
}
fn um() -> u32 { 1 }
#[derive(Deserialize)]
pub struct Pedido {
    pub nome: String,
    pub terreno: Terreno,
    #[serde(default = "um")] pub pisos_max: u32,
    pub unidades: Vec<Unidade>,
    #[serde(default)] pub indice_ocupacao_max: Option<f64>,
}

/// Paredes e circulação sobre a área útil.
const BRUTA: f64 = 1.22;
const PASSAGEM: f64 = 1.2;
const PATIO: f64 = 2.0;
/// Escada exterior para a habitação de cima (m²).
const ESCADA_EXT: f64 = 6.0;

/// Área bruta de uma habitação: (mínima, confortável). Sala, quarto e cozinha partem do REGEU.
pub fn area(u: &Unidade) -> (f64, f64) {
    let mut v: Vec<(f64, f64)> = if u.quartos == 0 { vec![(12.0, 18.0), (6.0, 7.0), (2.5, 3.5)] } else { vec![(12.0, 18.0), (6.0, 10.0), (2.5, 3.5)] };
    for i in 0..u.quartos { v.push((if i == 0 { 12.0 } else { 9.0 }, if i < u.suites { 14.0 } else { 12.0 })); }
    for _ in 0..u.suites.min(u.quartos) { v.push((3.0, 4.0)); }
    if u.suites == 0 && u.quartos > 1 { v.push((3.0, 4.0)); }
    if u.lavandaria { v.push((2.5, 4.0)); }
    if u.garagem > 0 { v.push((14.0 * u.garagem as f64, 18.0 * u.garagem as f64)); }
    let s = v.iter().fold((0.0, 0.0), |a, x| (a.0 + x.0, a.1 + x.1));
    // estúdio: sem corredores
    let k = if u.quartos == 0 { 1.12 } else { BRUTA };
    (s.0 * k, s.1 * k)
}

#[derive(Clone)]
pub struct Bloco { pub x: f64, pub y: f64, pub l: f64, pub p: f64, pub unidades: Vec<usize> }
#[derive(Clone)]
pub struct Opcao { pub tipo: String, pub blocos: Vec<Bloco>, pub confortavel: bool, pub implantacao: f64, pub quintal: f64, pub nota: f64, pub pros: Vec<String>, pub contras: Vec<String> }

/// Todas as formas de juntar as habitações em blocos de até `altura` pisos.
fn grupos(n: usize, altura: usize) -> Vec<Vec<Vec<usize>>> {
    let mut r: Vec<Vec<Vec<usize>>> = vec![vec![]];
    for i in 0..n {
        let mut novo = Vec::new();
        for g in &r {
            for k in 0..g.len() { if g[k].len() < altura { let mut h = g.clone(); h[k].push(i); novo.push(h); } }
            let mut h = g.clone(); h.push(vec![i]); novo.push(h);
        }
        r = novo;
    }
    r
}

/// Dispõe os blocos em filas de `por_fila`; None se não cabem.
fn dispor(t: &Terreno, areas: &[f64], por_fila: usize) -> Option<Vec<(f64, f64, f64, f64)>> {
    let filas: Vec<&[f64]> = areas.chunks(por_fila).collect();
    let (w, fundo) = (t.largura - 2.0 * t.recuo_lado, t.profundidade - t.recuo_frente - t.recuo_fundo);
    // com mais de uma fila é preciso uma passagem lateral até às de trás
    let w = w - if filas.len() > 1 { PASSAGEM } else { 0.0 };
    let mut y = t.recuo_frente;
    let mut r = Vec::new();
    for (i, fila) in filas.iter().enumerate() {
        // largura natural: compartimentos numa faixa com cerca de 1,2 de profundidade por largura
        let natural: Vec<f64> = fila.iter().map(|a| (a / 1.2).sqrt()).collect();
        let soma: f64 = natural.iter().sum();
        let escala = (w / soma).min(1.6);
        let ls: Vec<f64> = natural.iter().map(|l| if soma * 1.0 > w { l * w / soma } else { l * escala.min(1.25) }).collect();
        let prof = fila.iter().zip(&ls).map(|(a, l)| a / l).fold(0.0, f64::max).max(3.0);
        if ls.iter().any(|&l| l < 3.0) || fila.iter().zip(&ls).any(|(a, l)| a / l / l > 3.5) { return None; }
        let mut x = t.recuo_lado;
        for (a, l) in fila.iter().zip(&ls) { r.push((x, y, *l, (a / l).max(3.0))); x += l; }
        y += prof + if i + 1 < filas.len() { PATIO } else { 0.0 };
    }
    (y <= t.recuo_frente + fundo + 0.01).then_some(r)
}

pub fn gerar(pd: &Pedido) -> Result<(Vec<Unidade>, Vec<Opcao>), String> {
    let us: Vec<Unidade> = pd.unidades.iter().flat_map(|u| (1..=u.quantas).map(move |i| { let mut v = u.clone(); if u.quantas > 1 { v.nome = format!("{} {i}", u.nome); } v })).collect();
    if us.is_empty() || us.len() > 6 { return Err("indique de 1 a 6 habitações".into()); }
    let t = &pd.terreno;
    let lote = t.largura * t.profundidade;
    let mut todas: Vec<Opcao> = Vec::new();
    for g in grupos(us.len(), pd.pisos_max.clamp(1, 3) as usize) {
        for conf in [true, false] {
            let a = |i: usize| if conf { area(&us[i]).1 } else { area(&us[i]).0 };
            // os maiores blocos à frente
            let mut g = g.clone();
            let pegada = |b: &Vec<usize>| b.iter().map(|&i| a(i)).fold(0.0, f64::max) + if b.len() > 1 { ESCADA_EXT } else { 0.0 };
            for b in &mut g { b.sort_by(|&x, &y| a(y).total_cmp(&a(x))); } // a maior em baixo
            g.sort_by(|x, y| pegada(y).total_cmp(&pegada(x)));
            let areas: Vec<f64> = g.iter().map(pegada).collect();
            let implantacao: f64 = areas.iter().sum();
            if pd.indice_ocupacao_max.is_some_and(|i| implantacao > i * lote) { continue; }
            for por_fila in 1..=g.len() {
                let Some(caixas) = dispor(t, &areas, por_fila) else { continue };
                let blocos: Vec<Bloco> = caixas.iter().zip(&g).map(|(c, u)| Bloco { x: c.0, y: c.1, l: c.2, p: c.3, unidades: u.clone() }).collect();
                let filas = g.len().div_ceil(por_fila);
                let altura = g.iter().map(Vec::len).max().unwrap();
                let quintal = lote - implantacao - if filas > 1 { PASSAGEM * t.profundidade * 0.5 } else { 0.0 };
                let atras = g.len() - por_fila.min(g.len());
                let em_cima: usize = g.iter().map(|b| b.len() - 1).sum();
                let mut tipo = String::new();
                if g.len() == 1 && altura == 1 { tipo.push_str("Casa única"); }
                else {
                    if altura > 1 { tipo.push_str("Sobrepostas"); }
                    if por_fila > 1 && g.len() > 1 { tipo.push_str(if tipo.is_empty() { "Geminadas lado a lado" } else { " e lado a lado" }); }
                    if filas > 1 { tipo.push_str(if tipo.is_empty() { "Frente e fundo" } else { ", com bloco ao fundo" }); }
                    if tipo.is_empty() { tipo.push_str("Um bloco"); }
                }
                let (mut pros, mut contras) = (Vec::new(), Vec::new());
                if conf { pros.push("Compartimentos com áreas confortáveis.".to_string()); } else { contras.push("Só cabe com compartimentos perto do mínimo do REGEU.".to_string()); }
                if atras == 0 { pros.push("Todas as habitações com entrada directa pela rua.".to_string()); } else { contras.push(format!("{atras} bloco(s) atrás, com acesso por uma passagem de {} m: menos privacidade.", n(PASSAGEM, 1))); }
                if em_cima > 0 { pros.push("Menos fundação e cobertura por m² e mais quintal.".to_string()); contras.push(format!("{em_cima} habitação(ões) em andar: escada exterior, laje entre habitações com isolamento de ruído e estrutura mais cara.")); }
                else { pros.push("Um só piso: obra simples e possível de fazer por fases.".to_string()); }
                if por_fila > 1 && g.len() > 1 { pros.push("Parede comum entre blocos poupa alvenaria.".to_string()); contras.push("Cada habitação perde uma fachada para janelas.".to_string()); }
                if quintal < 80.0 { contras.push(format!("Só {} m² livres: confirmar fossa e infiltração.", n(quintal, 0))); } else { pros.push(format!("{} m² livres para quintal, fossa e infiltração.", n(quintal, 0))); }
                let nota = if conf { 100.0 } else { 40.0 } - 12.0 * em_cima as f64 - 10.0 * atras as f64 + quintal.min(200.0) / 10.0 - if quintal < 80.0 { 20.0 } else { 0.0 } - 3.0 * (g.len() - 1) as f64;
                todas.push(Opcao { tipo, blocos, confortavel: conf, implantacao, quintal, nota, pros, contras });
            }
        }
    }
    todas.sort_by(|a, b| b.nota.total_cmp(&a.nota));
    // uma opção por tipo de arranjo
    let mut vistos: Vec<String> = Vec::new();
    todas.retain(|o| { let novo = !vistos.contains(&o.tipo); vistos.push(o.tipo.clone()); novo });
    todas.truncate(3);
    Ok((us, todas))
}

fn quebrar(t: &str, max: usize) -> Vec<String> {
    let mut r = vec![String::new()];
    for w in t.split_whitespace() {
        let u = r.last_mut().unwrap();
        if !u.is_empty() && u.chars().count() + w.chars().count() + 1 > max { r.push(w.to_string()); } else { if !u.is_empty() { u.push(' '); } u.push_str(w); }
    }
    r
}

/// Folha com as opções lado a lado, a recomendada primeiro.
pub fn desenhar(pd: &Pedido, us: &[Unidade], ops: &[Opcao]) -> String {
    let t = &pd.terreno;
    let passo = t.largura.max(14.0) + 4.0;
    let k = 30.0;
    let mut f = Folha::nova((0.0, 0.0, passo * ops.len() as f64, t.profundidade), k);
    let cores = ["#90caf9", "#a5d6a7", "#ffcc80", "#ce93d8", "#ef9a9a", "#80deea"];
    f.texto(f.w / 2.0, 45.0, &format!("{} · opções de ocupação", pd.nome), 30.0, "#111", "middle", true);
    f.texto(f.w / 2.0, 75.0, "Esquemas de implantação, não são plantas · a rua fica em baixo", 16.0, "#555", "middle", false);
    let mut fim = f.y(0.0);
    for (i, o) in ops.iter().enumerate() {
        let x0 = passo * i as f64 + (passo - t.largura) / 2.0;
        f.rect(x0, 0.0, t.largura, t.profundidade, r##"fill="#f7f4ec" stroke="#333" stroke-width="2""##);
        f.rect(x0 + t.recuo_lado, t.recuo_frente, t.largura - 2.0 * t.recuo_lado, t.profundidade - t.recuo_frente - t.recuo_fundo, r##"fill="none" stroke="#999" stroke-width="1" stroke-dasharray="6 4""##);
        for b in &o.blocos {
            f.rect(x0 + b.x, b.y, b.l, b.p, &format!(r##"fill="{}" stroke="#222" stroke-width="3""##, cores[b.unidades[0] % cores.len()]));
            let mut y = b.y + b.p / 2.0 + 0.45 * b.unidades.len() as f64;
            for (piso, &u) in b.unidades.iter().enumerate().rev() {
                let andar = if b.unidades.len() == 1 { String::new() } else if piso == 0 { "r/c: ".into() } else { format!("{piso}.º: ") };
                f.rotulo(x0 + b.x + b.l / 2.0, y - 0.3, &format!("{andar}{}", us[u].nome), 13.0, "#111", "middle");
                y -= 0.9;
            }
            f.rotulo(x0 + b.x + b.l / 2.0, b.y + 0.3, &format!("{} × {} m", n(b.l, 1), n(b.p, 1)), 12.0, "#333", "middle");
        }
        let cx = f.x(x0 + t.largura / 2.0);
        let esq = f.x(x0);
        let mut y = f.y(0.0) + 40.0;
        f.texto(cx, y, &format!("{}{}. {}", if i == 0 { "RECOMENDADA · " } else { "Opção " }, i + 1, o.tipo), 18.0, if i == 0 { "#1b5e20" } else { "#111" }, "middle", true);
        y += 30.0;
        f.texto(esq, y, &format!("Implantação {} m² · livre {} m²", n(o.implantacao, 0), n(o.quintal, 0)), 14.0, "#333", "start", false);
        y += 30.0;
        for (sinal, cor, lista) in [("+", "#1b5e20", &o.pros), ("−", "#b71c1c", &o.contras)] {
            for t_ in lista {
                for (j, l) in quebrar(t_, ((passo - 2.0) * k / 7.5) as usize).iter().enumerate() {
                    f.texto(esq, y, &format!("{} {l}", if j == 0 { sinal } else { " " }), 14.0, cor, "start", false);
                    y += 20.0;
                }
                y += 4.0;
            }
        }
        fim = fim.max(y);
    }
    f.fechar(fim + 30.0)
}

pub fn texto(us: &[Unidade], ops: &[Opcao]) -> String {
    let mut s = String::new();
    for u in us { let a = area(u); s += &format!("- {}: {} m² brutos com conforto, {} m² no mínimo\n", u.nome, n(a.1, 0), n(a.0, 0)); }
    if ops.is_empty() { return s + "NÃO CABE: nenhum arranjo serve. Reduzir o programa, permitir mais um piso ou procurar um lote maior.\n"; }
    for (i, o) in ops.iter().enumerate() {
        s += &format!("\n{} {}: {} (implantação {} m², livre {} m²)\n", if i == 0 { "RECOMENDADA" } else { "Opção" }, i + 1, o.tipo, n(o.implantacao, 0), n(o.quintal, 0));
        for p in &o.pros { s += &format!("  + {p}\n"); }
        for p in &o.contras { s += &format!("  - {p}\n"); }
    }
    if ops.len() > 1 { s += &format!("\nPorque a 1: tem a melhor pontuação ({} contra {} da seguinte). Pesam o conforto, o acesso directo pela rua, o número de pisos e o quintal livre.\n", n(ops[0].nota, 0), n(ops[1].nota, 0)); }
    s + "Confirmar no município: número de fogos permitido no lote, recuos, índices e áreas mínimas para kitnet.\n"
}

#[cfg(test)]
mod testes {
    use super::*;
    #[test]
    fn duas_casas_e_kitnet() {
        let pd: Pedido = serde_json::from_str(include_str!("../exemplos/opcoes_2casas_kitnet.json")).unwrap();
        let (us, ops) = gerar(&pd).unwrap();
        assert_eq!(us.len(), 3);
        assert!(!ops.is_empty());
        let t = &pd.terreno;
        for o in &ops {
            for (i, a) in o.blocos.iter().enumerate() {
                assert!(a.x >= t.recuo_lado - 0.01 && a.x + a.l <= t.largura - t.recuo_lado + 0.01 && a.y + a.p <= t.profundidade - t.recuo_fundo + 0.01);
                for b in &o.blocos[i + 1..] { assert!(a.x + a.l <= b.x + 0.01 || b.x + b.l <= a.x + 0.01 || a.y + a.p <= b.y + 0.01 || b.y + b.p <= a.y + 0.01); }
            }
            assert_eq!(o.blocos.iter().map(|b| b.unidades.len()).sum::<usize>(), 3);
        }
    }
}
