# PLANTA Engine

Motor de projecto residencial em Rust: geração determinística, validação geométrica, documentação, especialidades e exportação BIM. Desenvolvimento activo; não certificado para execução de obras.

## Compilar e testar

```sh
cargo build --locked --release
cargo test --locked
cargo run --locked -- conceber exemplos/concepcao_t3.json saida/alternativas
cargo run --locked -- saida/alternativas/alternativa-01.json saida/entrega
```

`conceber` gera alternativas sem IA externa, para habitações térreas rectangulares de 1–5 quartos e 1–3 WC, através de enumeração determinística de duas alas. Verifica as regras existentes. Não implementa ainda polígonos livres, suites privativas, escadas, mobiliário ou busca global. O custo heurístico é uma preferência de busca, não classificação profissional. Sem solução significa que esta família de arranjos não produziu solução.

## Integração externa

`evolucao/FONTES.tsv` é a lista de aquisição e revisão; `scripts/obter_fontes.sh` obtém fontes com registo de commit. O workflow manual de aquisição tenta todos os repositórios e guarda metadados. Não compila nem incorpora automaticamente código de terceiros. O workflow Rust compila e testa o código e gera um exemplo completo em Linux.

## Licenciamento

O proprietário pretende disponibilizar o projecto em código aberto. A licença definitiva do código original deve ser confirmada antes de tornar o repositório público. Dados ResPlan: ver `biblioteca/LICENCA.md`. As licenças de cada dependência e documentos de terceiros continuam a aplicar-se, incluindo restrições de redistribuição, mesmo sem finalidade comercial. Não atribuir licença única a dados e documentos externos sem revisão. A publicação inicial recomendada é privada até essa revisão.

## Estado

Consultar `evolucao/MATRIZ.md`, `evolucao/ARQUITECTURA.md`, `evolucao/VALIDACAO.md` e `evolucao/ENTREGA_GIT.md`. Os novos testes e workflows foram preparados mas não executados no ambiente de geração deste pacote (sem Cargo/Rust e sem acesso directo ao GitHub). Nenhuma compilação ou integração upstream bem-sucedida é reivindicada.
