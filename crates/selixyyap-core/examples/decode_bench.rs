use std::time::Instant;
fn main() {
    let args: Vec<String> = std::env::args().collect();
    let (dir, w, h) = (&args[1], args[2].parse().unwrap(), args[3].parse().unwrap());
    let files: Vec<Vec<u8>> = std::fs::read_dir(dir)
        .unwrap()
        .map(|f| std::fs::read(f.unwrap().path()).unwrap())
        .collect();
    let bytes: usize = files.iter().map(Vec::len).sum();
    let start = Instant::now();
    let mut ok = 0;
    for _ in 0..20 {
        for data in &files {
            if selixyyap_core::chat::decode_picture(data, w, h).is_some() {
                ok += 1;
            }
        }
    }
    let each = start.elapsed().as_secs_f64() * 1000.0 / (20 * files.len()) as f64;
    println!("{dir}: {} files, {bytes} bytes, ok {ok}, {each:.2} ms per decode", files.len());
}
