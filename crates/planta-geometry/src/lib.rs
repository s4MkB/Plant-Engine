//! Interface independente para o módulo geométrico original do PLANTA Engine.
#[derive(Clone, Debug)]
pub struct Divisao {
    pub id: String,
    pub nome: String,
    pub tipo: String,
    pub x: f64,
    pub y: f64,
    pub l: f64,
    pub p: f64,
}
mod geometria_v2;
/// Área de um compartimento não coberta pela união de rectângulos inferiores, em m².
/// None indica dados geométricos inválidos. Não verifica resistência estrutural.
pub fn area_sem_cobertura(d: &Divisao, piso_inferior: &[Divisao]) -> Option<f64> {
    geometria_v2::area_sem_cobertura(d, piso_inferior)
}
