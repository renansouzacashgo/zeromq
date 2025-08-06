use zmq::Context;
use chrono::Local;

fn main() {
    let context = Context::new();
    let subscriber = context.socket(zmq::SUB).unwrap();
    subscriber.connect("tcp://localhost:5555").expect("Falha ao conectar");
    subscriber.set_subscribe(b"").expect("Falha ao subscrever"); // "" = tudo

    println!("📥 Aguardando mensagem...");
    let msg = subscriber.recv_string(0).expect("Falha ao receber");

    match msg {
        Ok(texto) => {
            let now = Local::now();
            println!(
                "✅ [{}] Mensagem recebida: {}",
                now.format("%Y-%m-%d %H:%M:%S%.3f"),
                texto
            );
        }
        Err(e) => eprintln!("Erro ao converter mensagem: {:?}", e),
    }
}
