# PLANTA Engine

Motor de concepção arquitectónica, CAD, GIS, BIM e especialidades de engenharia, desenvolvido prioritariamente em Rust. Projecto aberto em desenvolvimento, não certificado para execução de obras.

## Estado da publicação

Este primeiro commit transfere o módulo de cobertura geométrica do motor local, os seis testes originais, uma interface independente, o catálogo de fontes externas e automação de CI/aquisição. O restante projecto local (incluindo o solucionador de plantas, IFC, desenho, instalações e estruturas) ainda precisa de ser importado. Não confundir esta base com o motor integral.

## Testes

```sh
cargo test --manifest-path crates/planta-geometry/Cargo.toml
```

O cálculo de cobertura de rectângulos em planta não certifica apoio estrutural.

## Fontes externas

O catálogo em evolucao/FONTES.tsv identifica 21 candidatos. O workflow de aquisição clona revisões para investigação e regista os commits e licenças detectadas; não executa código de terceiros. Licenças precisam de revisão antes de redistribuição. A licença definitiva do código próprio deverá ser definida pelo proprietário.

## Próximos módulos

Núcleo geométrico poligonal, topologia, GIS, geração autónoma e restrições, modelo BIM, CAD/DXF/IFC, estruturas, instalações, compatibilização e validação normativa.
