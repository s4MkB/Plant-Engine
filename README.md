# PLANTA Engine

Motor de projecto residencial em Rust: geração determinística, validação geométrica, documentação, especialidades e exportação BIM. Desenvolvimento activo; não certificado para execução de obras.

## Compilar e testar

```sh
cargo build --locked --release
cargo test --locked
cargo run --locked -- conceber exemplos/concepcao_t3.json saida/alternativas
cargo run --locked -- saida/alternativas/alternativa-01.json saida/entrega
```

`conceber` gera alternativas sem IA externa, para habitações térreas rectangulares de 1–5 quartos e 1–3 WC, através de enumeração determinística de duas alas. Verifica as regras existentes. Aceita programa parametrizado e envolvente edificável poligonal com exclusões, mas não implementa compartimentos poligonais livres, suites privativas, escadas, mobiliário ou busca global. A entrega inclui o grafo de paredes e vãos em Topologia.json. O custo heurístico é uma preferência de busca, não classificação profissional. Sem solução significa que esta família de arranjos não produziu solução.

## Integração externa

`evolucao/FONTES.tsv` é a lista de aquisição e revisão; `scripts/obter_fontes.sh` obtém fontes com registo de commit. O workflow manual de aquisição tenta todos os repositórios e guarda metadados. Não compila nem incorpora automaticamente código de terceiros. O workflow Rust compila e testa o código e gera um exemplo completo em Linux.

## Licenciamento

O proprietário pretende disponibilizar o projecto em código aberto. A licença definitiva do código original deve ser confirmada antes de tornar o repositório público. Dados ResPlan: ver `biblioteca/LICENCA.md`. As licenças de cada dependência e documentos de terceiros continuam a aplicar-se, incluindo restrições de redistribuição, mesmo sem finalidade comercial. Não atribuir licença única a dados e documentos externos sem revisão. A publicação inicial recomendada é privada até essa revisão.

## Estado

A versão inicial compilou no GitHub Actions, com 32 testes aprovados e produção de desenhos. A integração de GeoRust passou 43 testes e dois cenários completos de concepção e desenho no run 52349243830. O lockfile desta compilação foi preservado. As alterações posteriores de topologia devem passar o CI bloqueado antes de entrar em main. A evolução em Rust está descrita em `evolucao/RUST_GEOMETRIA_V02.md`. Consultar também `evolucao/MATRIZ.md`, `evolucao/ARQUITECTURA.md` e `evolucao/VALIDACAO.md`.
