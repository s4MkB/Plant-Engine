//! Grava cada folha em SVG, PNG e PDF.
use std::path::Path;
use std::sync::Arc;
use svg2pdf::usvg;

pub type R = Result<(), Box<dyn std::error::Error>>;

pub fn fontes() -> Arc<usvg::fontdb::Database> {
    let mut db = usvg::fontdb::Database::new();
    db.load_system_fonts();
    Arc::new(db)
}

pub fn folha(fontes: &Arc<usvg::fontdb::Database>, pasta: &Path, nome: &str, svg: &str, zoom: f32) -> R {
    gravar(fontes, pasta, nome, svg, zoom, f32::INFINITY)
}

pub fn folha_opcoes(pasta: &Path, svg: &str) -> R {
    // Conservar o detalhe vectorial em SVG/PDF e limitar a memória da pré-visualização.
    gravar(&fontes(), pasta, "Opcoes", svg, 1.0, 4096.0)
}

fn gravar(fontes: &Arc<usvg::fontdb::Database>, pasta: &Path, nome: &str, svg: &str, zoom: f32, lado_max: f32) -> R {
    std::fs::write(pasta.join(format!("{nome}.svg")), svg)?;
    let mut op = usvg::Options::default();
    op.fontdb = fontes.clone();
    let arvore = usvg::Tree::from_str(svg, &op)?;
    let pdf = svg2pdf::to_pdf(&arvore, svg2pdf::ConversionOptions::default(), svg2pdf::PageOptions::default()).map_err(|e| format!("pdf: {e}"))?;
    std::fs::write(pasta.join(format!("{nome}.pdf")), pdf)?;
    // PNG a partir da mesma árvore
    let tam = arvore.size();
    let zoom = zoom.min(lado_max / tam.width().max(tam.height()));
    let mut pm = resvg::tiny_skia::Pixmap::new((tam.width() * zoom).max(1.0) as u32, (tam.height() * zoom).max(1.0) as u32).ok_or("imagem vazia")?;
    resvg::render(&arvore, resvg::tiny_skia::Transform::from_scale(zoom, zoom), &mut pm.as_mut());
    pm.save_png(pasta.join(format!("{nome}.png")))?;
    Ok(())
}
