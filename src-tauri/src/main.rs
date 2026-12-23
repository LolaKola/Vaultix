// Предотвращаем появление дополнительного консольного окна в release-сборке Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    if let Err(error) = vaultix_lib::run() {
        eprintln!("Не удалось запустить Vaultix: {error}");
        std::process::exit(1);
    }
}
