# PLANTA — evolução experimental 0.1 (28-12-2026)

Este pacote preserva o motor enviado e acrescenta uma primeira correcção geométrica, seis testes Rust novos, um plano de investigação, matriz de requisitos e mecanismo de aquisição de fontes. Não representa um produto validado, nem substitui revisão por arquitecto/engenheiro. Não foi possível compilar neste ambiente: não existem cargo/rustc e git não conseguiu resolver github.com. Não há bibliotecas externas novas incorporadas. Os comandos de aquisição são para o ambiente cloud do utilizador; não executam código de terceiros.

## Começar
1. Criar um ramo próprio a partir do projecto actual. Comparar `src/main.rs` e acrescentar `src/geometria_v2.rs`; preservar o restante trabalho mais recente do utilizador.
2. Executar `cargo test --locked`, `cargo build --locked --release` e executar todos os exemplos válidos; rever os testes negativos. Ver `VALIDACAO.md`.
3. Ler `MATRIZ.md`, `ARQUITECTURA.md`, `FONTES.tsv` e `AUDITORIA.md`.
4. Obter código para revisão com `bash scripts/obter_fontes.sh planscript geo ioverlay rstar dxf`. Cada clone recebe um SHA registado em `upstream/fontes.lock.tsv`; o primeiro SHA é observado no cloud, não pré-validado. Não adicionar automaticamente estas fontes ao Cargo. Rever licença e dependências por revisão antes de integração.
5. Começar a migração com adaptadores de compatibilidade e comparação de resultados. Não substituir módulos estruturais sem ensaios independentes.

O ficheiro ZIP original não foi alterado. A cópia mantém `Cargo.toml` e `Cargo.lock` originais. O módulo acrescentado só trata rectângulos do modelo legado: não é ainda um kernel poligonal completo. Tolerância de cobertura de 1e-6 m² é um parâmetro numérico experimental, não uma regra legal.
