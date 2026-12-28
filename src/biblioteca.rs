//! Biblioteca paramétrica de janelas, portas, portões e estilos. Tudo é desenhado por código:
//! qualquer largura e altura, sem ficheiros de terceiros.
use crate::caderno::{self, linha, rect, texto, Pagina, AH, AW, AX, AY};

#[derive(Clone, Copy, PartialEq)]
pub enum Abre { Batente, Correr, Fole, Pivot, Sobe, Bascula, Projecta, Fixo, Laminas }

pub struct Tipo { pub id: &'static str, pub nome: &'static str, pub abre: Abre, pub folhas: usize, pub arco: bool, pub vidro: bool, pub util: f64, pub uso: &'static str }
const fn t(id: &'static str, nome: &'static str, abre: Abre, folhas: usize, arco: bool, vidro: bool, util: f64, uso: &'static str) -> Tipo { Tipo { id, nome, abre, folhas, arco, vidro, util, uso } }

/// `util` é a fracção do vão que abre para ventilar.
pub const JANELAS: &[Tipo] = &[
    t("correr2", "Correr, 2 folhas", Abre::Correr, 2, false, true, 0.45, "corrente e económica"),
    t("correr3", "Correr, 3 folhas", Abre::Correr, 3, false, true, 0.60, "vãos largos de sala"),
    t("batente1", "Batente, 1 folha", Abre::Batente, 1, false, true, 0.90, "vãos estreitos"),
    t("batente2", "Batente, 2 folhas", Abre::Batente, 2, false, true, 0.90, "máxima ventilação"),
    t("projectante", "Projectante", Abre::Projecta, 1, false, true, 0.50, "protege da chuva; cozinha e wc"),
    t("basculante", "Basculante", Abre::Bascula, 1, false, true, 0.30, "wc e ventilação alta"),
    t("fixa", "Fixa", Abre::Fixo, 1, false, true, 0.0, "só luz; não ventila"),
    t("persiana", "Lâminas de vidro", Abre::Laminas, 2, false, true, 0.85, "clima quente e húmido"),
    t("arco", "Batente com arco", Abre::Batente, 2, true, true, 0.75, "clássico, colonial, bizantino"),
    t("estreita", "Vertical estreita fixa e batente", Abre::Batente, 3, false, true, 0.35, "composição moderna"),
];
pub const PORTAS: &[Tipo] = &[
    t("abrir", "Abrir, 1 folha", Abre::Batente, 1, false, false, 0.95, "interior e entrada"),
    t("dupla", "Abrir, 2 folhas", Abre::Batente, 2, false, false, 0.95, "entrada principal larga"),
    t("correr", "Correr envidraçada", Abre::Correr, 2, false, true, 0.45, "sala para varanda"),
    t("correr3", "Correr, 3 folhas", Abre::Correr, 3, false, true, 0.60, "integração com o quintal"),
    t("embutida", "Correr embutida na parede", Abre::Correr, 1, false, false, 0.95, "wc e espaços apertados"),
    t("fole", "Sanfonada / camarão", Abre::Fole, 4, false, true, 0.85, "abrir a parede toda"),
    t("pivotante", "Pivotante", Abre::Pivot, 1, false, false, 0.90, "entrada moderna, 1 m ou mais"),
    t("arco", "Abrir com arco", Abre::Batente, 2, true, false, 0.90, "clássico, colonial, bizantino"),
];
pub const PORTOES: &[Tipo] = &[
    t("correr", "Portão de correr", Abre::Correr, 1, false, false, 1.0, "precisa de muro livre ao lado"),
    t("duas-folhas", "Portão de duas folhas", Abre::Batente, 2, false, false, 1.0, "precisa de espaço para abrir"),
    t("seccionado", "Seccionado de garagem", Abre::Sobe, 4, false, false, 1.0, "não ocupa o acesso"),
    t("basculante", "Basculante de garagem", Abre::Bascula, 1, false, false, 1.0, "simples"),
    t("arco", "Portão em arco", Abre::Batente, 2, true, false, 1.0, "entrada solene"),
];

pub struct Estilo {
    pub id: &'static str, pub nome: &'static str, pub janela: &'static str, pub entrada: &'static str,
    pub parede: (u8, u8, u8), pub caixilho: (u8, u8, u8), pub beiral: f64, pub organizacao: &'static str, pub fachada: &'static str,
}
pub const ESTILOS: &[Estilo] = &[
    Estilo { id: "moderno", nome: "Moderno", janela: "correr2", entrada: "abrir", parede: (236, 234, 230), caixilho: (32, 34, 38), beiral: 0.0, organizacao: "Sala, refeições e cozinha abertas e ligadas ao exterior; quartos agrupados ao fundo.", fachada: "Volumes rectos, molduras salientes, ripado de madeira e pedra." },
    Estilo { id: "minimalista", nome: "Minimalista", janela: "correr3", entrada: "pivotante", parede: (245, 245, 242), caixilho: (60, 62, 66), beiral: 0.0, organizacao: "Poucos compartimentos e grandes; circulação mínima; arrumação embutida.", fachada: "Planos lisos brancos, poucos vãos e largos, sem ornamento." },
    Estilo { id: "tropical", nome: "Tropical", janela: "persiana", entrada: "correr", parede: (238, 228, 208), caixilho: (135, 85, 50), beiral: 0.8, organizacao: "Planta estreita de um compartimento de fundo para o vento atravessar; varanda em L.", fachada: "Beirais largos, madeira, sombra em todos os vãos." },
    Estilo { id: "tradicional", nome: "Tradicional", janela: "batente2", entrada: "abrir", parede: (222, 190, 150), caixilho: (100, 60, 40), beiral: 0.6, organizacao: "Sala central com quartos à volta; varanda de entrada; cozinha ligada ao quintal.", fachada: "Simetria, cor de terra, varanda e beiral." },
    Estilo { id: "classico", nome: "Clássico / colonial", janela: "arco", entrada: "arco", parede: (240, 225, 190), caixilho: (245, 245, 242), beiral: 0.3, organizacao: "Eixo central de entrada, compartimentos simétricos, pés-direitos altos.", fachada: "Simetria rigorosa, arcos, cornija e caixilhos claros." },
    Estilo { id: "bizantino", nome: "Bizantino (inspiração)", janela: "arco", entrada: "arco", parede: (196, 128, 96), caixilho: (235, 220, 185), beiral: 0.25, organizacao: "Espaço central dominante com os restantes em cruz à volta.", fachada: "Arcos, tom de tijolo, frisos claros. Cúpulas ficam fora do cálculo do motor." },
];

pub fn estilo(id: &str) -> &'static Estilo { ESTILOS.iter().find(|e| e.id == id).unwrap_or(&ESTILOS[0]) }
/// Tipo de um vão: o pedido no projecto ou o do estilo.
pub fn tipo(porta: bool, pedido: &Option<String>, est: &str, exterior: bool, wc: bool) -> &'static Tipo {
    let tabela = if porta { PORTAS } else { JANELAS };
    let id = match pedido { Some(i) => i.as_str(), None if porta => if exterior { estilo(est).entrada } else { "abrir" }, None if wc => "basculante", None => estilo(est).janela };
    tabela.iter().find(|t| t.id == id).unwrap_or(&tabela[0])
}
pub fn existe(porta: bool, id: &str) -> bool { (if porta { PORTAS } else { JANELAS }).iter().any(|t| t.id == id) }

/// Alçado do vão num rectângulo em mm, com o canto inferior esquerdo em (x, base).
pub fn alcado(s: &mut String, ti: &Tipo, x: f64, base: f64, w: f64, h: f64) {
    let topo = base - h;
    let flecha = if ti.arco { (w / 2.0).min(h * 0.35) } else { 0.0 };
    let cor = if ti.vidro { "#e3f0fa" } else { "#eadfce" };
    if ti.arco {
        *s += &format!(r##"<path d="M{x},{base} V{} A{},{flecha} 0 0 1 {},{} V{base} Z" fill="{cor}" stroke="#000" stroke-width="0.45"/>"##, topo + flecha, w / 2.0, x + w, topo + flecha);
    } else { rect(s, x, topo, w, h, &format!(r##"fill="{cor}" stroke="#000" stroke-width="0.45""##)); }
    let n = ti.folhas.max(1) as f64;
    let (fw, meio) = (w / n, topo + h / 2.0);
    match ti.abre {
        Abre::Sobe => for k in 1..ti.folhas { let y = topo + h * k as f64 / n; linha(s, x, y, x + w, y, 0.3, "#000"); },
        Abre::Laminas => { for k in 1..10 { let y = topo + h * k as f64 / 10.0; linha(s, x, y, x + w, y, 0.2, "#345"); } linha(s, x + w / 2.0, topo, x + w / 2.0, base, 0.4, "#000"); }
        _ => for k in 1..ti.folhas { let px = x + fw * k as f64; linha(s, px, topo + if ti.arco { 0.0 } else { 0.0 }, px, base, 0.35, "#000"); },
    }
    for k in 0..ti.folhas {
        let (a, b) = (x + fw * k as f64, x + fw * (k + 1) as f64);
        let esq = k < ti.folhas.div_ceil(2);
        match ti.abre {
            Abre::Batente => { let (dobr, punho) = if esq { (a, b) } else { (b, a) }; linha(s, dobr, base, punho, meio, 0.15, "#555"); linha(s, punho, meio, dobr, topo + flecha, 0.15, "#555"); }
            Abre::Correr => { let c = (a + b) / 2.0; let d = if k % 2 == 0 { 1.0 } else { -1.0 }; linha(s, c - fw * 0.25, meio, c + fw * 0.25, meio, 0.25, "#555"); linha(s, c + d * fw * 0.25, meio, c + d * fw * 0.12, meio - 1.2, 0.25, "#555"); linha(s, c + d * fw * 0.25, meio, c + d * fw * 0.12, meio + 1.2, 0.25, "#555"); }
            Abre::Fole => { let d = if k % 2 == 0 { (a, b) } else { (b, a) }; linha(s, d.0, base, d.1, meio, 0.15, "#555"); linha(s, d.1, meio, d.0, topo, 0.15, "#555"); }
            Abre::Projecta => { linha(s, a, topo, (a + b) / 2.0, base, 0.15, "#555"); linha(s, (a + b) / 2.0, base, b, topo, 0.15, "#555"); }
            Abre::Bascula => { linha(s, a, base, (a + b) / 2.0, topo, 0.15, "#555"); linha(s, (a + b) / 2.0, topo, b, base, 0.15, "#555"); }
            Abre::Pivot => linha(s, a + fw * 0.25, topo, a + fw * 0.25, base, 0.5, "#555"),
            Abre::Fixo | Abre::Sobe | Abre::Laminas => {}
        }
    }
}

/// Folhas do caderno com todo o catálogo e o estilo escolhido.
pub fn folhas(escolhido: &str) -> Vec<Pagina> {
    let mut paginas = Vec::new();
    let mut s = String::new();
    let mut y = AY + 8.0;
    for (titulo, lista, w, h) in [("Janelas", JANELAS, 1.5, 1.2), ("Portas", PORTAS, 1.4, 2.2), ("Portões", PORTOES, 3.0, 2.2)] {
        texto(&mut s, AX + 4.0, y, titulo, 4.5, "start", true);
        let cw = (AW - 8.0) / 5.0;
        for (i, ti) in lista.iter().enumerate() {
            let (col, lin) = (i % 5, i / 5);
            let (x, base) = (AX + 4.0 + cw * col as f64, y + 36.0 + 44.0 * lin as f64);
            let k = (cw - 10.0) / w;
            let k = k.min(26.0 / h);
            alcado(&mut s, ti, x + (cw - w * k) / 2.0, base, w * k, h * k);
            texto(&mut s, x + cw / 2.0, base + 4.5, &format!("{} · {}", ti.id, ti.nome), 2.4, "middle", true);
            texto(&mut s, x + cw / 2.0, base + 8.0, ti.uso, 2.1, "middle", false);
        }
        y += 8.0 + 44.0 * lista.len().div_ceil(5) as f64;
    }
    debug_assert!(y < AY + AH + 20.0);
    paginas.push(Pagina { codigo: "B-01".into(), titulo: "Biblioteca de vãos e portões".into(), especialidade: "Arquitectura", escala: "sem escala".into(), corpo: s });
    let mut s = String::new();
    let mut y = AY + 10.0;
    for e in ESTILOS {
        texto(&mut s, AX + 4.0, y, &format!("{}{}", e.nome, if e.id == estilo(escolhido).id { "  ◄ estilo deste projecto" } else { "" }), 4.0, "start", true);
        for (c, dx) in [(e.parede, 0.0), (e.caixilho, 12.0)] { rect(&mut s, AX + AW - 30.0 + dx, y - 4.0, 10.0, 6.0, &format!(r##"fill="rgb({},{},{})" stroke="#000" stroke-width="0.2""##, c.0, c.1, c.2)); }
        y += 5.0;
        for l in [format!("Planta: {}", e.organizacao), format!("Fachada: {}", e.fachada), format!("Janela: {} · entrada: {} · beiral: {} m", e.janela, e.entrada, e.beiral)] {
            for l in caderno::quebrar(&l, 190) { texto(&mut s, AX + 6.0, y, &l, 2.7, "start", false); y += 3.8; }
        }
        y += 5.0;
    }
    paginas.push(Pagina { codigo: "B-02".into(), titulo: "Estilos arquitectónicos".into(), especialidade: "Arquitectura", escala: "sem escala".into(), corpo: s });
    paginas
}

/// Catálogo em texto, para o modelo de linguagem escolher.
pub fn catalogo() -> String {
    let mut s = String::new();
    for (n, l) in [("janelas", JANELAS), ("portas", PORTAS), ("portoes", PORTOES)] { for t in l { s += &format!("{n}: {} — {} ({})\n", t.id, t.nome, t.uso); } }
    for e in ESTILOS { s += &format!("estilo: {} — planta: {} fachada: {}\n", e.id, e.organizacao, e.fachada); }
    s
}
