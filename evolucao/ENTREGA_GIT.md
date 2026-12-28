# Entrega Git

- Preservado o projecto original e a correcção de cobertura geométrica.
- Implementado `src/layout.rs`, comando `conceber` e quatro testes unitários. O modelo permanece rectangular e de um piso.
- Criados workflows de compilação/testes/renderização e de aquisição upstream. Não executados neste ambiente.
- Nenhuma fonte externa nova foi clonada: DNS indisponível; o conector GitHub retornou 404 na leitura de Cargo.toml do PlanScript. Não confundir referências e scripts com integração.
- O conector disponibiliza contas s4MkB e DercioPiade258, mas não expõe criação de repositório; não se modificou qualquer repositório existente.
- Para publicação: criar repositório vazio na conta pretendida, com revisão de licença e de material externo; ou usar `scripts/publicar.sh` com GitHub CLI autenticada. O script cria inicialmente privado para revisão de direitos. Depois da revisão pode ser tornado público pelo proprietário.
- Para recuperar histórico local: `git clone PLANTA_Engine.bundle planta-engine`.
