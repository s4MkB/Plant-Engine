//! Análise crítica: se o pedido do cliente cabe no terreno e o que um arquitecto e um engenheiro
//! apontariam ao projecto. Os limiares de conforto são critérios de projecto, não regulamento.
use crate::caderno::Pagina;
use crate::estrutura::Estrutura;
use crate::localizacao::Sitio;
use crate::memoria::{n, Texto};
use crate::{Divisao, Projecto, Terreno, PAREDE};
use serde::Deserialize;

#[derive(Deserialize)]
pub struct Programa {
    pub nome: String,
    terreno: Terreno,
    #[serde(default = "um")] pisos_max: u32,
    quartos: u32,
    #[serde(default)] suites: u32,
    #[serde(default)] escritorio: bool,
    #[serde(default)] garagem: u32,
    #[serde(default)] lavandaria: bool,
    /// índice máximo de ocupação do solo (0 a 1), se o município o fixar
    #[serde(default)] indice_ocupacao_max: Option<f64>,
    /// custo de construção por m², na moeda indicada; sem ele não se estima custo
    #[serde(default)] custo_m2: Option<f64>,
    #[serde(default)] orcamento: Option<f64>,
    #[serde(default)] moeda: Option<String>,
}
fn um() -> u32 { 1 }

/// Área útil de cada pedido: (nome, mínima, confortável). Mínimas de sala, quarto e cozinha: REGEU.
fn lista(pr: &Programa, quartos: u32) -> Vec<(String, f64, f64)> {
    let suites = pr.suites.min(quartos);
    let mut v: Vec<(String, f64, f64)> = vec![("Sala".into(), 12.0, 20.0), ("Cozinha".into(), 6.0, 12.0), ("WC social".into(), 2.5, 4.0)];
    for i in 0..quartos { v.push((format!("Quarto {}", i + 1), if i == 0 { 12.0 } else { 9.0 }, if i < suites { 14.0 } else { 12.0 })); }
    for i in 0..suites { v.push((format!("WC da suíte {}", i + 1), 3.0, 4.0)); }
    if suites == 0 && quartos > 1 { v.push(("WC dos quartos".into(), 3.0, 4.0)); }
    if pr.escritorio { v.push(("Escritório".into(), 6.0, 9.0)); }
    if pr.lavandaria { v.push(("Lavandaria".into(), 2.5, 4.0)); }
    if pr.garagem > 0 { v.push((format!("Garagem ({})", pr.garagem), 14.0 * pr.garagem as f64, 18.0 * pr.garagem as f64)); }
    v
}
/// Paredes (10 %) e circulação (12 %), em cima das áreas úteis.
const BRUTA: f64 = 1.22;
/// Área do vão de escada do motor (2,20 × 4,40), por piso.
const ESCADA: f64 = 9.7;

