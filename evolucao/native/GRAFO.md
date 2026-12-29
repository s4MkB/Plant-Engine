# Identidade, relações e edição de vãos | 29 de Dezembro de 2026

Extensão experimental de 45065e2. A matriz e as origens em [README](README.md) continuam aplicáveis com os resultados abaixo. [Recibos](graph.json) incluem hashes dos originais, saídas, membros CYP e índices. Os grafos completos contêm dados do projecto e são gerados apenas localmente.

## Archicad 28

| Amostra | Registos reserializados | Paredes com piso único | Vãos associados | Paredes modeladas | Vãos recortados | Ligações internas | Destinos fora da selecção, com repetição |
|---|---:|---:|---:|---:|---:|---:|---:|
| INT | 966 | 120 | 70 | 119 | 70 | 1246 | 5210 |
| USA | 987 | 130 | 70 | 127 | 69 | 1536 | 5531 |

Sobre cada carga BL seleccionada já descomprimida, o código reescreve GUID em ordem de ficheiro, comprimentos little-endian e associações simples ou vectoriais (17/18 e 1/2 em decimal). Exige igualdade de bytes. Conserva os bytes 16 a 34, o corpo específico de classe salvo campos editados, prefixo das associações e cauda após terminador. Isto permite preservar vigas, lajes, pilares, escadas e outros registos seleccionados sem conhecer todos os respectivos parâmetros. Não cria instâncias. A selecção exclui classes desconhecidas. O índice inverso é externo e não substitui índices persistentes do Archicad.

O modelo local usa prismas centrados no eixo e subtrai a união dos rectângulos de abertura por faixas. A origem vertical é local. As omissões e motivos constam nos recibos. Não resolve ligações entre paredes, materiais compostos, cortes, vistas, bibliotecas GDL ou caches de apresentação. Posição dos campos inferida do perfil Open BIM Suite e das amostras. Nenhuma medição confirmada no Archicad.

Em cópias independentes do INT, reduzir 62,5 mm na porta e na janela aumentou os volumes calculados em 0,040500 e 0,0284375 m³ respectivamente. A reposição de cada largura recuperou o ficheiro original byte a byte. Duas outras janelas de 0,9 m (GUID d61c787ee5921e4a948315d8bd4d95f0 e e7931198975799489e3efab4ec1762ad) foram recusadas por alinhamento de grupo desconhecido. A recompressão precisa caber no espaço original. Não extrapolar para os restantes vãos, para USA ou para versões 20–27 e 29–30.

## Revit e CYPE

O índice RVT confere ElementId e UniqueId e regista entradas de piso, vista, família, proprietário, fases e opção recuperadas por rvt-rs. Em três pares com Mark alterado, as duas impressões digitais mantiveram-se iguais (2019 parede, 2148 identidades, 2020 janela, 2359, 2024 arquitectura, 8288). Terrenos 2024 e 2026 apenas lidos. A leitura parcial não permite concluir que todas as dependências foram identificadas. Faltam alocação persistente, criação de objectos, regeneração e validação no Revit.

Sete CYP IFC Builder 2025.b conservaram o conteúdo descomprimido. O inventário inclui tamanho, tipo e hashes por membro. Nenhum contém C3E. A tentativa de obter a obra de formação da Top Informática devolveu HTTP 503. Continua por determinar, com pares estruturais controlados antes e depois do cálculo, a organização dos registos C3E/C3P, as chaves de correspondência com DAT e RES, os índices de resultados e as regras de invalidação após modificar uma carga. O escritor recusa esse perfil. Fundações, armaduras, cargas, instalações, classificações e criação integral de vistas e configurações continuam sem escrita autónoma comprovada nos três produtos.

## Reprodução em Linux

Usar directórios de saída novos. Os caminhos dos originais são locais. Os comandos de compilação com Cargo estão no README. Nesta entrega o laboratório foi religado com rustc 1.101.0 e dependências pré-compiladas da compilação anterior. O executável principal permanece o da entrega anterior. Windows x64 apenas compilado. Sem aplicação comercial disponível para confirmar abertura, edição, gravação ou reabertura.

```sh
planta-native-probe pln-graph "$PLANTA_INT" mapa
planta-native-probe pln-width "$PLANTA_INT" 7625b0dfe2e22247afabb72ffb87a74e 1 0.9375 porta
planta-native-probe pln-width porta/vao.experimental.pln 7625b0dfe2e22247afabb72ffb87a74e 0.9375 1 volta
cmp "$PLANTA_INT" volta/vao.experimental.pln
planta-native-probe rvt-graph "$PLANTA_WALLS" indices
# Definir e exportar PLANTA_INT e PLANTA_WALLS para as amostras INT e walls-2019-function.rvt
cargo test --locked --manifest-path crates/planta-native-probe/Cargo.toml --test native_cli -- --include-ignored
```
