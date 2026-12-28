//! Minimal explicit SAF 2.2.0 profile: prismatic rectangular bars and uniform loads.
//! Only supported source fields are exported. No claim of consumer certification.
use super::{Model,R,valid,axes};
use std::{io::{Cursor,Read,Write},fs,path::Path};
use zip::{ZipWriter,ZipArchive,write::SimpleFileOptions,CompressionMethod};
#[derive(Clone)]enum C{Text(String),Number(f64)}
fn t(s:impl Into<String>)->C{C::Text(s.into())}
fn n(v:f64)->C{C::Number(v)}
type Row=Vec<C>;
fn row(a:&[&str])->Row{a.iter().map(|x|t(*x)).collect()}
type Sheet=(&'static str,Vec<Row>);
fn esc(s:&str)->R<String>{
    if s.chars().any(|c|!(c=='\t'||c=='\n'||c=='\r'||(' '..='\u{d7ff}').contains(&c)||('\u{e000}'..='\u{fffd}').contains(&c)||c>='\u{10000}')){return Err("Texto não representável em XML".into());}
    Ok(s.replace('&',"&amp;").replace('<',"&lt;").replace('>',"&gt;").replace('"',"&quot;").replace('\'',"&apos;"))
}
fn col(mut i:usize)->String{let mut o=Vec::new();i+=1;while i>0{i-=1;o.push(b'A'+(i%26) as u8);i/=26;}o.reverse();String::from_utf8(o).unwrap()}
const NS:&str="http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL:&str="http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PKG:&str="http://schemas.openxmlformats.org/package/2006/relationships";
const CT:&str="http://schemas.openxmlformats.org/package/2006/content-types";
const XML:&str="<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>";
fn sheet(rows:&[Row])->R<String>{
    let mut x=format!("{XML}<worksheet xmlns=\"{NS}\"><sheetData>");
    for (i,r) in rows.iter().enumerate(){x.push_str(&format!("<row r=\"{}\">",i+1));for (j,c) in r.iter().enumerate(){let a=format!("{}{}",col(j),i+1);match c{
        C::Text(v)=>x.push_str(&format!("<c r=\"{a}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",esc(v)?)),
        C::Number(v)=>{if !v.is_finite(){return Err("Valor não finito".into());}x.push_str(&format!("<c r=\"{a}\"><v>{v}</v></c>"));}
    }}x.push_str("</row>");}x.push_str("</sheetData></worksheet>");Ok(x)
}
fn xlsx(sheets:&[Sheet])->R<Vec<u8>>{
    let mut entries=Vec::<(String,String)>::new();
    let mut types=format!("{XML}<Types xmlns=\"{CT}\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/>");
    let mut wb=format!("{XML}<workbook xmlns=\"{NS}\" xmlns:r=\"{REL}\"><sheets>");
    let mut rel=format!("{XML}<Relationships xmlns=\"{PKG}\">");
    for (i,(name,rows)) in sheets.iter().enumerate(){let k=i+1;
        if name.len()>31{return Err("Nome de folha demasiado longo".into());}
        types.push_str(&format!("<Override PartName=\"/xl/worksheets/sheet{k}.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/>"));
        wb.push_str(&format!("<sheet name=\"{}\" sheetId=\"{k}\" r:id=\"rId{k}\"/>",esc(name)?));
        rel.push_str(&format!("<Relationship Id=\"rId{k}\" Type=\"{REL}/worksheet\" Target=\"worksheets/sheet{k}.xml\"/>"));
        entries.push((format!("xl/worksheets/sheet{k}.xml"),sheet(rows)?));
    }
    types.push_str("</Types>");wb.push_str("</sheets></workbook>");rel.push_str("</Relationships>");
    entries.extend([("[Content_Types].xml".into(),types),("xl/workbook.xml".into(),wb),("xl/_rels/workbook.xml.rels".into(),rel),("_rels/.rels".into(),format!("{XML}<Relationships xmlns=\"{PKG}\"><Relationship Id=\"rId1\" Type=\"{REL}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"))]);
    let mut z=ZipWriter::new(Cursor::new(Vec::new()));
    for (name,xml) in &entries{roxmltree::Document::parse(xml)?;z.start_file(name,SimpleFileOptions::default().compression_method(CompressionMethod::Stored))?;z.write_all(xml.as_bytes())?;}
    let out=z.finish()?.into_inner();
    // Verify package entries and read XML back; not an external SAF importer.
    let mut r=ZipArchive::new(Cursor::new(&out))?;
    if r.len()!=entries.len(){return Err("XLSX incompleto".into());}
    for (name,xml) in &entries{let mut s=String::new();r.by_name(name)?.read_to_string(&mut s)?;if &s!=xml{return Err("XLSX roundtrip falhou".into());}roxmltree::Document::parse(&s)?;}
    Ok(out)
}
fn rows(m:&Model,grade:&str,code:&str)->R<Vec<Sheet>>{
    valid(m)?;
    if !matches!(code,"EC-Standard-EN"|"EC-NP-EN (Portuguese NA)")||!matches!(grade,"C16/20"|"C20/25"|"C25/30"|"C30/37"|"C35/45"|"C40/50"){return Err("Perfil SAF: grau de betão e código EC explicitamente suportados".into());}
    if m.loads.iter().any(|l|l.force.iter().any(|x|*x!=0.)){return Err("Perfil SAF ainda não exporta cargas nodais".into());}
    if m.nodes.iter().any(|x|x.id.contains(';'))||m.members.iter().any(|x|x.id.contains(';')){return Err("ID contém separador SAF".into());}
    let mut nodes=vec![row(&["Name","Coordinate X [m]","Coordinate Y [m]","Coordinate Z [m]"])];
    let mut supports=vec![row(&["Name","Boundary condition","Node","ux","uy","uz","fix","fiy","fiz"])];
    for (i,x) in m.nodes.iter().enumerate(){
        nodes.push(vec![t(&x.id),n(x.xyz[0]),n(x.xyz[1]),n(x.xyz[2])]);
        if x.fixed.iter().any(|&v|v){let mut r=vec![t(format!("Support{}",i+1)),t("In node"),t(&x.id)];r.extend(x.fixed.map(|v|t(if v{"Rigid"}else{"Free"})));supports.push(r);}
    }
    let mut mats=vec![row(&["Name","Type","Quality","E modulus [MPa]","G modulus [MPa]"])];
    let mut sections=vec![row(&["Name","Material","Cross-section type","Shape","Parameters [mm]","A [m2]","Iy [m4]","Iz [m4]","It [m4]"])];
    let mut members=vec![row(&["Name","Cross section","Nodes","Segments","LCS","LCS Rotation [deg]","Coordinate X [m]","Coordinate Y [m]","Coordinate Z [m]","System line","Analysis Y Eccentricity of Beg Node [mm]","Analysis Z Eccentricity of Beg Node [mm]","Analysis Y Eccentricity of End Node [mm]","Analysis Z Eccentricity of End Node [mm]","Behaviour in analysis"])];
    let mut loads=vec![row(&["Name","Type","Force action","Distribution","Direction","Value 1 [kN/m]","Member","Load case","Coordinate system","Location","Coordinate definition","Origin","Extent","Start point [m]","End point [m]","Eccentricity ey [mm]","Eccentricity ez [mm]"])];
    for (i,b) in m.members.iter().enumerate(){
        let (len,axes)=axes(m.nodes[b.i].xyz,m.nodes[b.j].xyz,b.local_y)?;
        let width=(12.*b.iz/b.a).sqrt();let height=(12.*b.iy/b.a).sqrt();
        if (width*height/b.a-1.).abs()>1e-7{return Err("Secção não rectangular".into());}
        let mat=format!("MAT{}",i+1);let cs=format!("CS{}",i+1);
        mats.push(vec![t(&mat),t("Concrete"),t(grade),n(b.e/1000.),n(b.g/1000.)]);
        sections.push(vec![t(&cs),t(&mat),t("Parametric"),t("Rectangle"),t(format!("{}; {}",height*1000.,width*1000.)),n(b.a),n(b.iy),n(b.iz),n(b.jt)]);
        let y=axes[1];
        members.push(vec![t(&b.id),t(&cs),t(format!("{}; {}",m.nodes[b.i].id,m.nodes[b.j].id)),t("Line"),t("y by vector"),n(0.),n(y[0]),n(y[1]),n(y[2]),t("Centre"),n(0.),n(0.),n(0.),n(0.),t("Standard")]);
        for (j,q) in b.q_global.iter().enumerate(){if *q!=0.{loads.push(vec![t(format!("Q{}-{}",i+1,j)),t("Standard"),t("On beam"),t("Uniform"),t(["X","Y","Z"][j]),n(*q),t(&b.id),t("G-bars"),t("Global"),t("Length"),t("Absolute"),t("From start"),t("Full"),n(0.),n(len),n(0.),n(0.)]);}}
    }
    let mut result=vec![
        ("Project",vec![row(&["Name","PLANTA — diagnostic frame"]),row(&["Description","Partial 1D model; not for construction"])]),
        ("Model",vec![row(&["SAF Version","2.2.0"]),row(&["Name","PLANTA 1D frame"]),row(&["Description","Diagnostic linear model; explicit bar loads only"]),row(&["Source application","PLANTA Engine"]),row(&["Global coordinate system","Z vertical"]),row(&["LCS of cross-section","ZYX"]),row(&["System of units","Metric"]),row(&["National code",code])]),
        ("StructuralMaterial",mats),("StructuralCrossSection",sections),("StructuralPointConnection",nodes),("StructuralCurveMember",members)];
    if supports.len()>1{result.push(("StructuralPointSupport",supports));}
    if loads.len()>1{result.push(("StructuralLoadGroup",vec![row(&["Name","Load group type","Relation"]),row(&["G","Permanent","Together"])]));result.push(("StructuralLoadCase",vec![row(&["Name","Description","Action type","Load group","Load type"]),row(&["G-bars","Explicit distributed bar loads","Permanent","G","Standard"])]));result.push(("StructuralCurveAction",loads));}
    Ok(result)
}
pub(super) fn write_saf(m:&Model,grade:&str,code:&str,out:&Path)->R<()>{
    if out.extension().and_then(|x|x.to_str())!=Some("xlsx"){return Err("SAF usa extensão xlsx".into());}
    let b=xlsx(&rows(m,grade,code)?)?;
    let mut f=fs::OpenOptions::new().create_new(true).write(true).open(out)?;f.write_all(&b)?;f.sync_all()?;Ok(())
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn format_roundtrip(){let s=vec![("Model",vec![vec![t("SAF Version"),t("2.2.0")],vec![t("A & B"),n(3.5)]])];let b=xlsx(&s).unwrap();let mut z=ZipArchive::new(Cursor::new(b)).unwrap();let mut x=String::new();z.by_name("xl/worksheets/sheet1.xml").unwrap().read_to_string(&mut x).unwrap();let d=roxmltree::Document::parse(&x).unwrap();assert!(d.descendants().any(|n|n.has_tag_name("v")&&n.text()==Some("3.5")));assert!(d.descendants().any(|n|n.has_tag_name("t")&&n.text()==Some("A & B")));}
    #[test]fn explicit_profile(){
        let m=super::super::tests::model([0.,0.,-4.],[0.;6]);let s=rows(&m,"C25/30","EC-Standard-EN").unwrap();
        assert_eq!(s.iter().find(|x|x.0=="StructuralCurveMember").unwrap().1.len(),2);
        assert_eq!(s.iter().find(|x|x.0=="StructuralCurveAction").unwrap().1.len(),2);
        assert!(rows(&m,"B25","RSA").is_err());
    }
}
