use serde_json::json;
fn main() {
    let mut v = vectorcraft_engine::Session::new();
    v.execute("file.new", &json!({"width": 400, "height": 300})).unwrap();
    let a = v.execute("shape.rectangle", &json!({"x": 10, "y": 20, "width": 100, "height": 50})).unwrap()["id"].clone();
    v.execute("shape.ellipse", &json!({"x": 150, "y": 100, "width": 80, "height": 80})).unwrap();
    v.execute("select.set", &json!({"ids": [a]})).unwrap();
    println!("{}", v.execute("document.inspect", &json!({})).unwrap());
    let r = v.execute("file.saveCopy", &json!({"format": "vectorcraft"})).unwrap();
    println!("saveCopy keys: {:?} format={} bytes={}", r.as_object().unwrap().keys().collect::<Vec<_>>(), r["format"], r["dataBase64"].as_str().map(|s| s.len()).unwrap_or(0));
    let d = v.doc().unwrap();
    println!("revision {} artboards {:?}", d.revision, d.doc.artboards.iter().map(|a| a.rect).collect::<Vec<_>>());
    println!("selecionados {:?}", d.selection);
}
