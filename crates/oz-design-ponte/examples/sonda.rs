use serde_json::json;
fn main() {
    let mut v = vectorcraft_engine::Session::new();
    v.execute("file.new", &json!({"width": 400, "height": 300})).unwrap();
    let t = v.execute("text.create", &json!({"x": 10, "y": 50, "text": "Olá", "size": 40})).unwrap()["id"].clone();
    let r = v.execute("text.getRange", &json!({"id": t, "effective": true})).unwrap();
    println!("{}", serde_json::to_string(&r["runs"][0]["style"]).unwrap());
    let r = v.execute("text.getRange", &json!({"id": t})).unwrap();
    println!("{}", serde_json::to_string(&r).unwrap());
}
