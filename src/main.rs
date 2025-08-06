use zmq::Context;
use std::thread;
use std::time::Duration;
use chrono::Local;

fn main() {
    let context = Context::new();
    let publisher = context.socket(zmq::PUB).unwrap();
    publisher.bind("tcp://*:5555").expect("Falha ao bindar");

    println!("🔊 Publisher esperando 1 segundo para o subscriber conectar...");
    thread::sleep(Duration::from_secs(1)); // Espera o subscriber conectar

    let msg = "DINOSSAURO!";
    println!("📤 Enviando mensagem: {}", msg);
    publisher.send(msg, 0).expect("Falha ao enviar");
    let now = Local::now();
    println!(
        "✅ [{}] Mensagem enviada: {}",
        now.format("%Y-%m-%d %H:%M:%S%.3f"),
        msg
    );
}
