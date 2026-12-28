# Matriz de aceitação em aplicações externas

Estado inicial: NÃO EXECUTADA em software proprietário. O sucesso no CI Rust não substitui estes ensaios.

## Ficheiros de teste
Run 52353626053, T3 120,0 m², duplex 211,4 m², terreno irregular 102,8 m². São áreas fechadas de referência do motor, não medições independentes nem áreas legais.
URL: https://github.com/s4MkB/Plant-Engine/actions/runs/52353626053

| Aplicação / versão | Perfil inicial | Perfil alternativo | Estado |
|---|---|---|---|
| Archicad 20, 22, 24 | IFC2x3 | DXF 2000 | Não ensaiado |
| Archicad 26, 28 | IFC2x3 | IFC4 e DXF 2013 | Não ensaiado |
| Revit (registar versão/build) | IFC2x3 Open | IFC4 Link conforme versão | Não ensaiado |
| CYPECAD (registar versão/build/licença de introdução automática) | IFC2x3 importação geométrica | EST/FUND DXF 2000 | Não ensaiado |
| AutoCAD/BricsCAD/LibreCAD/FreeCAD (registar versão) | DXF 2000 | R12/2013/2018 conforme leitor | Não ensaiado |

## Critérios
1. Registar aplicação, versão/build, sistema operativo, tradutor de importação e ficheiro exacto.
2. Abrir sem erro fatal, sem entidades perdidas e sem substituição inesperada por proxies. Guardar mensagens/avisos.
3. Comparar medidas conhecidas com JSON original: largura, profundidade, coordenadas, abertura, comprimento de parede. No DXF as unidades são mm; 1 m deve medir 1000 unidades. R12 requer definição de unidade no importador.
4. Conferir número de pisos e cotas, posição relativa e sobreposição de disciplinas; no duplex confirmar que elementos não são duplicados ou deslocados verticalmente.
5. Conferir tipo/quantidade de paredes, portas, janelas, espaços, pilares, vigas, lajes e fundações. Distinguir elementos editáveis de geometria de referência.
6. Abrir IFC2x3, repetir IFC4 separadamente. Não inferir compatibilidade da outra revisão.
7. Conferir layers, rótulos, acentos em IFC, transliteração ASCII no DXF, limites e vistas. Registar perdas.
8. Guardar novo ficheiro nativo pelo software receptor e reabrir nesse software. Não comparar um PLN 28 com um PLN 26 como se fosse um DWG.
9. O projecto de estrutura é preliminar: conferir parâmetros, materiais, cargas, apoios e reconstrução do modelo analítico no CYPECAD; não assumir transferência de cálculo.
10. Para declarar aprovação, anexar relatório de importação, medidas e capturas. Qualquer falha impede a marcação desse perfil como compatível.

## Referências
- https://help.graphisoft.com/AC/28/INT/_AC28_Help/120_Interoperability/120_Interoperability-9.htm
- https://help.graphisoft.com/AC/20/INT/AC20Help/07_Interoperability/07_Interoperability-55.htm
- https://help.graphisoft.com/AC/28/INT/_AC28_Help/121_IFC/121_IFC-33.htm
- https://info.cype.com/pt/produto/cypecad-inicio/
- https://help.autodesk.com/cloudhelp/2023/ENU/Revit-DocumentPresent/files/GUID-6708CFD6-0AD7-461F-ADE8-6527423EC895.htm
