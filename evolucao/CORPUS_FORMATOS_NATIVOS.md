# Corpus externo fixado — não inclui ficheiros de clientes
## Revit 2019 original
Fonte: https://github.com/DrunkOnJava/rvt-rs/tree/1778255ea91bceffb3405e862195b1f26b11435e/corpus/original-walls-2019
Copyright 2026 WallanceLee, Apache-2.0. O README e os sidecars confirmam redistribuição pública, autoria original e gravação/reabertura em Revit 2019. Cada modelo contém seis paredes; o IFC do próprio Revit é referência de classificação e geometria. As variantes mantêm a geometria geral, mas mudam tipos/funções/parâmetros; não são uma experiência de uma única variável.
O workflow descarrega apenas as quatro amostras públicas fixadas por SHA256, verifica tamanho e hash e executa comparação por streams e leitor RVT. Não publica automaticamente os binários de origem em artifacts. A contagem das paredes é observada; se diferir da referência, o relatório marca lacuna, não inventa correspondência.
## PLN
O componente cadmpeg-codec-pln 0.7.18 (Apache-2.0) inspecciona ROF FDB, BL, super-blocos e metadados dentro dos limites do backend. Nesta etapa o teste próprio usa uma fixture sintética de contentor, não uma amostra gravada pelo Archicad. O leitor não descodifica a base de dados de elementos do Archicad.
Fonte: https://github.com/cadmpeg/cadmpeg/tree/5b5bbcf2ee02f82b4c6863ee82e824d760bb3073/crates/cadmpeg-codec-pln
## CYPE
Sem corpus nativo autorizado ou especificação suficiente nesta etapa; não assume ZIP nem CFB por extensão. A investigação continua pelo inventário de contentores e amostras controladas.
## Executar
`cargo run --manifest-path crates/planta-native-probe/Cargo.toml -- pln amostra.pln`
`cargo run --manifest-path crates/planta-native-probe/Cargo.toml -- rvt amostra.rvt`
Componente independente em Rust para não afectar o motor estável. Antes de aceitar dados reais externos, executar isoladamente e rever licenças/limites. Os relatórios podem conter metadados internos; não os publicar sem autorização.