pub struct Parecer { pub veredicto: &'static str, pub linhas: Vec<String> }

struct Envelope { l: f64, p: f64, max: f64 }
fn envelope(t: &Terreno, indice: Option<f64>) -> Envelope {
    let (l, p) = ((t.largura - 2.0 * t.recuo_lado).max(0.0), (t.profundidade - t.recuo_frente - t.recuo_fundo).max(0.0));
    Envelope { l, p, max: (l * p).min(indice.map_or(f64::MAX, |i| i * t.largura * t.profundidade)) }
}
/// Implantação necessária com `np` pisos (área bruta repartida; sala, cozinha e WC ficam no rés-do-chão).
fn implantacao(v: &[(String, f64, f64)], np: u32, confortavel: bool) -> f64 {
    let a = |x: &(String, f64, f64)| if confortavel { x.2 } else { x.1 };
    let total: f64 = v.iter().map(a).sum::<f64>() * BRUTA;
    if np == 1 { return total; }
    let chao: f64 = v.iter().filter(|x| ["Sala", "Cozinha", "WC social"].contains(&x.0.as_str()) || x.0.starts_with("Garagem")).map(a).sum::<f64>() * BRUTA;
    (total / np as f64).max(chao) + ESCADA
}

pub fn viabilidade(pr: &Programa) -> Parecer {
    let t = &pr.terreno;
    let env = envelope(t, pr.indice_ocupacao_max);
    let v = lista(pr, pr.quartos);
    let mut linhas = vec![
        format!("Terreno {} × {} m ({} m²). Depois dos recuos sobram {} × {} m; implantação máxima {} m².", n(t.largura, 1), n(t.profundidade, 1), n(t.largura * t.profundidade, 0), n(env.l, 1), n(env.p, 1), n(env.max, 0)),
        format!("Pedido: {} quartos ({} suíte), {} lugar(es) de garagem, até {} piso(s).", pr.quartos, pr.suites.min(pr.quartos), pr.garagem, pr.pisos_max),
    ];
    let mut melhor: Option<(u32, bool, f64)> = None;
    for np in 1..=pr.pisos_max.clamp(1, 3) {
        let (c, m) = (implantacao(&v, np, true), implantacao(&v, np, false));
        linhas.push(format!("Com {np} piso(s): precisa de {} m² de implantação com conforto e {} m² no mínimo.", n(c, 0), n(m, 0)));
        let cand = if c <= env.max { Some((np, true, c)) } else if m <= env.max { Some((np, false, m)) } else { None };
        // prefere conforto; em igualdade, menos pisos
        if let Some(x) = cand { if melhor.is_none_or(|b| x.1 && !b.1) { melhor = Some(x); } }
    }
    let estreito = env.l < 2.8 || env.p < 5.0;
    if estreito { melhor = None; linhas.push("A faixa construível é estreita demais para uma habitação: rever recuos com o município ou juntar lotes.".into()); }
    else if env.l < 6.4 { linhas.push("Menos de 6,4 m de largura útil: quartos de um só lado do corredor; a planta fica comprida.".into()); }
    let veredicto = match melhor {
        Some((np, true, a)) => { linhas.push(format!("Solução recomendada: {np} piso(s), implantação de cerca de {} m².", n(a, 0))); "CABE" }
        Some((np, false, a)) => { linhas.push(format!("Só cabe com compartimentos perto do mínimo: {np} piso(s), cerca de {} m². Mostrar ao cliente as medidas reais antes de avançar.", n(a, 0))); "CABE COM CONDIÇÕES" }
        None => "NÃO CABE",
    };
    if melhor.is_none_or(|m| !m.1) && !estreito {
        for np in 1..=3u32 {
            let cabe = (1..=pr.quartos).rev().find(|&q| implantacao(&lista(pr, q), np, false) <= env.max);
            match cabe {
                Some(q) if np > pr.pisos_max => linhas.push(format!("Alternativa: com {np} pisos cabem até {q} quartos (medidas mínimas).")),
                Some(q) if q < pr.quartos => linhas.push(format!("Alternativa: com {np} piso(s) cabem até {q} quartos (medidas mínimas).")),
                _ => {}
            }
        }
        if pr.garagem > 0 {
            let sem = Programa { garagem: 0, nome: pr.nome.clone(), terreno: pr.terreno.clone(), moeda: None, ..*pr };
            if (1..=pr.pisos_max.clamp(1, 3)).any(|np| implantacao(&lista(&sem, pr.quartos), np, false) <= env.max) { linhas.push("Alternativa: estacionamento descoberto no recuo da frente em vez de garagem (confirmar se o município aceita).".into()); }
        }
    }
    // área exterior para a fossa e o sistema de infiltração
    if let Some((_, _, a)) = melhor {
        let livre = t.largura * t.profundidade - a;
        if livre < 60.0 { linhas.push(format!("Ficam {} m² livres: confirmar se há espaço para a fossa e a infiltração (1,5 m a edifícios e limites).", n(livre, 0))); }
        if let Some(c) = pr.custo_m2 {
            let area = lista(pr, pr.quartos).iter().map(|x| x.2).sum::<f64>() * BRUTA;
            let moeda = pr.moeda.as_deref().unwrap_or("MT");
            linhas.push(format!("Custo indicativo: {} m² × {} = {} {moeda}, com o custo por m² indicado por quem pediu a análise.", n(area, 0), n(c, 0), n(area * c, 0)));
            if let Some(o) = pr.orcamento { if area * c > o { linhas.push(format!("O orçamento de {} {moeda} cobre cerca de {} m²: reduzir o programa ou construir por fases.", n(o, 0), n(o / c, 0))); } }
        } else { linhas.push("Sem custo por m² não há estimativa de custo: pedir um valor local actual.".into()); }
    }
    linhas.push("Parecer preliminar. Confirmar DUAT, recuos e índices municipais, levantamento topográfico e sondagem.".into());
    Parecer { veredicto, linhas }
}

#[derive(PartialEq, PartialOrd, Clone, Copy)]
pub enum Grau { Critico, Atencao, Melhorar }
impl Grau { pub fn nome(&self) -> &'static str { match self { Grau::Critico => "CRÍTICO", Grau::Atencao => "ATENÇÃO", Grau::Melhorar => "A MELHORAR" } } }
pub struct Achado { pub grau: Grau, pub area: &'static str, pub texto: String }

/// Normal exterior de cada lado, nos eixos do projecto.
fn normal(lado: &str) -> (f64, f64) { match lado { "frente" => (0.0, -1.0), "fundo" => (0.0, 1.0), "esq" => (-1.0, 0.0), _ => (1.0, 0.0) } }
fn sobrepoe(a: &Divisao, b: &Divisao) -> bool { a.x < b.x + b.l && b.x < a.x + a.l && a.y < b.y + b.p && b.y < a.y + a.p }

pub fn criticar(p: &Projecto, e: &Estrutura, sitio: Option<&Sitio>) -> Vec<Achado> {
    let mut r: Vec<Achado> = Vec::new();
    let mut ap = |grau, area, texto: String| r.push(Achado { grau, area, texto });
    let pisos = p.pisos_todos();
    let t = &p.terreno;
    let (mut fechada_m2, mut corredor_m2) = (0.0, 0.0);
    for q in &pisos {
        let achar = |id: &str| q.divisoes.iter().find(|d| d.id == id);
        for d in &q.divisoes {
            if d.tipo == "varanda" { continue; }
            fechada_m2 += d.l * d.p;
            if d.tipo == "corredor" { corredor_m2 += d.l * d.p; continue; }
            let (l, pr) = (d.l - PAREDE, d.p - PAREDE);
            if d.tipo != "escada" && l.max(pr) / l.min(pr) > 2.2 { ap(Grau::Melhorar, "Arquitectura", format!("{}: {} × {} m é muito alongado para mobilar.", d.nome, n(l, 2), n(pr, 2))); }
            if d.tipo == "quarto" && l.min(pr) < 2.6 { ap(Grau::Atencao, "Arquitectura", format!("{}: {} m de menor largura; cama de casal com passagem dos dois lados pede 2,60 m.", d.nome, n(l.min(pr), 2))); }
            if d.tipo == "quarto" || d.tipo == "sala" {
                let mut lados: Vec<&str> = q.janelas.iter().filter(|j| j.de == d.id).map(|j| j.lado.as_str()).collect();
                lados.sort(); lados.dedup();
                if lados.len() == 1 { ap(Grau::Melhorar, "Conforto", format!("{}: janelas numa só parede; sem ventilação cruzada. Prever bandeira sobre a porta ou segundo vão.", d.nome)); }
            }
        }
        for porta in &q.portas {
            let (Some(a), Some(b)) = (achar(&porta.de), achar(&porta.para)) else { continue };
            let tipos = [a.tipo.as_str(), b.tipo.as_str()];
            if tipos.contains(&"wc") && (tipos.contains(&"cozinha") || tipos.contains(&"sala")) { ap(Grau::Atencao, "Arquitectura", format!("{} abre directamente para {}: prever antecâmara ou mudar a porta.", if a.tipo == "wc" { &a.nome } else { &b.nome }, if a.tipo == "wc" { &b.nome } else { &a.nome })); }
            if tipos == ["quarto", "quarto"] { ap(Grau::Atencao, "Arquitectura", format!("{} e {} comunicam entre si: um deles perde privacidade.", a.nome, b.nome)); }
        }
    }
    if fechada_m2 > 0.0 && corredor_m2 / fechada_m2 > 0.12 { ap(Grau::Melhorar, "Arquitectura", format!("Corredores ocupam {} % da área fechada (bom abaixo de 12 %).", n(100.0 * corredor_m2 / fechada_m2, 0))); }
    for k in 1..pisos.len() {
        for d in pisos[k].divisoes.iter().filter(|d| d.tipo == "wc") {
            if !pisos[k - 1].divisoes.iter().any(|o| (o.tipo == "wc" || o.tipo == "cozinha") && sobrepoe(d, o)) {
                ap(Grau::Atencao, "Instalações", format!("{} ({k}.º andar) não fica sobre uma zona húmida: o esgoto atravessa um compartimento seco; prever courette.", d.nome));
            }
        }
    }
    match sitio {
        None => ap(Grau::Atencao, "Terreno", "Sem coordenadas: norte, sol e vizinhança desconhecidos.".into()),
        Some(s) => {
            let oeste = (-s.norte.1, s.norte.0);
            for q in &pisos { for j in &q.janelas {
                let m = normal(&j.lado);
                if j.largura >= 1.2 && m.0 * oeste.0 + m.1 * oeste.1 > 0.7 {
                    if let Some(d) = q.divisoes.iter().find(|d| d.id == j.de && (d.tipo == "quarto" || d.tipo == "sala")) { ap(Grau::Atencao, "Conforto", format!("{}: janela de {} m virada a poente; prever pala, ripado ou árvore.", d.nome, n(j.largura, 2))); }
                }
            } }
        }
    }
    match p.clima.lencol_m {
        None => ap(Grau::Atencao, "Terreno", "Nível do lençol freático desconhecido: medir antes de decidir fossa, poços absorventes e fundações.".into()),
        Some(z) if z < 2.0 => ap(Grau::Critico, "Terreno", format!("Lençol freático a {} m: os poços absorventes desenhados não servem; rever esgotos e fundações.", n(z, 1))),
        Some(z) if z < 4.5 => ap(Grau::Atencao, "Terreno", format!("Lençol freático a {} m: garantir 1,5 m entre o fundo do poço absorvente e a água, ou usar valas.", n(z, 1))),
        _ => {}
    }
    // terreno e fundações
    let ys: Vec<(f64, f64)> = p.todas_divisoes().map(|d| (d.y, d.y + d.p)).collect();
    let (y0, y1) = ys.iter().fold((f64::MAX, f64::MIN), |a, b| (a.0.min(b.0), a.1.max(b.1)));
    let (frente, fundo) = (p.casa.y + y0, t.profundidade - p.casa.y - y1);
    if frente.max(fundo) < 4.0 { ap(Grau::Critico, "Terreno", format!("Livre à frente {} m e atrás {} m: não há lugar evidente para fossa e infiltração a 1,5 m de edifícios e limites.", n(frente, 1), n(fundo, 1))); }
    let fora = e.pilares.iter().filter(|c| { let (x, y, m) = (p.casa.x + c.x, p.casa.y + c.y, c.sapata / 2.0); x - m < 0.0 || x + m > t.largura || y - m < 0.0 || y + m > t.profundidade }).count();
    if fora > 0 { ap(Grau::Critico, "Estrutura", format!("{fora} sapata(s) ultrapassam o limite do terreno: usar sapatas excêntricas com viga de equilíbrio.")); }
    if p.estrutura.sigma_adm_kpa.is_some() { ap(Grau::Atencao, "Estrutura", format!("Tensão do solo de {} kPa indicada no projecto: juntar o relatório de sondagem que a justifica.", n(e.solo, 0))); }
    if p.estrutura.sigma_adm_kpa.is_none() { ap(Grau::Critico, "Estrutura", format!("Tensão do solo de {} kPa é presumida: sondagem ou poço de inspecção antes de construir.", n(e.solo, 0))); }
    let area_sapatas: f64 = e.pilares.iter().filter(|c| c.conj.is_none()).map(|c| c.sapata * c.sapata).sum::<f64>() + e.conjuntas.iter().map(|c| (c.x1 - c.x0) * (c.y1 - c.y0)).sum::<f64>();
    let implantada: f64 = pisos[0].divisoes.iter().filter(|d| d.tipo != "varanda").map(|d| d.l * d.p).sum();
    if area_sapatas > 0.4 * implantada { ap(Grau::Atencao, "Estrutura", format!("As sapatas ocupam {} % da implantação: comparar com ensoleiramento geral.", n(100.0 * area_sapatas / implantada, 0))); }
    let longas = e.vigas.iter().filter(|v| v.vao > 5.0).count();
    if longas > 0 { ap(Grau::Atencao, "Estrutura", format!("{longas} viga(s) com vão acima de 5 m: verificar flecha em obra e considerar um pilar intermédio.")); }
    let mut vistos: Vec<&String> = Vec::new();
    for a in &e.alertas { if !vistos.contains(&a) { vistos.push(a); ap(if a.contains("não verifica") { Grau::Critico } else { Grau::Atencao }, "Estrutura", a.clone()); } }
    ap(Grau::Atencao, "Estrutura", "Sismo e vento por forças estáticas em pórticos planos, sem análise dinâmica: em zona de ciclone ou sísmica o engenheiro tem de confirmar.".into());
    ap(Grau::Melhorar, "Terreno", format!("Ocupação do solo {} %: confirmar o índice máximo no município.", n(100.0 * implantada / (t.largura * t.profundidade), 0)));
    r.sort_by(|a, b| a.grau.partial_cmp(&b.grau).unwrap());
    r
}

pub fn folhas(p: &Projecto, e: &Estrutura, sitio: Option<&Sitio>) -> Vec<Pagina> {
    let a = criticar(p, e, sitio);
    let mut x = Texto::novo();
    x.titulo("1. Parecer");
    let criticos = a.iter().filter(|a| a.grau == Grau::Critico).count();
    x.p(&if criticos > 0 { format!("Há {criticos} ponto(s) crítico(s) a resolver antes de este projecto poder servir de base à obra.") } else { "Sem pontos críticos detectados. A análise é automática e não substitui a revisão de um arquitecto e de um engenheiro.".to_string() });
    let mut sec = 1;
    for grau in [Grau::Critico, Grau::Atencao, Grau::Melhorar] {
        let do_grau: Vec<&Achado> = a.iter().filter(|a| a.grau == grau).collect();
        if do_grau.is_empty() { continue; }
        sec += 1;
        x.titulo(&format!("{sec}. {}", grau.nome()));
        for f in do_grau { x.p(&format!("· {}: {}", f.area, f.texto)); }
    }
    x.titulo(&format!("{}. A confirmar no local", sec + 1));
    for t in ["DUAT, licença municipal, recuos e índices.", "Levantamento topográfico com cotas e cota de cheia.", "Sondagem, nível freático e ensaio de infiltração.",
        "Ligação e pressão de água (rede ou furo).", "Ligação e potência disponível na EDM.", "Orçamento do cliente e custo local actual por m²."] { x.p(&format!("· {t}")); }
    x.paginas("AC", "Análise crítica", "Análise")
}
