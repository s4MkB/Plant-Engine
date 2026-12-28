# Interoperabilidade CAD/BIM v0.3 — Rust

## Formatos
- DXF ASCII R12 (AC1009), 2000 (AC1015), 2013 (AC1027) e 2018 (AC1032): geometria 2D por piso, layers ASCII e escala 1 unidade = 1 mm. O perfil R12 não contém INSUNITS; configurar manualmente o tradutor. R2000+ utiliza INSUNITS=4.
- IFC2X3 e IFC4: STEP ASCII, parâmetros de entidade próprios de cada esquema, GUID de 22 caracteres, relações espaciais e cotas de piso. Não declarar MVD certificada. Recomenda-se UUID persistente em id_bim; a identidade de elementos ainda depende da ordem de emissão.
- A geometria de desenho local tem os mesmos eixos X/Y nos dois formatos. IFC em m, DXF em mm; o DXF não importa automaticamente objectos paramétricos BIM.
- CAD/ contém desenhos ARQ, EST e FUND. Vigas e fundações em eixo/contorno preliminar, não modelo analítico. Não inclui instalações em DXF nesta fase.
- Nenhum ficheiro é mascarado como DWG, PLN, RVT, CYPE nativo. Sem certificação de abertura em software proprietário.

## Validação
O writer dxf-rs 0.6.1 é usado para gerar e reler cada ficheiro, verificar versão, contagem, layers, unidades quando disponíveis, geometria LINE e texto. IFC tem verificação estrutural Rust de referências, GUID, aridades do subconjunto exportado; não é validador EXPRESS completo. CI gera T3 rectangular e irregular. Testes de aceitação externos: abrir IFC2x3 primeiro em Archicad 20/22/24/26/28; conferir pisos, paredes, vãos, pilares, vigas, lajes, fundações, nomes e dimensões; repetir IFC4 e DXF; comparar medição de referência de 1000 mm; importar no Revit/CYPECAD; documentar tradutor, versão/build e erros. Não declarar compatibilidade testada até registo real.

## Referências
- https://help.graphisoft.com/AC/20/INT/AC20Help/07_Interoperability/07_Interoperability-55.htm
- https://help.graphisoft.com/AC/28/INT/_AC28_Help/121_IFC/121_IFC-33.htm
- https://www.autodesk.com/support/technical/article/caas/sfdcarticles/sfdcarticles/drawing-version-codes-for-autocad.html
- https://standards.buildingsmart.org/IFC/RELEASE/IFC2x3/TC1/HTML/
- https://docs.rs/dxf/0.6.1/dxf/

## DWG opcional (branch de desenvolvimento 0.4)

`cargo build --locked --release --features dwg` inclui acadrust 0.7.0 (MPL-2.0, https://github.com/hakanaktt/acadrust). Converte os DXF do próprio PLANTA em binários AC1015/AC1027/AC1032. Testa o cabeçalho real, reabre o binário e compara assinaturas LINE/TEXT, layers e INSUNITS por um segundo percurso DXF. Não publica o ficheiro final quando o controlo falha. O DXF permanece disponível; sem a feature, o motor não tenta gerar DWG. Não confundir este teste com abertura efectiva no Archicad. O formato proprietário PLN não é gerado. Licença e avisos upstream devem acompanhar a distribuição.

Resultado do ensaio de DWG: run 52354142550, 55 testes, build e exportação/roundtrip aprovados. Artefacto https://github.com/s4MkB/Plant-Engine/actions/runs/52354142550/artifacts/18073034962. O Cargo.lock preserva a resolução de dependências desta execução.
