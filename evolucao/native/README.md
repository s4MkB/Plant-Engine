# PLANTA • Escrita experimental de registos nativos

**V3** Consulte [resultados e limites actuais](v3/README.md). A matriz abaixo documenta a fase anterior.

Veja também [edição de vãos, geometria local e índices RVT](GRAFO.md).

Ensaio de 29 de Dezembro de 2026. Cada operação exige uma origem e um directório de saída inexistente. Não há criação autónoma de uma base de dados de projecto. As extensões experimentais servem para ensaio em cópias descartáveis. Nunca usar os resultados para obra, cálculo ou substituição do original.

## Matriz de compatibilidade anterior à V3

| Produto e versão | O que foi observado | Escrita relida pelo laboratório | Projecto novo ou abertura oficial |
|---|---|---|---|
| Archicad 20, 21, 22, 23 | sem amostra verificada | sem prova | sem prova |
| Archicad 24, 25, 26, 27 | referências de leitura externas | sem prova local | sem prova |
| Archicad 28 INT | 13 407 BL, 33 grupos, 966 registos seleccionados, 6 payloads por ler | nome de piso, ID de parede e viga, extremo XY de parede | sem prova |
| Archicad 28 USA | 40 545 BL, 8 payloads por ler | nome de piso | sem prova |
| Archicad 29 e 30 | sem amostra verificada | sem prova | sem prova |
| Revit 2019 | dois pares IFC, seis paredes em cada | Mark de duas paredes, uma por projecto | sem prova |
| Revit 2020 | quartos, portas e janelas | Mark de parede, porta e janela | sem prova |
| Revit 2021 a 2023 | sem ensaio de escrita | sem prova | sem prova |
| Revit 2024 | arquitectura, estrutura, escadas, terreno | Mark da porta 423107 da arquitectura | sem prova |
| Revit 2025 e 2027 | sem ensaio de escrita | sem prova | sem prova |
| Revit 2026 | inventário de terreno, 2443 elementos lidos | sem prova | sem prova |
| IFC Builder 2025.b | sete CYP, dois ou três membros | reserialização e gzip com igualdade interna | sem prova |
| CYPECAD, todas as versões | inventário de directórios e diferenças | C3E, C3P, DAT, RES e CYP estrutural por implementar | sem prova |

Os números das versões aceites por nativo preparar identificam o destino de uma conversão externa. Não são uma declaração de compatibilidade. O leitor ROF identifica o perfil binário e não autentica a versão do produto. Usar só as combinações acima. O executável de investigação pode revelar nomes e parâmetros. Tratar relatórios integrais como privados.

## Reprodução

Compilar na raiz com Rust 1.101.0. As dependências são fixadas nos dois Cargo.lock. Usar um processo de compilação no laboratório se a memória for limitada. Os ensaios correram em Linux x86-64. Os executáveis Windows x64 foram compilados com MinGW e inspeccionados como PE, sem execução Windows. O laboratório usa o perfil dev sem símbolos de depuração. O motor usa release com DWG. Não há IA, rede ou SDK comercial na execução das novas operações.

```sh
cargo test --locked --features dwg
cargo build --locked --release --features dwg
cargo build -j1 --locked --manifest-path crates/planta-native-probe/Cargo.toml
cargo test -j1 --locked --manifest-path crates/planta-native-probe/Cargo.toml
target/release/planta entregar exemplos/t3_contexto_mz.json T3 20 2024 2024.f
target/release/planta entregar verificar T3
export PATH="$PWD/crates/planta-native-probe/target/debug:$PATH"
planta-native-probe records fragments T3/Projecto Fragments
```

Para os exemplos seguintes, colocar o executável no PATH. Usar os ficheiros das fontes indicadas no fim com os nomes locais abaixo e verificar SHA-256 em evidence.json. Os comandos são independentes. O teste com a variável PLANTA_WALLS também reverte a alteração de Mark e verifica recusa de directório existente.

