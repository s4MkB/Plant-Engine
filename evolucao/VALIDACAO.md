# Plano de verificação e testes

## Compilação
No cloud: `rustc -Vv`, `cargo -V`, `cargo test --locked`, `cargo build --locked --release`, `cargo clippy --locked --all-targets` (registar avisos em vez de tratar todos os avisos legados como erros inicialmente). Guardar SO, toolchain, lock, hash das fontes e logs. Executar `cargo run --locked -- exemplos/t3.json /tmp/planta-t3` e os restantes exemplos segundo COMO_USAR.md; conferir resultados e saídas de erro esperados. Nenhum destes comandos foi executado neste ambiente por ausência de Rust.

## Casos mínimos
- Geometria: área 100 m² coberta por dois rectângulos; faixa vazia de 0,4 × 10 m, não detectada pela amostra antiga; cobertura sobreposta sem contagem dupla; alvo sem cobertura; cobertura maior que alvo; dimensões inválidas. Seis testes em geometria_v2.rs.
- Polígonos: L, U, furo central, contacto de canto, face oblíqua, auto-intersecção, anéis duplicados, terreno côncavo, recuo que elimina área edificável, rot/translação e propriedades com tolerância explícita.
- Programa: T1, T2, T3, T4, T5, lotes estreitos e irregulares; um caso deliberadamente inviável; entradas não finitas, portas inconsistentes, janelas bloqueadas; saída sem LLM; mesmo seed/versão gera mesmo resultado quando configurado determinístico.
- Solver: taxa de soluções válidas entre instâncias, tempo p50/p95, pico de RAM, violações duras zero nas soluções aceites, diversidade geométrica/grafos, custos suaves normalizados, distinguir inviabilidade de timeout. Usar treino/calibração separado de avaliação, evitar variantes da mesma planta nos dois conjuntos.
- Estrutura: consola com carga pontual (M=FL; δ=FL³/3EI), viga biapoiada com carga uniforme (Mmax=qL²/8; δmax=5qL⁴/384EI), pórtico, estabilidade, equilíbrio de forças e reacções; convergência de malha e comparação de envelopes. Erro alvo inicial <=1% em exemplos lineares analíticos com hipóteses idênticas, não tolerância normativa.
- Água: conservação de massa, perda de carga, pressão mínima e máxima sob condições de fronteira idênticas; EPANET como comparação para pressão. Esgoto e águas pluviais exigem solver e regras próprios.
- Electricidade: cálculos de casos manuais de queda de tensão e curto, ampacidade segundo instalação e coordenação de protecções, continuidade do PE/terra e dados da alimentação. Não inferir aprovação pela rede apenas de desenhos.
- GIS: CRS/UTM comparado com PROJ, ida e volta, zonas/hemisférios, limite 180°, erro posicional e metadados; parcela real não é bbox.
- IFC: STEP e esquema, entidades/relações, GUID únicos entre projectos, round-trip, propriedades obrigatórias IDS; abrir em visualizador independente. https://technical.buildingsmart.org/standards/ifc/ifc-schema-specifications/ ; https://www.buildingsmart.org/users/services/validation-service/ ; https://www.buildingsmart.org/Standards/Bsi-Standards/Information-Delivery-Specification-Ids/ .
- Desenho: medir cotas em mm a 1:50/1:100, exportação DXF, comparação vectorial e visual, espessuras, legenda, cortes correspondentes, carimbo preliminar.
- Cloud: rejeitar XML/JSON extremos, paths externos, ficheiros enormes, timeout, fuga entre tenants e conversores comprometidos; logs sem dados desnecessários.

Critério de promoção: testes executados, validação independente, revisão de código, licença compatível, documentação dos casos que ainda falham, revisão técnica por profissionais habilitados para uso executivo. Nenhum mock deve passar por resultado empírico.
