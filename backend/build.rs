use std::fs;
use std::path::Path;

fn main() {
    let dist_dir = Path::new("../frontend/dist");
    println!("cargo:rerun-if-changed=../frontend/dist");

    if !dist_dir.exists() {
        let _ = fs::create_dir_all(dist_dir);
        let placeholder = dist_dir.join("index.html");
        let _ = fs::write(
            &placeholder,
            "<!doctype html><html><body style='background:#09090b;color:#f4f4f5;font-family:sans-serif;padding:2rem'><h1>DeckDaemon v3</h1><p>Run <code>npm run build</code> in <code>frontend/</code> and rebuild the backend.</p></body></html>",
        );
        println!("cargo:warning=frontend/dist was missing; created placeholder.");
    }
}