```sh
export PLANTA_WALLS="$PWD/walls-2019-function.rvt"
cargo test -j1 --locked --manifest-path crates/planta-native-probe/Cargo.toml --test native_cli -- --include-ignored
planta-native-probe rvt-marks walls-2019-function.rvt
planta-native-probe rvt-mark walls-2019-function.rvt 2461 F1-South-Exterior MZ-South-Exterior r1
planta-native-probe rvt-compare-ifc r1/marca.experimental.rvt walls-2019-function.ifc
planta-native-probe rvt-mark re612-door-window.rvt 3540 RE612-D-A MZ612-D-A porta
planta-native-probe rvt-mark re612-door-window.rvt 5417 RE612-W-A MZ612-W-A janela
planta-native-probe rvt-mark racbasicsampleproject.rvt 423107 201A MZ01 r24
planta-native-probe pln-index ac28.pln
planta-native-probe pln-compare-ifc ac28.pln ac28.ifc
planta-native-probe pln-id ac28.pln 990e8c72e6db204ea5cc66a0e54b612d "First Floor" "Piso Terreo" piso
planta-native-probe pln-id ac28.pln 03be8e5745d8744ba3ece5fccb3d3ab8 "SW - 131" "SW - 13X" parede
planta-native-probe pln-id ac28.pln c5f4bd82402d174089f84737e123f46f "BMR - 006" "BMR - 00X" viga
planta-native-probe pln-wall-end ac28.pln 26249bc93d860542ae0f51cfad5575b6 "SW - 068" 2.7410678676803593 3.4851039602884435 eixo
planta-native-probe cyp-inspect casa.cyp
planta-native-probe cyp-repack casa.cyp recomposto
```

## Resultados e limites de engenharia

