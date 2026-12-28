# Conversão nativa opcional — PLN / RVT / obra CYPECAD / DWG

O núcleo e o coordenador são Rust. O formato proprietário exige a aplicação oficial ou adaptador documentado, licenciado e compatível com a versão de destino. Nenhum conversor proprietário é fornecido nesta revisão.

## Uso
Após gerar uma entrega:
```sh
planta nativo preparar entrega archicad 20 trabalho-ac20
planta nativo preparar entrega revit 2024 trabalho-rvt24
planta nativo preparar entrega cypecad 2024.f trabalho-cype24
planta nativo preparar entrega autocad 2019 trabalho-dwg19
```
A pasta nova contém job.json, instruções, IFC2x3/IFC4 adequados e DXF 2000 por piso. Para Revit estrutural/CYPECAD inclui o modelo estrutural isolado, dados de secções, solicitações preliminares, mapa de armaduras e quantidades. Para Revit de arquitectura usar revit-arq.

Abrir no produto da versão pretendida, completar o projecto, guardar o resultado no caminho previsto em saida/ e reabrir para verificação. CYPECAD: exportar a obra comprimida CYP pelo próprio programa, não somente o C3E isolado.
`planta nativo registar PASTA` confirma somente que o ficheiro externo existe e regista recibo não validado.

Contrato opcional de adaptador: `planta nativo executar PASTA ADAPTADOR` chama um executável de confiança escolhido explicitamente pelo operador com `--job <path-absoluto>`, aguarda o resultado e verifica a existência da saída. O adaptador deve usar a aplicação oficial, validar a versão, preservar elementos e gerar o ficheiro. Não existe ainda adaptador oficial configurado, nem se testou abertura nas aplicações comerciais.

## Fidelidade
O perfil IFC estrutural tem pilares/vigas/lajes/fundações e não contém paredes/vãos/espaços. A largura de vigas usa v.w, ao contrário do valor fixo legado. O DXF inclui contornos e eixos de vigas; os detalhes de fundações mantêm as simplificações existentes. Os dois IFC (integral/estrutural) são alternativas, não federar ambos sem deduplicação. A exportação JSON é dados físicos e resultados preliminares, não um modelo analítico certificado.

## Fontes oficiais
- https://help.graphisoft.com/AC/28/INT/_AC28_Help/120_Interoperability/120_Interoperability-9.htm
- https://archicadapi.graphisoft.com/JSONInterfaceDocumentation/
- https://aps.autodesk.com/en/docs/design-automation/v3/overview
- https://help.autodesk.com/view/RVT/2026/ENU/?guid=GUID-21EFC097-96F3-428A-AFA4-BFEA4EDAB3D2
- https://info.cype.com/en/subject/cypecad-automatic-entry-of-projects-dxf-dwg-and-cad-bim-models/
- https://info.cype.com/en/subject/list-of-cype-file-extensions/