* Base de 140 ficheiros versionados e 11 branches originais. A revisão 0e7e726 prolonga main 485cbfe e incorpora d24e6ce de dev/rust-native-readers. A comparação com 7370c63 confirmou o mesmo src/ifc.rs e alterações posteriores em nativos.rs. Mantiveram-se o coordenador externo, os leitores antigos, o desenho, o cálculo, as normas e a estrutura de dois pacotes Rust. Ensaios históricos [2019](https://github.com/s4MkB/Plant-Engine/actions/runs/52379129710) e [2024 / 28](https://github.com/s4MkB/Plant-Engine/actions/runs/52384379134). Verificados os hashes dos dois artefactos. A entrada de 696 bytes era AppleDouble. O script passou a ignorá-la e a admitir parênteses no nome CYP. O script de aquisição revisto foi verificado sintacticamente. As amostras foram extraídas separadamente.
* Linux passou 102 testes do motor, 24 unitários do laboratório e três de integração. A compilação simultânea inicial excedeu a memória. A compilação sequencial sem depuração terminou. A última bateria unitária foi ligada com rustc e as dependências compiladas pelo Cargo. O T3 passou a verificação de 100 ficheiros e gerou 71 fragmentos. A verificação não aprova o dimensionamento nem preenche o carimbo.
* PLN. O leitor próprio percorre BL de 16 bytes e grupos QuickLZ, registos 0x84, máscara 0x85 e compressão 0x86. Usa GUID em ordem do ficheiro, separa dados de associações e guarda hashes. A escrita conserva a largura, testa literais e volta a descomprimir. A alteração do eixo SW - 068 de 0,503449549 para 0,565949549 m mudou dois bytes a partir do offset 24259896. Uma tentativa de 100 mm exigia um alinhamento de grupo fora do perfil e foi recusada. A verificação exclui vãos reconhecidos e extremos coincidentes a menos de 1 mm. Não detecta todas as restrições, intersecções, referências externas, caches ou ligações. Não recalcula índices globais, vistas ou quantidades. Os campos de ID de parede e viga são identificados por heurísticas. A leitura posterior pelo cadmpeg só verifica o contentor.
* IFC dos dois Archicad. Comparação por Tag GUID, nome, origem XY a 1 mm e perpendicularidade do eixo à direcção X local do IFC com tolerância normalizada de 0,00001, sem distinguir sentido. O perfil STEP aceita linhas simples e colocações verticais explícitas. INT em mm, 27 de 27 correspondências para 33 registos PLN. USA em polegadas, 38 de 38 para 39 registos. A causa das sete diferenças permanece aberta. Não se compararam volumes, extremos finais, Z ou materiais. Os IFC não foram produzidos após a alteração.
* RVT. A escrita restringe-se a Mark (-1001203), largura UTF-16 constante, códigos de 32 ou 64 bits e uma variante observada em portas de 2020. A pesquisa exige um único candidato nos membros percorridos e confirma o parâmetro pelo ElementId. Conserva o tamanho do membro gzip com FCOMMENT quando necessário e verifica CRC na releitura. A divisão em páginas mantém 64896 bytes de dados e 353 de separação. Só mudou Partitions/0 no primeiro ficheiro de 2019. Em 2024 a edição ocorreu em Partitions/14, com 8288 identidades e parâmetros recuperados de 641 elementos. O leitor é parcial. A integridade dos rodapés de página, cadeia de revisões, sincronização de tabelas e aceitação do cabeçalho gzip pelo Revit continuam desconhecidas. A segunda leitura usa o mesmo backend. Os dois modelos Autodesk tiveram três avisos de leitura cada. A igualdade das seis paredes no IFC de 2019 é só contagem.
* CYP. Sete observações do IFC Builder revelaram gzip, palavras little-endian 3 e 1, texto UTF-16LE precedido por u32 em bytes, código opaco 120003 e contagem u32. Cada membro apresenta comprimento u64, nome prefixado e bytes opacos. A recomposição preserva os dados e caminhos internos sem os materializar no disco. A igualdade foi reconfirmada com outro descompressor. A página de material CYPECAD indicada no manual devolveu HTTP 503. A pesquisa pública no GitHub e GitLab não forneceu pares estruturais licenciados para este ensaio. Falta determinar a correspondência entre obra, pisos, secções, vínculos e resultados, a serialização C3E e as dependências entre ficheiros. Não inferir compatibilidade estrutural a partir de CBIM.
* Em todas as versões falta criar de raiz paredes, portas, janelas, pilares, vigas, lajes, fundações, armaduras, escadas, coberturas, materiais, secções, pisos, espaços, cargas, modelos analíticos, hidráulica, electricidade, propriedades, relações, classificações, vistas e unidades nativas. Nenhuma aplicação original estava disponível para abrir, editar, gravar e reabrir. A próxima validação requer cópias isoladas nas versões exactas, confronto de GUID, geometria e propriedades antes e depois, uma segunda edição no produto e nova abertura sem reparação.

## Fontes e reprodução do corpus

- [Twindo, Backcountry INT e USA](https://sampledata.twindo.com/twindo-sample-files) e [versões Graphisoft](https://support.graphisoft.com/hc/en-us/articles/52110796641041-Archicad-versions). Usar o PLN e o IFC do mesmo ZIP.
- [Open BIM Suite, descrição dos campos](https://github.com/OpenAEC-Foundation/open-bim-suite/tree/038e17e32f811ff2fe0e2bb1a83055433ed1a567/crates/suite-read/src/loaders/archicad), [cadmpeg](https://docs.rs/cadmpeg-codec-pln/0.7.18/cadmpeg_codec_pln/), [QuickLZ](https://crates.io/crates/quicklz/0.3.1).
- [Corpus rvt-rs](https://github.com/DrunkOnJava/rvt-rs/tree/1778255ea91bceffb3405e862195b1f26b11435e/corpus), pastas original-walls-2019, original-rooms-2020, original-door-window-2020, original-stairs-2024 e original-grounds-2024-2026. [MS-CFB](https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/53989ce4-7b05-4f8d-829b-d08d6148375b), [RFC 1952](https://www.rfc-editor.org/rfc/rfc1952), [Autodesk](https://help.autodesk.com/cloudhelp/2024/ENU/Revit-GetStarted/files/GUID-61EF2F22-3A1F-4317-B925-1E85F138BE88.htm).
- [Sete exemplos IFC Builder](https://info.cype.com/en/subject/ifc-builder-examples/), [manual CYPECAD, pp. 9–10](https://downloads2.cype.com/documentos_pt/manuais/c3dejembim_03.pdf), [ficheiros associados](https://info.cype.com/pt/produto/ficheiros-e-pastas-dos-programas/).
- [Estudo sobre perda de informação nas trocas IFC](https://doi.org/10.3390/app112311430). Fundamenta a separação entre comparação de intercâmbio e validação no software de origem.
